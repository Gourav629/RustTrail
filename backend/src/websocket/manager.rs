use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

const CHANNEL_CAPACITY: usize = 64;

#[derive(Clone, Default)]
pub struct WsManager {
    channels: Arc<Mutex<HashMap<String, broadcast::Sender<String>>>>,
}

impl WsManager {
    pub fn subscribe(&self, device_id: &str) -> broadcast::Receiver<String> {
        let mut map = self.channels.lock().expect("ws mutex poisoned");
        map.entry(device_id.to_string())
            .or_insert_with(|| broadcast::channel(CHANNEL_CAPACITY).0)
            .subscribe()
    }

    pub fn broadcast(&self, device_id: &str, message: String) {
        let sender = {
            let map = self.channels.lock().expect("ws mutex poisoned");
            map.get(device_id).cloned()
        };
        if let Some(tx) = sender {
            // No active subscribers is normal; ignore SendError.
            let _ = tx.send(message);
        }
    }
}
