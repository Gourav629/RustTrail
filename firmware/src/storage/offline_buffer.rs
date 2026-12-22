//! Bounded FIFO ring buffer for telemetry packets during temporary internet outages.
//! shortcut: stored in RAM only (lost on reboot); add NVS/flash spooling if power-loss durability is needed.

use std::collections::VecDeque;

pub struct OfflineBuffer<T> {
    items: VecDeque<T>,
    capacity: usize,
    dropped_total: u64,
}

impl<T> OfflineBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "buffer capacity must be > 0");
        Self {
            items: VecDeque::with_capacity(capacity),
            capacity,
            dropped_total: 0,
        }
    }

    /// Appends an item, evicting the oldest when full so memory stays bounded.
    pub fn push(&mut self, item: T) {
        if self.items.len() == self.capacity {
            let _ = self.items.pop_front();
            self.dropped_total += 1;
        }
        self.items.push_back(item);
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    /// Returns a dropped item back to the front (e.g., if publish failed mid-drain).
    pub fn push_front(&mut self, item: T) {
        if self.items.len() == self.capacity {
            let _ = self.items.pop_back();
            self.dropped_total += 1;
        }
        self.items.push_front(item);
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn dropped_total(&self) -> u64 {
        self.dropped_total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_oldest_and_counts_drops() {
        let mut buf = OfflineBuffer::new(3);
        buf.push(1);
        buf.push(2);
        buf.push(3);
        buf.push(4);
        assert_eq!(buf.len(), 3);
        assert_eq!(buf.dropped_total(), 1);
        assert_eq!(buf.pop_front(), Some(2));
        assert_eq!(buf.pop_front(), Some(3));
        assert_eq!(buf.pop_front(), Some(4));
        assert_eq!(buf.pop_front(), None);
    }
}
