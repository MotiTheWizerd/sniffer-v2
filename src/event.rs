use std::sync::Arc;
use std::time::SystemTime;

use crate::capture::parse::PacketSummary;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct CapturedPacket {
    pub timestamp: SystemTime,
    pub interface: Arc<str>,
    pub frame: Arc<[u8]>,
    pub summary: PacketSummary,
}

impl CapturedPacket {
    pub fn payload_bytes(&self) -> &[u8] {
        &self.frame[self.summary.payload.clone()]
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum Lifecycle {
    Started { interface: Arc<str> },
    Stopped,
    Error(String),
}
