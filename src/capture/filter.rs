use std::net::IpAddr;

use anyhow::{Result, anyhow};

use crate::cli::CaptureArgs;

use super::parse::{NetworkSummary, PacketSummary, TransportSummary};

#[derive(Debug)]
pub struct PacketFilter {
    protocol: Option<ProtocolFilter>,
    port: Option<u16>,
    host: Option<IpAddr>,
}

impl PacketFilter {
    pub fn from_args(args: &CaptureArgs) -> Result<Self> {
        let protocol = args
            .protocol
            .as_deref()
            .map(ProtocolFilter::parse)
            .transpose()?;

        Ok(Self {
            protocol,
            port: args.port,
            host: args.host,
        })
    }

    pub fn matches(&self, packet: &PacketSummary) -> bool {
        self.protocol
            .is_none_or(|protocol| protocol.matches(packet))
            && self.port.is_none_or(|port| packet.matches_port(port))
            && self.host.is_none_or(|host| packet.matches_host(host))
    }
}

#[derive(Clone, Copy, Debug)]
enum ProtocolFilter {
    Tcp,
    Udp,
    Icmp,
    Arp,
    Ipv4,
    Ipv6,
}

impl ProtocolFilter {
    fn parse(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "tcp" => Ok(Self::Tcp),
            "udp" => Ok(Self::Udp),
            "icmp" => Ok(Self::Icmp),
            "arp" => Ok(Self::Arp),
            "ipv4" => Ok(Self::Ipv4),
            "ipv6" => Ok(Self::Ipv6),
            _ => Err(anyhow!(
                "unknown protocol filter: {value}; use tcp, udp, icmp, arp, ipv4, or ipv6"
            )),
        }
    }

    fn matches(self, packet: &PacketSummary) -> bool {
        match self {
            Self::Tcp => matches!(packet.transport, Some(TransportSummary::Tcp { .. })),
            Self::Udp => matches!(packet.transport, Some(TransportSummary::Udp { .. })),
            Self::Icmp => matches!(packet.transport, Some(TransportSummary::Icmp)),
            Self::Arp => matches!(packet.network, Some(NetworkSummary::Arp)),
            Self::Ipv4 => matches!(packet.network, Some(NetworkSummary::Ipv4 { .. })),
            Self::Ipv6 => matches!(packet.network, Some(NetworkSummary::Ipv6 { .. })),
        }
    }
}
