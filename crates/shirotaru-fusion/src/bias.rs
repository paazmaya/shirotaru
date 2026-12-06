//! Stillness detection and per-end gyro bias estimation (plan.md Phase 2,
//! decisions Q2 and D33).

use crate::units::{GRAVITY, Vec3};

/// Thresholds of a still window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StillConfig {
    /// Angular rate below this, rad/s (1.5 °/s).
    pub omega_max: f64,
    /// `| |f| − g |` below this fraction of g (0.05).
    pub accel_dev_max: f64,
    /// Both must hold for at least this long, seconds (0.3).
    pub min_s: f64,
}

impl Default for StillConfig {
    fn default() -> Self {
        StillConfig {
            omega_max: 1.5f64.to_radians(),
            accel_dev_max: 0.05,
            min_s: 0.3,
        }
    }
}

/// Detects windows in which the stick does not move.
#[derive(Debug, Clone)]
pub struct StillDetector {
    cfg: StillConfig,
    run_s: f64,
}

impl StillDetector {
    /// A detector with the given thresholds.
    pub fn new(cfg: StillConfig) -> Self {
        StillDetector { cfg, run_s: 0.0 }
    }

    /// Feeds one step. `omega` is the centre angular rate with the current
    /// bias removed; `f_norm` the centre specific force magnitude, or `None`
    /// when it is not available (which never counts as still).
    pub fn update(&mut self, dt: f64, omega: f64, f_norm: Option<f64>) -> bool {
        let quiet = omega < self.cfg.omega_max
            && f_norm.is_some_and(|f| (f - GRAVITY).abs() / GRAVITY < self.cfg.accel_dev_max);
        if quiet {
            self.run_s += dt;
        } else {
            self.run_s = 0.0;
        }
        self.run_s >= self.cfg.min_s
    }

    /// Forgets the current window.
    pub fn reset(&mut self) {
        self.run_s = 0.0;
    }
}

/// Gyro bias of one end, learned from still windows.
#[derive(Debug, Clone)]
pub struct GyroBias {
    est: Vec3,
    seeded: bool,
    sum: Vec3,
    n: u32,
    window_s: f64,
    run_s: f64,
    alpha: f64,
}

impl GyroBias {
    /// An estimator that updates once per `window_s` of stillness, blending
    /// each window mean into the estimate with weight `alpha`.
    pub fn new(window_s: f64, alpha: f64) -> Self {
        GyroBias {
            est: Vec3::zeros(),
            seeded: false,
            sum: Vec3::zeros(),
            n: 0,
            window_s,
            run_s: 0.0,
            alpha,
        }
    }

    /// Starts from a stored bias (floor-zero or the previous session).
    pub fn seed(&mut self, bias: Vec3) {
        self.est = bias;
        self.seeded = true;
    }

    /// The current estimate, rad/s.
    pub fn estimate(&self) -> Vec3 {
        self.est
    }

    /// Whether a value was seeded or learned yet.
    pub fn is_known(&self) -> bool {
        self.seeded
    }

    /// Feeds one gyro sample (before bias removal) and whether the stick is
    /// still.
    pub fn update(&mut self, omega_raw: &Vec3, still: bool, dt: f64) {
        if !still {
            self.sum = Vec3::zeros();
            self.n = 0;
            self.run_s = 0.0;
            return;
        }
        self.sum += omega_raw;
        self.n += 1;
        self.run_s += dt;
        if self.run_s + 1e-9 >= self.window_s {
            let mean = self.sum / f64::from(self.n);
            if self.seeded {
                self.est += (mean - self.est) * self.alpha;
            } else {
                self.est = mean;
                self.seeded = true;
            }
            self.sum = Vec3::zeros();
            self.n = 0;
            self.run_s = 0.0;
        }
    }
}

impl Default for GyroBias {
    fn default() -> Self {
        GyroBias::new(0.3, 0.3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_window_needs_300_ms_of_both_conditions() {
        let mut d = StillDetector::new(StillConfig::default());
        let dt = 0.01;
        let mut first = None;
        for i in 0..50 {
            if d.update(dt, 0.0, Some(GRAVITY)) && first.is_none() {
                first = Some(i);
            }
        }
        assert_eq!(first, Some(29), "30 steps of 10 ms");
        assert!(
            !d.update(dt, 0.1, Some(GRAVITY)),
            "moving breaks the window"
        );
        assert!(
            !d.update(dt, 0.0, Some(GRAVITY * 1.2)),
            "force off by more than 0.05 g"
        );
        assert!(
            !d.update(dt, 0.0, None),
            "no force means not provably still"
        );
        for _ in 0..40 {
            d.update(dt, 0.0, Some(GRAVITY));
        }
        d.reset();
        assert!(!d.update(dt, 0.0, Some(GRAVITY)));
    }

    #[test]
    fn learns_a_constant_bias_from_still_windows() {
        let truth = Vec3::new(0.004, -0.002, 0.0015);
        let mut b = GyroBias::default();
        assert!(!b.is_known());
        for _ in 0..200 {
            b.update(&truth, true, 0.01);
        }
        assert!(b.is_known());
        assert!((b.estimate() - truth).norm() < 1e-12);
    }

    #[test]
    fn ignores_motion_and_resets_the_window() {
        let mut b = GyroBias::default();
        let truth = Vec3::new(0.01, 0.0, 0.0);
        for i in 0..100 {
            // Two thirds of a window, then a move, repeatedly: never completes.
            let still = i % 20 < 19;
            b.update(
                &if still {
                    truth
                } else {
                    Vec3::new(2.0, 0.0, 0.0)
                },
                still,
                0.01,
            );
        }
        assert!(!b.is_known(), "no window of 0.3 s was ever complete");
    }

    #[test]
    fn seeded_estimates_blend_and_track_slow_changes() {
        let mut b = GyroBias::new(0.1, 0.5);
        b.seed(Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(b.estimate().x, 1.0);
        for _ in 0..10 {
            b.update(&Vec3::zeros(), true, 0.01);
        }
        assert!(
            (b.estimate().x - 0.5).abs() < 1e-12,
            "one window, alpha 0.5"
        );
        for _ in 0..200 {
            b.update(&Vec3::zeros(), true, 0.01);
        }
        assert!(b.estimate().x < 1e-4);
    }
}
