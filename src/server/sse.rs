use std::collections::VecDeque;
use std::io::{self, Read};
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use serde::Serialize;

use crate::event::{CapturedPacket, Lifecycle};
use crate::sink::PacketSink;
use crate::wire::StreamEvent;

use super::state::ServerState;

pub struct SseSink {
    state: Arc<ServerState>,
}

impl SseSink {
    pub fn new(state: Arc<ServerState>) -> Self {
        Self { state }
    }

    fn emit<T: Serialize>(&self, value: &T) {
        if let Ok(json) = serde_json::to_string(value) {
            self.state.broadcast(&json);
        }
    }
}

impl PacketSink for SseSink {
    fn on_packet(&mut self, packet: &CapturedPacket) {
        self.emit(&StreamEvent::from_packet(packet));
    }

    fn on_lifecycle(&mut self, event: &Lifecycle) {
        self.emit(&StreamEvent::from_lifecycle(event));
    }
}

pub struct SseReader {
    receiver: Receiver<String>,
    buffer: VecDeque<u8>,
}

impl SseReader {
    pub fn new(receiver: Receiver<String>) -> Self {
        Self {
            receiver,
            buffer: VecDeque::with_capacity(2048),
        }
    }
}

impl Read for SseReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        while self.buffer.is_empty() {
            match self.receiver.recv() {
                Ok(json) => {
                    self.buffer.extend(b"data: ");
                    self.buffer.extend(json.as_bytes());
                    self.buffer.extend(b"\n\n");
                }
                Err(_) => return Ok(0),
            }
        }
        let n = self.buffer.len().min(buf.len());
        for slot in &mut buf[..n] {
            *slot = self.buffer.pop_front().unwrap();
        }
        Ok(n)
    }
}
