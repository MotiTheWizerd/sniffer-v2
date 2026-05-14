use crate::event::CapturedPacket;
use crate::util::{format_timestamp, print_hex_preview};

use super::PacketSink;

pub struct StdoutSink {
    hex: bool,
    hex_bytes: usize,
}

impl StdoutSink {
    pub fn new(hex: bool, hex_bytes: usize) -> Self {
        Self { hex, hex_bytes }
    }
}

impl PacketSink for StdoutSink {
    fn on_packet(&mut self, packet: &CapturedPacket) {
        println!(
            "{:>8}  {}  len={}",
            format_timestamp(packet.timestamp),
            packet.summary,
            packet.frame.len()
        );

        if self.hex {
            print_hex_preview(packet.payload_bytes(), self.hex_bytes);
        }
    }
}
