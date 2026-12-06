//! Magnetic calibration: hard-iron and soft-iron fit, quality metrics and the
//! axis check (plan.md Phase 2, §2.5).

use magcal::{MagCal, SolverTier};
use nalgebra::Matrix3;
use shirotaru_proto::End;
use thiserror::Error;

use crate::calib::MagCalibration;
use crate::units::{Vec3, angle_between, matrix_from_i8};

/// Directions of the 26 coverage bins: every non-zero `{-1, 0, 1}³` vector.
pub fn sphere_bins() -> Vec<Vec3> {
    let mut bins = Vec::with_capacity(26);
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                if x != 0 || y != 0 || z != 0 {
                    bins.push(Vec3::new(f64::from(x), f64::from(y), f64::from(z)).normalize());
                }
            }
        }
    }
    bins
}

/// Index of the bin nearest to `direction`.
pub fn bin_of(bins: &[Vec3], direction: &Vec3) -> usize {
    let mut best = 0;
    let mut best_dot = f64::NEG_INFINITY;
    for (i, b) in bins.iter().enumerate() {
        let d = b.dot(direction);
        if d > best_dot {
            best_dot = d;
            best = i;
        }
    }
    best
}

/// Number of the 26 bins that contain at least one direction.
pub fn coverage(directions: impl IntoIterator<Item = Vec3>) -> usize {
    let bins = sphere_bins();
    let mut hit = [false; 26];
    for d in directions {
        if d.norm() > 1e-9 {
            hit[bin_of(&bins, &d.normalize())] = true;
        }
    }
    hit.iter().filter(|h| **h).count()
}

/// Smallest direction coverage that passes (plan.md §2.5).
pub const MIN_COVERAGE_BINS: usize = 20;
/// Largest residual spread of the corrected magnitude, percent.
pub const MAX_SPREAD_PCT: f64 = 5.0;
/// Largest soft-iron condition number accepted (starting value).
pub const MAX_CONDITION: f64 = 3.0;

/// How good a magnetic calibration is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagQuality {
    /// Occupied direction bins of 26.
    pub coverage_bins: usize,
    /// Standard deviation of `|m'|` as a percentage of its mean.
    pub spread_pct: f64,
    /// Ratio of the largest to the smallest singular value of the soft-iron matrix.
    pub condition_number: f64,
    /// Mean corrected magnitude in µT.
    pub field_ut: f64,
    /// All three thresholds are met.
    pub passes: bool,
}

/// A fitted calibration and its quality.
#[derive(Debug, Clone, PartialEq)]
pub struct MagFit {
    /// The calibration to store.
    pub calibration: MagCalibration,
    /// Quality metrics of the fit.
    pub quality: MagQuality,
}

/// Why a fit failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MagFitError {
    /// Too few samples for any fit.
    #[error("not enough magnetometer samples: {provided} of at least {required}")]
    NotEnoughSamples {
        /// Samples given.
        provided: usize,
        /// Samples required.
        required: usize,
    },
    /// The samples do not span enough orientations, or are not finite.
    #[error("the samples do not span enough orientations for a fit")]
    Degenerate,
}

fn soft_matrix(cal: &MagCalibration) -> Matrix3<f64> {
    Matrix3::from_fn(|r, c| cal.soft_iron[r][c])
}

/// Computes the quality of `cal` against the raw `samples`.
pub fn assess(cal: &MagCalibration, samples: &[[i16; 3]]) -> MagQuality {
    let s = soft_matrix(cal);
    let h = Vec3::from(cal.hard_iron);
    let corrected: Vec<Vec3> = samples
        .iter()
        .map(|r| s * (Vec3::new(f64::from(r[0]), f64::from(r[1]), f64::from(r[2])) - h))
        .collect();
    let norms: Vec<f64> = corrected.iter().map(|v| v.norm()).collect();
    let n = norms.len().max(1) as f64;
    let mean = norms.iter().sum::<f64>() / n;
    let var = norms.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let spread_pct = if mean > 0.0 {
        var.sqrt() / mean * 100.0
    } else {
        f64::INFINITY
    };
    let sv = s.singular_values();
    let (lo, hi) = (sv.min(), sv.max());
    let condition_number = if lo > 1e-12 { hi / lo } else { f64::INFINITY };
    let coverage_bins = coverage(corrected);
    MagQuality {
        coverage_bins,
        spread_pct,
        condition_number,
        field_ut: mean * cal.ut_per_lsb,
        passes: coverage_bins >= MIN_COVERAGE_BINS
            && spread_pct < MAX_SPREAD_PCT
            && condition_number < MAX_CONDITION,
    }
}

/// Fits hard-iron and soft-iron terms from a rotation sweep of one end.
///
/// With at least 150 samples the full ellipsoid is solved, otherwise the
/// solver tier follows the sample count. The mounting `R_sm` starts as the
/// end's `R_sb` and is refined by [`axis_check`].
pub fn fit_mag_calibration(
    end: End,
    samples: &[[i16; 3]],
    ut_per_lsb: f64,
) -> Result<MagFit, MagFitError> {
    let required = SolverTier::Sphere.min_samples_required();
    if samples.len() < required {
        return Err(MagFitError::NotEnoughSamples {
            provided: samples.len(),
            required,
        });
    }
    let fit = MagCal::fit(samples).map_err(|e| match e {
        magcal::FitError::NotEnoughSamples {
            provided,
            minimum_required,
        } => MagFitError::NotEnoughSamples {
            provided,
            required: minimum_required,
        },
        _ => MagFitError::Degenerate,
    })?;
    let mut calibration = MagCalibration::uncalibrated(end, ut_per_lsb);
    calibration.hard_iron = fit.hard_iron.map(f64::from);
    calibration.soft_iron = fit.soft_iron.map(|row| row.map(f64::from));
    let quality = assess(&calibration, samples);
    Ok(MagFit {
        calibration,
        quality,
    })
}

/// Rotation matrices of the 24 proper signed axis permutations.
pub fn proper_permutations() -> Vec<[[i8; 3]; 3]> {
    let perms = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    let mut out = Vec::new();
    for p in perms {
        for signs in 0..8u8 {
            let mut m = [[0i8; 3]; 3];
            for (row, &col) in p.iter().enumerate() {
                m[row][col] = if signs >> row & 1 == 1 { -1 } else { 1 };
            }
            if matrix_from_i8(&m).determinant() > 0.5 {
                out.push(m);
            }
        }
    }
    out
}

/// One pairing of a calibrated sensor-frame field and the gravity direction
/// in the body frame, taken at the same instant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisSample {
    /// Calibrated field in the magnetometer's own axes.
    pub field_sensor: Vec3,
    /// Gravity (up) direction in the body frame, from the filter or the
    /// low-passed accelerometer.
    pub up_body: Vec3,
}

/// Result of the axis check.
#[derive(Debug, Clone, PartialEq)]
pub struct AxisCheck {
    /// The mapping with the smallest variance of the field-to-gravity angle.
    pub best: [[i8; 3]; 3],
    /// That variance, rad².
    pub best_variance: f64,
    /// Variance of the next best mapping, rad².
    pub runner_up_variance: f64,
    /// The best mapping is clearly better than the runner-up (at least 4×).
    pub confident: bool,
}

/// Picks the magnetometer-to-body mapping `R_sm` among the 24 proper axis
/// permutations that keeps the field-to-gravity angle most constant.
pub fn axis_check(samples: &[AxisSample]) -> Option<AxisCheck> {
    if samples.len() < 10 {
        return None;
    }
    let mut scored: Vec<([[i8; 3]; 3], f64)> = proper_permutations()
        .into_iter()
        .map(|m| {
            let r = matrix_from_i8(&m);
            let angles: Vec<f64> = samples
                .iter()
                .map(|s| angle_between(&(r * s.field_sensor), &s.up_body))
                .collect();
            let n = angles.len() as f64;
            let mean = angles.iter().sum::<f64>() / n;
            let var = angles.iter().map(|a| (a - mean).powi(2)).sum::<f64>() / n;
            (m, var)
        })
        .collect();
    scored.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (best, best_variance) = scored[0];
    let runner_up_variance = scored[1].1;
    Some(AxisCheck {
        best,
        best_variance,
        runner_up_variance,
        confident: runner_up_variance >= 4.0 * best_variance.max(1e-12),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calib::Calibration;
    use crate::synth::{SimConfig, Trajectory, earth_field, simulate};
    use crate::units::{Quat, STANDARD_MAG_UT_PER_LSB};

    fn sweep(end: End, noise: f64, seed: u64) -> (Vec<[i16; 3]>, SimConfig) {
        let mut cfg = SimConfig::realistic(60.0, seed);
        cfg.mag_noise_ut = noise;
        let out = simulate(&Trajectory::tumble(), &cfg);
        let raw = out
            .mag
            .iter()
            .filter(|r| r.end == end)
            .map(|r| r.raw)
            .collect();
        (raw, cfg)
    }

    #[test]
    fn bins_cover_the_sphere() {
        let bins = sphere_bins();
        assert_eq!(bins.len(), 26);
        assert!(bins.iter().all(|b| (b.norm() - 1.0).abs() < 1e-12));
        assert_eq!(coverage(bins.clone()), 26);
        assert_eq!(coverage([Vec3::x(), Vec3::x() * 5.0, Vec3::zeros()]), 1);
        assert_eq!(
            bin_of(&bins, &Vec3::new(1.0, 0.0, 0.0)),
            bin_of(&bins, &Vec3::new(1.0, 0.05, 0.0))
        );
    }

    #[test]
    fn recovers_hard_iron_within_one_microtesla() {
        for end in End::ALL {
            let (raw, cfg) = sweep(end, 0.15, 11);
            let fit = fit_mag_calibration(end, &raw, STANDARD_MAG_UT_PER_LSB).unwrap();
            let truth = cfg.hard_iron[end.index()];
            let found = Vec3::from(fit.calibration.hard_iron);
            let err_ut = (found - truth).norm() * STANDARD_MAG_UT_PER_LSB;
            assert!(err_ut < 1.0, "{end:?}: hard-iron error {err_ut} µT");
            assert!(fit.quality.passes, "{end:?}: {:?}", fit.quality);
            assert!(fit.quality.coverage_bins >= 20);
            assert!(fit.quality.spread_pct < 5.0);
            assert!(
                (fit.quality.field_ut - 50.0).abs() < 2.0,
                "{}",
                fit.quality.field_ut
            );
        }
    }

    #[test]
    fn calibrated_field_has_the_true_magnitude_and_direction_relation() {
        let (raw, _) = sweep(End::Red, 0.0, 5);
        let fit = fit_mag_calibration(End::Red, &raw, STANDARD_MAG_UT_PER_LSB).unwrap();
        for r in raw.iter().step_by(37) {
            let m = fit.calibration.apply(*r);
            assert!((m.norm() - 50.0).abs() < 1.5, "{}", m.norm());
        }
    }

    #[test]
    fn rejects_too_few_or_flat_samples() {
        let e = fit_mag_calibration(End::Red, &[[1, 2, 3]; 3], 0.01).unwrap_err();
        assert_eq!(
            e,
            MagFitError::NotEnoughSamples {
                provided: 3,
                required: 4
            }
        );
        assert!(e.to_string().contains("not enough"));
        let same = vec![[100i16, 200, 300]; 200];
        assert_eq!(
            fit_mag_calibration(End::Red, &same, 0.01).unwrap_err(),
            MagFitError::Degenerate
        );
        // A single ring of directions leaves the third axis unconstrained.
        let ring: Vec<[i16; 3]> = (0..200)
            .map(|i| {
                let a = i as f64 * 0.1;
                [(1000.0 * a.cos()) as i16, (1000.0 * a.sin()) as i16, 0]
            })
            .collect();
        if let Ok(fit) = fit_mag_calibration(End::Red, &ring, 0.01) {
            assert!(
                !fit.quality.passes,
                "a flat sweep must not pass: {:?}",
                fit.quality
            );
        }
    }

    #[test]
    fn poor_coverage_fails_the_quality_check() {
        let (raw, _) = sweep(End::Red, 0.15, 3);
        let few: Vec<[i16; 3]> = raw.iter().take(200).copied().collect();
        let fit = fit_mag_calibration(End::Red, &few, STANDARD_MAG_UT_PER_LSB).unwrap();
        assert!(fit.quality.coverage_bins < 26);
        let bad = MagCalibration {
            soft_iron: [[10.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            ..fit.calibration.clone()
        };
        let q = assess(&bad, &few);
        assert!(q.condition_number >= 9.9 && !q.passes);
        let singular = MagCalibration {
            soft_iron: [[0.0; 3]; 3],
            ..fit.calibration
        };
        let q = assess(&singular, &few);
        assert!(q.condition_number.is_infinite() && q.spread_pct.is_infinite() && !q.passes);
    }

    #[test]
    fn there_are_24_proper_permutations() {
        let all = proper_permutations();
        assert_eq!(all.len(), 24);
        for m in &all {
            assert!((matrix_from_i8(m).determinant() - 1.0).abs() < 1e-12);
        }
        assert!(all.contains(&shirotaru_proto::R_SB_BLUE));
        assert!(all.contains(&shirotaru_proto::R_SB_RED));
    }

    /// Builds axis samples where the sensor's axes are the body axes rotated
    /// by the inverse of `mount` (so `mount` is the true `R_sm`).
    fn axis_samples(mount: [[i8; 3]; 3], noise: f64) -> Vec<AxisSample> {
        let traj = Trajectory::tumble();
        let r = matrix_from_i8(&mount);
        let mut rng = crate::synth::Rng::new(9);
        let b = earth_field(50.0, 73.0);
        (0..400)
            .map(|i| {
                let t = i as f64 * 0.15;
                let q: Quat = traj.orientation(t);
                let body = q.inverse() * b;
                AxisSample {
                    field_sensor: r.transpose() * body + rng.gauss_vec(noise),
                    up_body: q.inverse() * Vec3::z(),
                }
            })
            .collect()
    }

    #[test]
    fn axis_check_finds_the_mirrored_and_rotated_mountings() {
        let mut rot90 = [[0i8; 3]; 3];
        rot90[0][1] = -1;
        rot90[1][0] = 1;
        rot90[2][2] = 1;
        for mount in [shirotaru_proto::R_SB_RED, shirotaru_proto::R_SB_BLUE, rot90] {
            let check = axis_check(&axis_samples(mount, 0.2)).unwrap();
            assert_eq!(check.best, mount);
            assert!(check.confident, "{check:?}");
            assert!(check.runner_up_variance > check.best_variance);
        }
    }

    #[test]
    fn axis_check_needs_samples_and_flags_ambiguity() {
        assert!(axis_check(&[]).is_none());
        // A field exactly along gravity looks the same for many mappings.
        let samples: Vec<AxisSample> = (0..20)
            .map(|_| AxisSample {
                field_sensor: Vec3::z(),
                up_body: Vec3::z(),
            })
            .collect();
        let check = axis_check(&samples).unwrap();
        assert!(!check.confident);
    }

    #[test]
    fn fit_then_calibration_round_trips_through_the_stored_form() {
        let (raw, _) = sweep(End::Blue, 0.1, 21);
        let fit = fit_mag_calibration(End::Blue, &raw, STANDARD_MAG_UT_PER_LSB).unwrap();
        let mut cal = Calibration::standard();
        cal.mag[1] = Some(fit.calibration.clone());
        let json = serde_json::to_string(&cal).unwrap();
        let back: Calibration = serde_json::from_str(&json).unwrap();
        assert_eq!(
            back.mag_to_body(End::Blue, raw[10]),
            cal.mag_to_body(End::Blue, raw[10])
        );
    }
}
