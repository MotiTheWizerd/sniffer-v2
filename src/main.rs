mod bus;
mod capture;
mod cli;
mod event;
mod server;
mod sink;
mod util;
mod wire;

use anyhow::Result;
use clap::Parser;
use pnet::datalink;

use crate::bus::PacketBus;
use crate::capture::CaptureSession;
use crate::cli::{Cli, Command};
use crate::sink::jsonl::JsonlSink;
use crate::sink::stdout::StdoutSink;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Interfaces => list_interfaces(),
        Command::Capture(args) => {
            let mut bus = PacketBus::new();
            if args.json {
                bus.register(Box::new(JsonlSink::stdout()));
            } else {
                bus.register(Box::new(StdoutSink::new(args.hex, args.hex_bytes)));
            }

            CaptureSession::new(args, bus).run()
        }
        Command::Serve(args) => server::serve(args.port),
    }
}

fn list_interfaces() -> Result<()> {
    let interfaces = datalink::interfaces();

    if interfaces.is_empty() {
        println!("No capture interfaces found.");
        return Ok(());
    }

    for interface in interfaces {
        let mac = interface
            .mac
            .map(|mac| mac.to_string())
            .unwrap_or_else(|| "no mac".to_string());
        println!("{} - {} - flags={}", interface.name, mac, interface.flags);

        for ip in interface.ips {
            println!("  addr: {}", ip);
        }
    }

    Ok(())
}
