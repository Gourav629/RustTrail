//! Pure-Rust HW-827 PPG sample validation (host-testable).

/// Classic ESP32 12-bit ADC bounds.
pub const ADC_MAX_RAW: u16 = 4095;
/// Samples within these margins are treated as floating/shorted to a rail.
pub const RAIL_LOW_RAW: u16 = 40;
pub const RAIL_HIGH_RAW: u16 = 4055;
/// Consecutive nearly-identical samples before flagging a flatline / sensor fault.
pub const FLATLINE_SAMPLES: usize = 300; // 3 s at 100 Hz
pub const FLATLINE_DELTA_RAW: u16 = 4;
/// Single-sample step larger than this indicates finger placement/removal or loose wire.
pub const MOTION_SPIKE_STEP_RAW: u16 = 700;

/// Sensor health derived strictly from real ADC readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorStatus {
    WarmingUp,
    Active,
    NoSignal,
    MotionArtifact,
    RailLow,
    RailHigh,
    Flatline,
    OutOfRange,
}

impl SensorStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WarmingUp => "warming_up",
            Self::Active => "active",
            Self::NoSignal => "no_signal",
            Self::MotionArtifact => "motion_artifact",
            Self::RailLow => "fault_rail_low",
            Self::RailHigh => "fault_rail_high",
            Self::Flatline => "fault_flatline",
            Self::OutOfRange => "fault_out_of_range",
        }
    }
}

/// Validates electrical bounds, rail faults, flatlines, and sudden motion spikes.
pub struct SampleValidator {
    prev_raw: Option<u16>,
    min_raw: u16,
    max_raw: u16,
    window_count: usize,
    rail_low_count: usize,
    rail_high_count: usize,
    spike_cooldown: usize,
    last_status: SensorStatus,
}

impl Default for SampleValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl SampleValidator {
    pub fn new() -> Self {
        Self {
            prev_raw: None,
            min_raw: u16::MAX,
            max_raw: 0,
            window_count: 0,
            rail_low_count: 0,
            rail_high_count: 0,
            spike_cooldown: 0,
            last_status: SensorStatus::WarmingUp,
        }
    }

    pub fn push(&mut self, raw: u16) -> SensorStatus {
        if raw > ADC_MAX_RAW {
            self.last_status = SensorStatus::OutOfRange;
            return self.last_status;
        }

        if raw <= RAIL_LOW_RAW {
            self.rail_low_count = self.rail_low_count.saturating_add(1);
            self.rail_high_count = 0;
        } else if raw >= RAIL_HIGH_RAW {
            self.rail_high_count = self.rail_high_count.saturating_add(1);
            self.rail_low_count = 0;
        } else {
            self.rail_low_count = 0;
            self.rail_high_count = 0;
        }

        if self.rail_low_count >= 50 {
            self.prev_raw = Some(raw);
            self.last_status = SensorStatus::RailLow;
            return self.last_status;
        }
        if self.rail_high_count >= 50 {
            self.prev_raw = Some(raw);
            self.last_status = SensorStatus::RailHigh;
            return self.last_status;
        }

        let is_spike = self
            .prev_raw
            .is_some_and(|p| raw.abs_diff(p) >= MOTION_SPIKE_STEP_RAW);
        self.prev_raw = Some(raw);

        if is_spike {
            // 500 ms settling window after finger tap/lift or wire bump.
            self.spike_cooldown = 50;
            self.last_status = SensorStatus::MotionArtifact;
            return self.last_status;
        }
        if self.spike_cooldown > 0 {
            self.spike_cooldown -= 1;
            self.last_status = SensorStatus::MotionArtifact;
            return self.last_status;
        }

        self.min_raw = self.min_raw.min(raw);
        self.max_raw = self.max_raw.max(raw);
        self.window_count += 1;

        if self.window_count >= FLATLINE_SAMPLES {
            let span = self.max_raw.saturating_sub(self.min_raw);
            self.last_status = if span <= FLATLINE_DELTA_RAW {
                SensorStatus::Flatline
            } else {
                SensorStatus::Active
            };
            self.min_raw = raw;
            self.max_raw = raw;
            self.window_count = 1;
        } else if self.last_status == SensorStatus::WarmingUp
            || self.last_status == SensorStatus::MotionArtifact
        {
            self.last_status = SensorStatus::Active;
        }

        self.last_status
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_out_of_range() {
        let mut v = SampleValidator::new();
        assert_eq!(v.push(4096), SensorStatus::OutOfRange);
    }

    #[test]
    fn flags_rail_low_and_high() {
        let mut v = SampleValidator::new();
        for _ in 0..49 {
            assert_ne!(v.push(10), SensorStatus::RailLow);
        }
        assert_eq!(v.push(10), SensorStatus::RailLow);

        for _ in 0..49 {
            assert_ne!(v.push(4090), SensorStatus::RailHigh);
        }
        assert_eq!(v.push(4090), SensorStatus::RailHigh);
    }

    #[test]
    fn detects_flatline_and_recovery() {
        let mut v = SampleValidator::new();
        let mut status = SensorStatus::WarmingUp;
        for _ in 0..FLATLINE_SAMPLES {
            status = v.push(2000);
        }
        assert_eq!(status, SensorStatus::Flatline);

        for i in 0..FLATLINE_SAMPLES {
            let sample = if i % 2 == 0 { 1800 } else { 2100 };
            status = v.push(sample);
        }
        assert_eq!(status, SensorStatus::Active);
    }

    #[test]
    fn flags_motion_spike_and_recovers() {
        let mut v = SampleValidator::new();
        assert_eq!(v.push(1800), SensorStatus::Active);
        assert_eq!(v.push(3000), SensorStatus::MotionArtifact);
        for _ in 0..50 {
            assert_eq!(v.push(3000), SensorStatus::MotionArtifact);
        }
        assert_eq!(v.push(3005), SensorStatus::Active);
    }
}
