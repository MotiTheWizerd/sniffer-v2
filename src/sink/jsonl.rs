use std::io::{self, Write};

use serde::Serialize;

use crate::event::{CapturedPacket, Lifecycle};
use crate::wire::StreamEvent;

use super::PacketSink;

pub struct JsonlSink<W: Write + Send> {
    writer: W,
}

impl JsonlSink<io::Stdout> {
    pub fn stdout() -> Self {
        Self {
            writer: io::stdout(),
        }
    }
}

impl<W: Write + Send> JsonlSink<W> {
    #[allow(dead_code)]
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W: Write + Send> PacketSink for JsonlSink<W> {
    fn on_packet(&mut self, packet: &CapturedPacket) {
        emit(&mut self.writer, &StreamEvent::from_packet(packet));
    }

    fn on_lifecycle(&mut self, event: &Lifecycle) {
        emit(&mut self.writer, &StreamEvent::from_lifecycle(event));
    }
}

fn emit<W: Write, T: Serialize>(writer: &mut W, value: &T) {
    if let Err(err) = write_line(writer, value) {
        eprintln!("jsonl sink: {err}");
    }
}

fn write_line<W: Write, T: Serialize>(writer: &mut W, value: &T) -> io::Result<()> {
    serde_json::to_writer(&mut *writer, value)?;
    writer.write_all(b"\n")?;
    writer.flush()
}
