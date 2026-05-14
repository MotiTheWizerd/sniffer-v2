use std::io::{self, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::capture::parse::{NetworkSummary, TransportSummary};
use crate::event::{CapturedPacket, Lifecycle};
use crate::util::tcp_flag_names;

use super::PacketSink;

pub struct JsonlSink<W: Write + Send> {
    writer: W,
}

impl JsonlSink<io::Stdout> {
    pub fn stdout() -> Self {
        Self {
            writer: io::stdout(),
        }
    }
}

impl<W: Write + Send> JsonlSink<W> {
    #[allow(dead_code)]
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W: Write + Send> PacketSink for JsonlSink<W> {
    fn on_packet(&mut self, packet: &CapturedPacket) {
        let event = StreamEvent::Packet {
            ts_ms: timestamp_ms(packet.timestamp),
            interface: &packet.interface,
            len: packet.frame.len(),
            network: packet.summary.network.as_ref().map(NetworkEvent::from),
            transport: packet.summary.transport.as_ref().map(TransportEvent::from),
        };
        emit(&mut self.writer, &event);
    }

    fn on_lifecycle(&mut self, event: &Lifecycle) {
        let stream_event = match event {
            Lifecycle::Started { interface } => StreamEvent::Started { interface },
            Lifecycle::Stopped => StreamEvent::Stopped,
            Lifecycle::Error(message) => StreamEvent::Error { message },
        };
        emit(&mut self.writer, &stream_event);
    }
}

fn emit<W: Write, T: Serialize>(writer: &mut W, value: &T) {
    if let Err(err) = write_line(writer, value) {
        eprintln!("jsonl sink: {err}");
    }
}

fn write_line<W: Write, T: Serialize>(writer: &mut W, value: &T) -> io::Result<()> {
    serde_json::to_writer(&mut *writer, value)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn timestamp_ms(ts: SystemTime) -> u128 {
    ts.duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_millis()
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum StreamEvent<'a> {
    Packet {
        ts_ms: u128,
        interface: &'a str,
        len: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        network: Option<NetworkEvent>,
        #[serde(skip_serializing_if = "Option::is_none")]
        transport: Option<TransportEvent>,
    },
    Started {
        interface: &'a str,
    },
    Stopped,
    Error {
        message: &'a str,
    },
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum NetworkEvent {
    Ipv4 { src: String, dst: String },
    Ipv6 { src: String, dst: String },
    Arp,
    Other { ethertype: u16 },
}

impl From<&NetworkSummary> for NetworkEvent {
    fn from(summary: &NetworkSummary) -> Self {
        match summary {
            NetworkSummary::Ipv4 { src, dst } => NetworkEvent::Ipv4 {
                src: src.to_string(),
                dst: dst.to_string(),
            },
            NetworkSummary::Ipv6 { src, dst } => NetworkEvent::Ipv6 {
                src: src.to_string(),
                dst: dst.to_string(),
            },
            NetworkSummary::Arp => NetworkEvent::Arp,
            NetworkSummary::OtherEtherType(ethertype) => NetworkEvent::Other {
                ethertype: *ethertype,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum TransportEvent {
    Tcp {
        src_port: u16,
        dst_port: u16,
        flags: Vec<&'static str>,
    },
    Udp {
        src_port: u16,
        dst_port: u16,
    },
    Icmp,
    Other {
        protocol: u8,
    },
}

impl From<&TransportSummary> for TransportEvent {
    fn from(summary: &TransportSummary) -> Self {
        match summary {
            TransportSummary::Tcp {
                src_port,
                dst_port,
                flags,
            } => TransportEvent::Tcp {
                src_port: *src_port,
                dst_port: *dst_port,
                flags: tcp_flag_names(*flags),
            },
            TransportSummary::Udp { src_port, dst_port } => TransportEvent::Udp {
                src_port: *src_port,
                dst_port: *dst_port,
            },
            TransportSummary::Icmp => TransportEvent::Icmp,
            TransportSummary::Other(protocol) => TransportEvent::Other {
                protocol: *protocol,
            },
        }
    }
}
