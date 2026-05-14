use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow};
use clap::{Parser, Subcommand};
use pnet::datalink::{self, Channel, Config, NetworkInterface};

#[derive(Parser, Debug)]
#[command(version, about = "A local developer network sniffer")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// List capture interfaces visible to the OS.
    Interfaces,
    /// Capture packets from an interface.
    Capture(CaptureArgs),
}

#[derive(Parser, Debug)]
struct CaptureArgs {
    /// Interface name, for example wlan0, en0, lo, or any.
    #[arg(short, long)]
    interface: String,

    /// Protocol filter: tcp, udp, icmp, arp, ipv4, or ipv6.
    #[arg(short, long)]
    protocol: Option<String>,

    /// Match either source or destination port.
    #[arg(short, long)]
    port: Option<u16>,

    /// Match either source or destination IP address.
    #[arg(long)]
    host: Option<IpAddr>,

    /// Stop after this many matching packets.
    #[arg(short, long)]
    count: Option<usize>,

    /// Capture packets in promiscuous mode.
    #[arg(long, default_value_t = false)]
    promisc: bool,

    /// Print a hex preview of each packet payload.
    #[arg(long, default_value_t = false)]
    hex: bool,

    /// Maximum payload bytes to print when --hex is enabled.
    #[arg(long, default_value_t = 64)]
    hex_bytes: usize,

    /// Read timeout in milliseconds.
    #[arg(long, default_value_t = 1000)]
    timeout_ms: u64,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Interfaces => list_interfaces(),
        Command::Capture(args) => capture(args),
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

fn capture(args: CaptureArgs) -> Result<()> {
    let interface = find_interface(&args.interface)?;
    let filter = PacketFilter::from_args(&args)?;
    let config = Config {
        read_timeout: Some(Duration::from_millis(args.timeout_ms)),
        promiscuous: args.promisc,
        ..Config::default()
    };
    let channel = datalink::channel(&interface, config)
        .context("failed to open capture; try running with sudo or CAP_NET_RAW/CAP_NET_ADMIN")?;
    let mut rx = match channel {
        Channel::Ethernet(_, rx) => rx,
        _ => return Err(anyhow!("unsupported channel type for {}", interface.name)),
    };

    let mut seen = 0usize;
    loop {
        match rx.next() {
            Ok(packet) => {
                let parsed = PacketSummary::parse(packet);
                if !filter.matches(&parsed) {
                    continue;
                }

                seen += 1;
                println!(
                    "{:>8}  {}  len={}",
                    timestamp(SystemTime::now()),
                    parsed,
                    packet.len()
                );

                if args.hex {
                    print_hex_preview(parsed.payload, args.hex_bytes);
                }

                if args.count.is_some_and(|count| seen >= count) {
                    break;
                }
            }
            Err(err) => return Err(err).context("capture failed"),
        }
    }

    Ok(())
}

fn find_interface(interface: &str) -> Result<NetworkInterface> {
    datalink::interfaces()
        .into_iter()
        .find(|device| device.name == interface)
        .ok_or_else(|| anyhow!("interface not found: {interface}; run `sniffer interfaces`"))
}

#[derive(Debug)]
struct PacketFilter {
    protocol: Option<ProtocolFilter>,
    port: Option<u16>,
    host: Option<IpAddr>,
}

impl PacketFilter {
    fn from_args(args: &CaptureArgs) -> Result<Self> {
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

    fn matches(&self, packet: &PacketSummary<'_>) -> bool {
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

    fn matches(self, packet: &PacketSummary<'_>) -> bool {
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

#[derive(Clone, Copy, Debug)]
struct PacketSummary<'a> {
    link: LinkKind,
    network: Option<NetworkSummary>,
    transport: Option<TransportSummary>,
    payload: &'a [u8],
}

impl<'a> PacketSummary<'a> {
    fn parse(data: &'a [u8]) -> Self {
        parse_ethernet(data).unwrap_or(Self {
            link: LinkKind::Unknown,
            network: None,
            transport: None,
            payload: data,
        })
    }

    fn matches_port(&self, port: u16) -> bool {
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

    fn matches_host(&self, host: IpAddr) -> bool {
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

impl fmt::Display for PacketSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.network, self.transport) {
            (Some(network), Some(transport)) => write!(f, "{network}  {transport}"),
            (Some(network), None) => write!(f, "{network}"),
            (None, _) => write!(f, "{:?}", self.link),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum LinkKind {
    Ethernet,
    Unknown,
}

#[derive(Clone, Copy, Debug)]
enum NetworkSummary {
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
enum TransportSummary {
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

fn parse_ethernet(data: &[u8]) -> Option<PacketSummary<'_>> {
    if data.len() < 14 {
        return None;
    }

    let ethertype = u16::from_be_bytes([data[12], data[13]]);
    let payload = &data[14..];

    match ethertype {
        0x0800 => parse_ipv4(payload).map(|(network, transport, payload)| PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(network),
            transport,
            payload,
        }),
        0x86dd => parse_ipv6(payload).map(|(network, transport, payload)| PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(network),
            transport,
            payload,
        }),
        0x0806 => Some(PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(NetworkSummary::Arp),
            transport: None,
            payload,
        }),
        other => Some(PacketSummary {
            link: LinkKind::Ethernet,
            network: Some(NetworkSummary::OtherEtherType(other)),
            transport: None,
            payload,
        }),
    }
}

fn parse_ipv4(data: &[u8]) -> Option<(NetworkSummary, Option<TransportSummary>, &[u8])> {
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
    let transport_payload = &data[ihl..];
    let network = NetworkSummary::Ipv4 { src, dst };
    let transport = parse_transport(protocol, transport_payload);

    Some((
        network,
        transport,
        transport_body(protocol, transport_payload),
    ))
}

fn parse_ipv6(data: &[u8]) -> Option<(NetworkSummary, Option<TransportSummary>, &[u8])> {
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
    let transport_payload = &data[40..];
    let network = NetworkSummary::Ipv6 { src, dst };
    let transport = parse_transport(next_header, transport_payload);

    Some((
        network,
        transport,
        transport_body(next_header, transport_payload),
    ))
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

fn transport_body(protocol: u8, data: &[u8]) -> &[u8] {
    match protocol {
        6 if data.len() >= 20 => {
            let offset = usize::from(data[12] >> 4) * 4;
            data.get(offset..).unwrap_or(&[])
        }
        17 if data.len() >= 8 => &data[8..],
        1 if data.len() >= 8 => &data[8..],
        58 if data.len() >= 8 => &data[8..],
        _ => data,
    }
}

fn tcp_flags(flags: u8) -> String {
    let mut names = Vec::new();
    if flags & 0x01 != 0 {
        names.push("FIN");
    }
    if flags & 0x02 != 0 {
        names.push("SYN");
    }
    if flags & 0x04 != 0 {
        names.push("RST");
    }
    if flags & 0x08 != 0 {
        names.push("PSH");
    }
    if flags & 0x10 != 0 {
        names.push("ACK");
    }
    if flags & 0x20 != 0 {
        names.push("URG");
    }
    if flags & 0x40 != 0 {
        names.push("ECE");
    }
    if flags & 0x80 != 0 {
        names.push("CWR");
    }

    if names.is_empty() {
        "-".to_string()
    } else {
        names.join(",")
    }
}

fn print_hex_preview(data: &[u8], max_bytes: usize) {
    let preview_len = data.len().min(max_bytes);
    if preview_len == 0 {
        return;
    }

    print!("          payload[{}]:", preview_len);
    for byte in &data[..preview_len] {
        print!(" {byte:02x}");
    }
    if data.len() > preview_len {
        print!(" ...");
    }
    println!();
}

fn timestamp(now: SystemTime) -> String {
    let since_epoch = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let secs = since_epoch.as_secs() % 86_400;
    let millis = since_epoch.subsec_millis();
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60,
        millis
    )
}

fn read_16_bytes(data: &[u8]) -> [u8; 16] {
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(data);
    bytes
}
