use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::capture::parse::{NetworkSummary, TransportSummary};
use crate::event::{CapturedPacket, Lifecycle};
use crate::util::tcp_flag_names;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum StreamEvent<'a> {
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

impl<'a> StreamEvent<'a> {
    pub fn from_packet(packet: &'a CapturedPacket) -> Self {
        StreamEvent::Packet {
            ts_ms: timestamp_ms(packet.timestamp),
            interface: &packet.interface,
            len: packet.frame.len(),
            network: packet.summary.network.as_ref().map(NetworkEvent::from),
            transport: packet.summary.transport.as_ref().map(TransportEvent::from),
        }
    }

    pub fn from_lifecycle(event: &'a Lifecycle) -> Self {
        match event {
            Lifecycle::Started { interface } => StreamEvent::Started {
                interface: interface.as_ref(),
            },
            Lifecycle::Stopped => StreamEvent::Stopped,
            Lifecycle::Error(message) => StreamEvent::Error { message },
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum NetworkEvent {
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
pub enum TransportEvent {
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

fn timestamp_ms(ts: SystemTime) -> u128 {
    ts.duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_millis()
}
