use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::sync::Arc;
use std::thread::JoinHandle;

const SUBSCRIBER_BUFFER: usize = 256;

pub struct ServerState {
    pub active: Mutex<Option<ActiveCapture>>,
    pub subscribers: Mutex<Vec<SyncSender<String>>>,
}

impl ServerState {
    pub fn new() -> Self {
        Self {
            active: Mutex::new(None),
            subscribers: Mutex::new(Vec::new()),
        }
    }

    pub fn subscribe(&self) -> Receiver<String> {
        let (tx, rx) = sync_channel(SUBSCRIBER_BUFFER);
        self.subscribers.lock().unwrap().push(tx);
        rx
    }

    pub fn broadcast(&self, message: &str) {
        let mut subs = self.subscribers.lock().unwrap();
        subs.retain(|sender| match sender.try_send(message.to_string()) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) => true,
            Err(TrySendError::Disconnected(_)) => false,
        });
    }
}

pub struct ActiveCapture {
    #[allow(dead_code)]
    pub interface: String,
    pub stop: Arc<AtomicBool>,
    pub thread: JoinHandle<()>,
}
