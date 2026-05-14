use crate::event::{CapturedPacket, Lifecycle};

pub mod jsonl;
pub mod stdout;

pub trait PacketSink: Send {
    fn on_packet(&mut self, _packet: &CapturedPacket) {}

    fn on_lifecycle(&mut self, _event: &Lifecycle) {}
}
