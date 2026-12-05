//! Stillness detection on raw counts (plan.md Phase 1, power).
//!
//! Which timeout applies is decided by [`crate::control::Control`].

use shirotaru_proto::ImuSample;

/// Gyroscope norm below ≈3 °/s at ±2000 dps (70 mdps/LSB), squared.
const GYRO_STILL_MAX_SQ: u64 = 43 * 43;
/// 0.95 g at ±16 g (0.488 mg/LSB), squared.
const ACCEL_STILL_MIN_SQ: u64 = 1947 * 1947;
/// 1.05 g at ±16 g, squared.
const ACCEL_STILL_MAX_SQ: u64 = 2151 * 2151;

fn norm_sq(v: &[i16]) -> u64 {
    v.iter()
        .map(|&x| {
            let x = u64::from(x.unsigned_abs());
            x * x
        })
        .sum()
}

/// `true` when this sample shows no motion.
pub fn is_still_sample(sample: &ImuSample) -> bool {
    let accel = norm_sq(&sample[3..]);
    norm_sq(&sample[..3]) < GYRO_STILL_MAX_SQ
        && (ACCEL_STILL_MIN_SQ..=ACCEL_STILL_MAX_SQ).contains(&accel)
}

/// Remembers when any IMU last moved.
#[derive(Debug, Clone)]
pub struct StillDetector {
    last_motion_us: u64,
}

impl StillDetector {
    /// Boot counts as motion.
    pub const fn new(now_us: u64) -> Self {
        Self {
            last_motion_us: now_us,
        }
    }

    /// Feeds samples from any IMU.
    pub fn samples(&mut self, samples: &[ImuSample], now_us: u64) {
        if samples.iter().any(|s| !is_still_sample(s)) {
            self.motion(now_us);
        }
    }

    /// Records activity such as a button press.
    pub fn motion(&mut self, now_us: u64) {
        self.last_motion_us = self.last_motion_us.max(now_us);
    }

    /// How long everything has been still.
    pub fn still_for_us(&self, now_us: u64) -> u64 {
        now_us.saturating_sub(self.last_motion_us)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REST: ImuSample = [0, 0, 0, 0, 0, 2049];

    #[test]
    fn thresholds() {
        assert!(is_still_sample(&REST));
        assert!(is_still_sample(&[24, 24, 24, 0, 0, -2000]));
        assert!(!is_still_sample(&[43, 0, 0, 0, 0, 2049]), "turning");
        assert!(!is_still_sample(&[0, 0, 0, 0, 0, 1900]), "falling");
        assert!(!is_still_sample(&[0, 0, 0, 0, 0, 2200]), "accelerating");
        assert!(!is_still_sample(&[i16::MIN; 6]), "no overflow");
    }

    #[test]
    fn motion_resets_the_timer() {
        let mut d = StillDetector::new(1_000);
        d.samples(&[REST; 3], 5_000);
        assert_eq!(d.still_for_us(5_000), 4_000);
        d.samples(&[REST, [500, 0, 0, 0, 0, 2049]], 6_000);
        assert_eq!(d.still_for_us(7_000), 1_000);
        d.motion(100); // out of order
        assert_eq!(d.still_for_us(7_000), 1_000);
    }
}
