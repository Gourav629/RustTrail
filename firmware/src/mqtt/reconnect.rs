//! Exponential backoff helper for MQTT connection attempts (host-testable).

pub struct Backoff {
    min_ms: u64,
    max_ms: u64,
    current_ms: u64,
    next_attempt_ms: u64,
}

impl Backoff {
    pub fn new(min_ms: u64, max_ms: u64) -> Self {
        Self {
            min_ms,
            max_ms,
            current_ms: min_ms,
            next_attempt_ms: 0,
        }
    }

    pub fn ready(&self, now_ms: u64) -> bool {
        now_ms >= self.next_attempt_ms
    }

    pub fn record_failure(&mut self, now_ms: u64) -> u64 {
        let wait = self.current_ms;
        self.next_attempt_ms = now_ms.saturating_add(wait);
        self.current_ms = (self.current_ms.saturating_mul(2)).min(self.max_ms);
        wait
    }

    pub fn reset(&mut self) {
        self.current_ms = self.min_ms;
        self.next_attempt_ms = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_up_to_max_and_resets() {
        let mut b = Backoff::new(1_000, 5_000);
        assert!(b.ready(0));
        assert_eq!(b.record_failure(0), 1_000);
        assert!(!b.ready(999));
        assert!(b.ready(1_000));
        assert_eq!(b.record_failure(1_000), 2_000);
        assert_eq!(b.record_failure(3_000), 4_000);
        assert_eq!(b.record_failure(7_000), 5_000);
        b.reset();
        assert!(b.ready(0));
    }
}
