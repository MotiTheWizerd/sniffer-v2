use crate::event::{CapturedPacket, Lifecycle};
use crate::sink::PacketSink;

pub struct PacketBus {
    sinks: Vec<Box<dyn PacketSink + Send>>,
}

impl PacketBus {
    pub fn new() -> Self {
        Self { sinks: Vec::new() }
    }

    pub fn register(&mut self, sink: Box<dyn PacketSink + Send>) {
        self.sinks.push(sink);
    }

    pub fn publish(&mut self, packet: &CapturedPacket) {
        for sink in &mut self.sinks {
            sink.on_packet(packet);
        }
    }

    pub fn lifecycle(&mut self, event: &Lifecycle) {
        for sink in &mut self.sinks {
            sink.on_lifecycle(event);
        }
    }
}

impl Default for PacketBus {
    fn default() -> Self {
        Self::new()
    }
}
