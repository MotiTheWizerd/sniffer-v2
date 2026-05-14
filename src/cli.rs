use std::net::IpAddr;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about = "A local developer network sniffer")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// List capture interfaces visible to the OS.
    Interfaces,
    /// Capture packets from an interface.
    Capture(CaptureArgs),
    /// Run the local HTTP API for the GUI.
    Serve(ServeArgs),
}

#[derive(Parser, Debug)]
pub struct ServeArgs {
    /// TCP port to listen on (localhost only).
    #[arg(short, long, default_value_t = 7878)]
    pub port: u16,
}

#[derive(Parser, Debug)]
pub struct CaptureArgs {
    /// Interface name, for example wlan0, en0, lo, or any.
    #[arg(short, long)]
    pub interface: String,

    /// Protocol filter: tcp, udp, icmp, arp, ipv4, or ipv6.
    #[arg(short, long)]
    pub protocol: Option<String>,

    /// Match either source or destination port.
    #[arg(long)]
    pub port: Option<u16>,

    /// Match either source or destination IP address.
    #[arg(long)]
    pub host: Option<IpAddr>,

    /// Stop after this many matching packets.
    #[arg(short, long)]
    pub count: Option<usize>,

    /// Capture packets in promiscuous mode.
    #[arg(long, default_value_t = false)]
    pub promisc: bool,

    /// Print a hex preview of each packet payload.
    #[arg(long, default_value_t = false)]
    pub hex: bool,

    /// Maximum payload bytes to print when --hex is enabled.
    #[arg(long, default_value_t = 64)]
    pub hex_bytes: usize,

    /// Emit one JSON object per packet to stdout instead of human-readable lines.
    #[arg(long, default_value_t = false)]
    pub json: bool,

    /// Read timeout in milliseconds.
    #[arg(long, default_value_t = 1000)]
    pub timeout_ms: u64,
}
