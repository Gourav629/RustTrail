//! PPG signal conditioning (DC-block + moving-average smoothing) and BPM estimator.
//! Designed from Phase 1 hardware logs: clears stale BPM when finger is lifted and rejects spikes.

const SMOOTH_WINDOW: usize = 5; // 50 ms at 100 Hz (suppresses 50/60 Hz ambient flicker)
const MIN_AMPLITUDE_RAW: f32 = 80.0; // Below this AC swing, treat as no pulse signal
const MAX_AMPLITUDE_RAW: f32 = 1600.0; // Above this, likely finger tap/removal motion artifact
const MIN_IBI_MS: u64 = 273; // ~220 BPM ceiling
const MAX_IBI_MS: u64 = 1714; // ~35 BPM floor
const STALE_BPM_MS: u64 = 3500; // Clear BPM after 3.5 s with no valid beat

pub struct PpgProcessor {
    buf: [f32; SMOOTH_WINDOW],
    idx: usize,
    filled: usize,
    baseline: f32,
    env_peak: f32,
    env_trough: f32,
    above: bool,
    last_beat_ms: Option<u64>,
    last_bpm: Option<f32>,
    initialized: bool,
}

impl Default for PpgProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl PpgProcessor {
    pub fn new() -> Self {
        Self {
            buf: [0.0; SMOOTH_WINDOW],
            idx: 0,
            filled: 0,
            baseline: 0.0,
            env_peak: 0.0,
            env_trough: 0.0,
            above: false,
            last_beat_ms: None,
            last_bpm: None,
            initialized: false,
        }
    }

    /// Processes one valid raw ADC sample (100 Hz) and returns `(ac_filtered, current_bpm)`.
    /// Pass `is_artifact = true` to avoid feeding motion spikes into peak/BPM tracking.
    pub fn update(&mut self, raw: u16, now_ms: u64, is_artifact: bool) -> (f32, Option<f32>) {
        // Expire stale BPM whenever no beat arrives for STALE_BPM_MS.
        if let Some(prev) = self.last_beat_ms {
            if now_ms.saturating_sub(prev) > STALE_BPM_MS {
                self.last_bpm = None;
                self.last_beat_ms = None;
                self.above = false;
            }
        }

        if is_artifact {
            self.above = false;
            return (0.0, self.last_bpm);
        }

        let x = raw as f32;
        if !self.initialized {
            self.baseline = x;
            self.initialized = true;
        }

        // 5-sample moving average low-pass.
        self.buf[self.idx] = x;
        self.idx = (self.idx + 1) % SMOOTH_WINDOW;
        if self.filled < SMOOTH_WINDOW {
            self.filled += 1;
        }
        let smoothed = self.buf[..self.filled].iter().sum::<f32>() / self.filled as f32;

        // Slow DC-tracking high-pass (~0.3 Hz corner at 100 Hz).
        self.baseline = self.baseline * 0.98 + smoothed * 0.02;
        let ac = smoothed - self.baseline;

        // Decaying AC peak/trough envelope.
        self.env_peak = (self.env_peak * 0.992).max(ac);
        self.env_trough = (self.env_trough * 0.992).min(ac);

        let amp = self.env_peak - self.env_trough;
        if !(MIN_AMPLITUDE_RAW..=MAX_AMPLITUDE_RAW).contains(&amp) {
            self.above = false;
            return (ac, self.last_bpm);
        }

        let hi_thresh = self.env_trough + amp * 0.65;
        let lo_thresh = self.env_trough + amp * 0.40;

        if !self.above && ac > hi_thresh {
            self.above = true;
            if let Some(prev) = self.last_beat_ms {
                let dt_ms = now_ms.saturating_sub(prev);
                if (MIN_IBI_MS..=MAX_IBI_MS).contains(&dt_ms) {
                    let inst = 60_000.0 / dt_ms as f32;
                    self.last_bpm = Some(match self.last_bpm {
                        Some(old) => old * 0.7 + inst * 0.3,
                        None => inst,
                    });
                    self.last_beat_ms = Some(now_ms);
                } else if dt_ms > MAX_IBI_MS {
                    self.last_beat_ms = Some(now_ms);
                }
            } else {
                self.last_beat_ms = Some(now_ms);
            }
        } else if self.above && ac < lo_thresh {
            self.above = false;
        }

        (ac, self.last_bpm)
    }

    pub fn has_signal(&self) -> bool {
        let amp = self.env_peak - self.env_trough;
        (MIN_AMPLITUDE_RAW..=MAX_AMPLITUDE_RAW).contains(&amp)
    }

    pub fn current_bpm(&self) -> Option<f32> {
        self.last_bpm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_75_bpm_and_clears_when_finger_lifts() {
        let mut p = PpgProcessor::new();
        let mut bpm = None;
        for i in 0..800u64 {
            let t = i * 10;
            let phase = (t % 800) as f32 / 800.0;
            let raw = if phase < 0.15 { 2200 } else { 1800 };
            bpm = p.update(raw, t, false).1;
        }
        let b = bpm.expect("expected 75 BPM");
        assert!((b - 75.0).abs() < 3.0, "got bpm={b}");

        // Hold flat idle signal for > STALE_BPM_MS: BPM must clear to None.
        for i in 800..1300u64 {
            bpm = p.update(1800, i * 10, false).1;
        }
        assert!(bpm.is_none(), "expected stale BPM to clear, got {bpm:?}");
        assert!(!p.has_signal());
    }

    #[test]
    fn ignores_motion_artifacts() {
        let mut p = PpgProcessor::new();
        for i in 0..300u64 {
            let _ = p.update(1800, i * 10, false);
        }
        let (ac, bpm) = p.update(4000, 3000, true);
        assert_eq!(ac, 0.0);
        assert!(bpm.is_none());
    }
}
