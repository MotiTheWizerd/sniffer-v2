use std::sync::Arc;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow};
use pnet::datalink::{self, Channel, Config, NetworkInterface};

use crate::bus::PacketBus;
use crate::cli::CaptureArgs;
use crate::event::{CapturedPacket, Lifecycle};

use self::filter::PacketFilter;
use self::parse::PacketSummary;

pub mod filter;
pub mod parse;

pub struct CaptureSession {
    args: CaptureArgs,
    bus: PacketBus,
}

impl CaptureSession {
    pub fn new(args: CaptureArgs, bus: PacketBus) -> Self {
        Self { args, bus }
    }

    pub fn run(mut self) -> Result<()> {
        let interface = find_interface(&self.args.interface)?;
        let interface_name: Arc<str> = Arc::from(interface.name.as_str());
        let filter = PacketFilter::from_args(&self.args)?;
        let config = Config {
            read_timeout: Some(Duration::from_millis(self.args.timeout_ms)),
            promiscuous: self.args.promisc,
            ..Config::default()
        };
        let channel = datalink::channel(&interface, config).context(
            "failed to open capture; try running with sudo or CAP_NET_RAW/CAP_NET_ADMIN",
        )?;
        let mut rx = match channel {
            Channel::Ethernet(_, rx) => rx,
            _ => return Err(anyhow!("unsupported channel type for {}", interface.name)),
        };

        self.bus.lifecycle(&Lifecycle::Started {
            interface: Arc::clone(&interface_name),
        });

        let mut seen = 0usize;
        loop {
            match rx.next() {
                Ok(packet) => {
                    let frame: Arc<[u8]> = Arc::from(packet);
                    let summary = PacketSummary::parse(&frame);
                    if !filter.matches(&summary) {
                        continue;
                    }

                    seen += 1;
                    let packet = CapturedPacket {
                        timestamp: SystemTime::now(),
                        interface: Arc::clone(&interface_name),
                        frame,
                        summary,
                    };
                    self.bus.publish(&packet);

                    if self.args.count.is_some_and(|count| seen >= count) {
                        break;
                    }
                }
                Err(err) => {
                    let error = anyhow!(err).context("capture failed");
                    self.bus.lifecycle(&Lifecycle::Error(error.to_string()));
                    return Err(error);
                }
            }
        }

        self.bus.lifecycle(&Lifecycle::Stopped);
        Ok(())
    }
}

fn find_interface(interface: &str) -> Result<NetworkInterface> {
    datalink::interfaces()
        .into_iter()
        .find(|device| device.name == interface)
        .ok_or_else(|| anyhow!("interface not found: {interface}; run `sniffer interfaces`"))
}
