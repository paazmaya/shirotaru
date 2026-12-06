//! Yaw uncertainty and the drift detector (plan.md Phase 2, decisions Q2 and
//! D33, D39).
//!
//! `σ_yaw` is a bound on the heading error. While the magnetometer is
//! trusted it relaxes to a small floor. Without a trusted field it grows with
//! the nominal gyro bias instability and with the disagreement of the two
//! gyros. Warnings never block scoring (D39).

/// Tunable values; the defaults are the plan's starting points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriftConfig {
    /// Nominal bias instability, rad/s (0.1 °/s).
    pub bias_instability: f64,
    /// Share of the red/blue gyro disagreement that becomes yaw uncertainty.
    pub disagreement_gain: f64,
    /// Bound while the magnetometer is trusted, radians (3°).
    pub mag_bound: f64,
    /// Time constant of the relaxation to that bound, seconds.
    pub relax_s: f64,
    /// Trust at or above which the magnetometer counts as trusted.
    pub trust_threshold: f64,
    /// `DriftSuspected` is raised above this, radians (5°).
    pub drift_threshold: f64,
    /// `σ_yaw` right after a zero, radians (0.5°).
    pub zero_sigma: f64,
}

impl Default for DriftConfig {
    fn default() -> Self {
        DriftConfig {
            bias_instability: 0.1f64.to_radians(),
            disagreement_gain: 0.01,
            mag_bound: 3f64.to_radians(),
            relax_s: 2.0,
            trust_threshold: 0.4,
            drift_threshold: 5f64.to_radians(),
            zero_sigma: 0.5f64.to_radians(),
        }
    }
}

/// Where the heading currently comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingSource {
    /// A trusted magnetic field holds the heading.
    Magnetic,
    /// Gyro integration only.
    GyroOnly,
}

/// Something the app may show; none of them stops recording or scoring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DriftEvent {
    /// Trust dropped; clears itself.
    MagDisturbed {
        /// Time the disturbance started, seconds.
        since: f64,
        /// Disagreement of the two ends at that moment, µT.
        d: f64,
    },
    /// Trust returned.
    MagRecovered {
        /// Time of recovery, seconds.
        at: f64,
    },
    /// `σ_yaw` exceeded the threshold without a trusted field.
    DriftSuspected {
        /// The uncertainty bound, degrees.
        estimated_deg: f64,
    },
    /// `σ_yaw` is back under the threshold.
    DriftCleared,
}

/// Tracks `σ_yaw` and raises [`DriftEvent`]s.
#[derive(Debug, Clone)]
pub struct DriftDetector {
    cfg: DriftConfig,
    sigma: f64,
    trusted: bool,
    disturbed_since: Option<f64>,
    drift_flag: bool,
}

impl DriftDetector {
    /// A detector that starts at the zero uncertainty.
    pub fn new(cfg: DriftConfig) -> Self {
        DriftDetector {
            sigma: cfg.zero_sigma,
            cfg,
            trusted: false,
            disturbed_since: None,
            drift_flag: false,
        }
    }

    /// Current heading uncertainty, radians.
    pub fn sigma_yaw(&self) -> f64 {
        self.sigma
    }

    /// Where the heading comes from right now.
    pub fn heading_source(&self) -> HeadingSource {
        if self.trusted {
            HeadingSource::Magnetic
        } else {
            HeadingSource::GyroOnly
        }
    }

    /// Start of the current disturbance, if any.
    pub fn disturbed_since(&self) -> Option<f64> {
        self.disturbed_since
    }

    /// Whether drift is currently suspected.
    pub fn drift_suspected(&self) -> bool {
        self.drift_flag
    }

    /// Resets after a session-zero or re-zero: both warnings are cleared.
    pub fn re_zero(&mut self) {
        self.sigma = self.cfg.zero_sigma;
        self.disturbed_since = None;
        self.drift_flag = false;
    }

    /// Advances by `dt` seconds at time `t`.
    ///
    /// `mag` is `(trust, d)` of the combined field when one exists;
    /// `disagreement` is `|ω_red − ω_blue|` in rad/s.
    pub fn update(
        &mut self,
        t: f64,
        dt: f64,
        mag: Option<(f64, f64)>,
        disagreement: f64,
    ) -> Vec<DriftEvent> {
        let mut events = Vec::new();
        self.trusted = mag.is_some_and(|(trust, _)| trust >= self.cfg.trust_threshold);

        match mag {
            Some((_, d)) if !self.trusted => {
                if self.disturbed_since.is_none() {
                    self.disturbed_since = Some(t);
                    events.push(DriftEvent::MagDisturbed { since: t, d });
                }
            }
            Some(_) if self.disturbed_since.take().is_some() => {
                events.push(DriftEvent::MagRecovered { at: t })
            }
            Some(_) | None => {}
        }

        if self.trusted {
            // The field holds the heading: the bound can only come down to it.
            if self.sigma > self.cfg.mag_bound {
                let k = 1.0 - (-dt / self.cfg.relax_s).exp();
                self.sigma += (self.cfg.mag_bound - self.sigma) * k;
            }
        } else {
            self.sigma +=
                (self.cfg.bias_instability + self.cfg.disagreement_gain * disagreement) * dt;
        }

        let over = self.sigma > self.cfg.drift_threshold && !self.trusted;
        if over && !self.drift_flag {
            self.drift_flag = true;
            events.push(DriftEvent::DriftSuspected {
                estimated_deg: self.sigma.to_degrees(),
            });
        } else if self.drift_flag && self.sigma <= self.cfg.drift_threshold {
            self.drift_flag = false;
            events.push(DriftEvent::DriftCleared);
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(
        d: &mut DriftDetector,
        from: f64,
        secs: f64,
        mag: Option<(f64, f64)>,
        dis: f64,
    ) -> Vec<DriftEvent> {
        let dt = 0.01;
        let mut out = Vec::new();
        for i in 0..(secs / dt) as usize {
            out.extend(d.update(from + i as f64 * dt, dt, mag, dis));
        }
        out
    }

    #[test]
    fn a_trusted_field_bounds_sigma() {
        let mut d = DriftDetector::new(DriftConfig::default());
        assert_eq!(d.heading_source(), HeadingSource::GyroOnly);
        run(&mut d, 0.0, 30.0, Some((1.0, 0.1)), 0.0);
        assert_eq!(d.heading_source(), HeadingSource::Magnetic);
        assert!(
            (d.sigma_yaw().to_degrees() - 0.5).abs() < 1e-6,
            "a trusted field never raises σ"
        );
        // After a long gyro-only stretch, a trusted field pulls σ down to the bound.
        run(&mut d, 30.0, 70.0, None, 0.0);
        assert!(d.sigma_yaw().to_degrees() > 7.0);
        run(&mut d, 100.0, 30.0, Some((1.0, 0.1)), 0.0);
        assert!(
            (d.sigma_yaw().to_degrees() - 3.0).abs() < 0.05,
            "{}",
            d.sigma_yaw().to_degrees()
        );
        assert!(!d.drift_suspected());
    }

    #[test]
    fn without_a_field_sigma_grows_until_drift_is_suspected() {
        let mut d = DriftDetector::new(DriftConfig::default());
        let events = run(&mut d, 0.0, 60.0, None, 0.0);
        let suspected: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                DriftEvent::DriftSuspected { estimated_deg } => Some(*estimated_deg),
                _ => None,
            })
            .collect();
        assert_eq!(suspected.len(), 1, "raised exactly once: {events:?}");
        assert!((suspected[0] - 5.0).abs() < 0.1);
        assert!(d.drift_suspected());
        // 0.5° + 0.1 °/s · 60 s = 6.5°.
        assert!((d.sigma_yaw().to_degrees() - 6.5).abs() < 0.05);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, DriftEvent::MagDisturbed { .. }))
        );
    }

    #[test]
    fn gyro_disagreement_adds_uncertainty() {
        let mut calm = DriftDetector::new(DriftConfig::default());
        let mut shaky = DriftDetector::new(DriftConfig::default());
        run(&mut calm, 0.0, 10.0, None, 0.0);
        run(&mut shaky, 0.0, 10.0, None, 1.0);
        assert!(shaky.sigma_yaw() > calm.sigma_yaw() + 0.05);
    }

    #[test]
    fn a_disturbance_is_reported_once_and_clears_itself() {
        let mut d = DriftDetector::new(DriftConfig::default());
        run(&mut d, 0.0, 5.0, Some((1.0, 0.1)), 0.0);
        let events = run(&mut d, 5.0, 50.0, Some((0.0, 6.0)), 0.0);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, DriftEvent::DriftSuspected { .. }))
        );
        let disturbed: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, DriftEvent::MagDisturbed { .. }))
            .collect();
        assert_eq!(disturbed.len(), 1);
        match disturbed[0] {
            DriftEvent::MagDisturbed { since, d } => {
                assert!((since - 5.0).abs() < 0.02);
                assert_eq!(*d, 6.0);
            }
            _ => unreachable!(),
        }
        assert_eq!(
            d.disturbed_since().map(|s| (s - 5.0).abs() < 0.02),
            Some(true)
        );
        let events = run(&mut d, 55.0, 20.0, Some((1.0, 0.1)), 0.0);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, DriftEvent::MagRecovered { .. }))
                .count(),
            1
        );
        assert!(d.disturbed_since().is_none());
        assert!(
            events.iter().any(|e| matches!(e, DriftEvent::DriftCleared)),
            "{events:?}"
        );
        assert!(d.sigma_yaw().to_degrees() < 3.2);
    }

    #[test]
    fn re_zero_clears_both_warnings() {
        let mut d = DriftDetector::new(DriftConfig::default());
        run(&mut d, 0.0, 70.0, Some((0.0, 9.0)), 0.0);
        assert!(d.drift_suspected() && d.disturbed_since().is_some());
        d.re_zero();
        assert!(!d.drift_suspected() && d.disturbed_since().is_none());
        assert!((d.sigma_yaw().to_degrees() - 0.5).abs() < 1e-9);
        let again = run(&mut d, 70.0, 1.0, Some((0.0, 9.0)), 0.0);
        assert!(
            again
                .iter()
                .any(|e| matches!(e, DriftEvent::MagDisturbed { .. }))
        );
    }
}
