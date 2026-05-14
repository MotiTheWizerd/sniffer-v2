use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::ops::Range;

use crate::util::tcp_flags;

#[derive(Clone, Debug)]
pub struct PacketSummary {
    pub link: LinkKind,
    pub network: Option<NetworkSummary>,
    pub transport: Option<TransportSummary>,
    /// Byte range of the application payload inside the originating frame.
    pub payload: Range<usize>,
}

impl PacketSummary {
    pub fn parse(frame: &[u8]) -> Self {
        parse_ethernet(frame, 0).unwrap_or(Self {
            link: LinkKind::Unknown,
            network: None,
            transport: None,
            payload: 0..frame.len(),
        })
    }

    pub fn matches_port(&self, port: u16) -> bool {
        match self.transport {
            Some(TransportSummary::Tcp {
                src_port, dst_port, ..
            })
            | Some(TransportSummary::Udp { src_port, dst_port }) => {
                src_port == port || dst_port == port
            }
            _ => false,
        }
    }

    pub fn matches_host(&self, host: IpAddr) -> bool {
        match (self.network, host) {
            (Some(NetworkSummary::Ipv4 { src, dst }), IpAddr::V4(host)) => {
                src == host || dst == host
            }
            (Some(NetworkSummary::Ipv6 { src, dst }), IpAddr::V6(host)) => {
                src == host || dst == host
            }
            _ => false,
        }
    }
}

impl fmt::Display for PacketSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.network, self.transport) {
            (Some(network), Some(transport)) => write!(f, "{network}  {transport}"),
            (Some(network), None) => write!(f, "{network}"),
            (None, _) => write!(f, "{:?}", self.link),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum LinkKind {
    Ethernet,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
pub enum NetworkSummary {
    Ipv4 { src: Ipv4Addr, dst: Ipv4Addr },
    Ipv6 { src: Ipv6Addr, dst: Ipv6Addr },
    Arp,
    OtherEtherType(u16),
}

impl fmt::Display for NetworkSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ipv4 { src, dst } => write!(f, "{src} -> {dst}"),
            Self::Ipv6 { src, dst } => write!(f, "{src} -> {dst}"),
            Self::Arp => write!(f, "ARP"),
            Self::OtherEtherType(ethertype) => write!(f, "ethertype=0x{ethertype:04x}"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum TransportSummary {
    Tcp {
        src_port: u16,
        dst_port: u16,
        flags: u8,
    },
    Udp {
        src_port: u16,
        dst_port: u16,
    },
    Icmp,
    Other(u8),
}

impl fmt::Display for TransportSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tcp {
                src_port,
                dst_port,
                flags,
            } => write!(f, "TCP {src_port} -> {dst_port} {}", tcp_flags(*flags)),
            Self::Udp { src_port, dst_port } => write!(f, "UDP {src_port} -> {dst_port}"),
            Self::Icmp => write!(f, "ICMP"),
            Self::Other(protocol) => write!(f, "proto={protocol}"),
        }
    }
}

fn parse_ethernet(frame: &[u8], offset: usize) -> Option<PacketSummary> {
    let data = frame.get(offset..)?;
    if data.len() < 14 {
        return None;
    }

    let ethertype = u16::from_be_bytes([data[12], data[13]]);
    let next = offset + 14;

    match ethertype {
        0x0800 => parse_ipv4(frame, next).map(|(network, transport, payload)| PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(network),
            transport,
            payload,
        }),
        0x86dd => parse_ipv6(frame, next).map(|(network, transport, payload)| PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(network),
            transport,
            payload,
        }),
        0x0806 => Some(PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(NetworkSummary::Arp),
            transport: None,
            payload: next..frame.len(),
        }),
        other => Some(PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(NetworkSummary::OtherEtherType(other)),
            transport: None,
            payload: next..frame.len(),
        }),
    }
}

fn parse_ipv4(
    frame: &[u8],
    offset: usize,
) -> Option<(NetworkSummary, Option<TransportSummary>, Range<usize>)> {
    let data = frame.get(offset..)?;
    if data.len() < 20 {
        return None;
    }

    let version = data[0] >> 4;
    let ihl = usize::from(data[0] & 0x0f) * 4;
    if version != 4 || ihl < 20 || data.len() < ihl {
        return None;
    }

    let protocol = data[9];
    let src = Ipv4Addr::new(data[12], data[13], data[14], data[15]);
    let dst = Ipv4Addr::new(data[16], data[17], data[18], data[19]);
    let transport_offset = offset + ihl;
    let network = NetworkSummary::Ipv4 { src, dst };
    let transport = parse_transport(protocol, &frame[transport_offset..]);
    let payload = transport_body_range(protocol, frame, transport_offset);

    Some((network, transport, payload))
}

fn parse_ipv6(
    frame: &[u8],
    offset: usize,
) -> Option<(NetworkSummary, Option<TransportSummary>, Range<usize>)> {
    let data = frame.get(offset..)?;
    if data.len() < 40 {
        return None;
    }

    let version = data[0] >> 4;
    if version != 6 {
        return None;
    }

    let next_header = data[6];
    let src = Ipv6Addr::from(read_16_bytes(&data[8..24]));
    let dst = Ipv6Addr::from(read_16_bytes(&data[24..40]));
    let transport_offset = offset + 40;
    let network = NetworkSummary::Ipv6 { src, dst };
    let transport = parse_transport(next_header, &frame[transport_offset..]);
    let payload = transport_body_range(next_header, frame, transport_offset);

    Some((network, transport, payload))
}

fn parse_transport(protocol: u8, data: &[u8]) -> Option<TransportSummary> {
    match protocol {
        1 | 58 => Some(TransportSummary::Icmp),
        6 if data.len() >= 20 => Some(TransportSummary::Tcp {
            src_port: u16::from_be_bytes([data[0], data[1]]),
            dst_port: u16::from_be_bytes([data[2], data[3]]),
            flags: data[13],
        }),
        17 if data.len() >= 8 => Some(TransportSummary::Udp {
            src_port: u16::from_be_bytes([data[0], data[1]]),
            dst_port: u16::from_be_bytes([data[2], data[3]]),
        }),
        other => Some(TransportSummary::Other(other)),
    }
}

fn transport_body_range(protocol: u8, frame: &[u8], transport_offset: usize) -> Range<usize> {
    let data = &frame[transport_offset..];
    let end = frame.len();
    match protocol {
        6 if data.len() >= 20 => {
            let header_len = usize::from(data[12] >> 4) * 4;
            let start = (transport_offset + header_len).min(end);
            start..end
        }
        17 if data.len() >= 8 => (transport_offset + 8)..end,
        1 | 58 if data.len() >= 8 => (transport_offset + 8)..end,
        _ => transport_offset..end,
    }
}

fn read_16_bytes(data: &[u8]) -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(data);
    bytes
}
