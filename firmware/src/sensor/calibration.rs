//! HW-827 baseline calibration tracker (DC resting offset near ~VCC/2 ≈ 1650 mV).

/// Tracks slow baseline drift so downstream filters/diagnostics know the sensor resting point.
pub struct BaselineCalibrator {
    baseline_mv: Option<f32>,
    alpha: f32,
}

impl Default for BaselineCalibrator {
    fn default() -> Self {
        Self::new(0.01)
    }
}

impl BaselineCalibrator {
    pub fn new(alpha: f32) -> Self {
        Self {
            baseline_mv: None,
            alpha,
        }
    }

    /// Updates the resting DC offset and returns the AC-centered deviation in mV.
    pub fn update(&mut self, mv: u16) -> f32 {
        let x = mv as f32;
        let base = match self.baseline_mv {
            Some(b) => b * (1.0 - self.alpha) + x * self.alpha,
            None => x,
        };
        self.baseline_mv = Some(base);
        x - base
    }

    pub fn baseline_mv(&self) -> Option<f32> {
        self.baseline_mv
    }

    /// Flags severe supply/bias drift outside typical 3.3 V HW-827 midpoint (1100..2200 mV).
    pub fn is_bias_sane(&self) -> bool {
        match self.baseline_mv {
            Some(b) => (1100.0..=2200.0).contains(&b),
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_midpoint_and_rejects_bad_bias() {
        let mut cal = BaselineCalibrator::new(0.1);
        for _ in 0..20 {
            cal.update(1650);
        }
        assert!(cal.is_bias_sane());
        assert!((cal.baseline_mv().unwrap() - 1650.0).abs() < 1.0);

        let mut bad = BaselineCalibrator::new(0.5);
        for _ in 0..10 {
            bad.update(500);
        }
        assert!(!bad.is_bias_sane());
    }
}
