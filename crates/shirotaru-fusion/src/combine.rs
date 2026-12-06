//! The two tips as one reading (plan.md Phase 2 "Combined tips", §2.5).
//!
//! The IMUs sit at ±88 cm on the body X axis. For a rigid body the specific
//! force at `r` is `f_centre + α × r + ω × (ω × r)`, so the tangential and
//! centripetal terms cancel in the mean of the two ends, and the angular rate
//! is the same at both ends.

use shirotaru_proto::End;

use crate::resample::{ImuReading, MagReading};
use crate::units::{Quat, Vec3, angle_between, smoothstep};

/// Which ends contributed to a combined reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndsUsed {
    /// Red and blue.
    Both,
    /// Only the red end.
    Red,
    /// Only the blue end.
    Blue,
}

impl EndsUsed {
    fn from_presence(red: bool, blue: bool) -> Option<EndsUsed> {
        match (red, blue) {
            (true, true) => Some(EndsUsed::Both),
            (true, false) => Some(EndsUsed::Red),
            (false, true) => Some(EndsUsed::Blue),
            (false, false) => None,
        }
    }

    /// The single end, when only one was used.
    pub fn single(self) -> Option<End> {
        match self {
            EndsUsed::Both => None,
            EndsUsed::Red => Some(End::Red),
            EndsUsed::Blue => Some(End::Blue),
        }
    }
}

/// Centre quantities of the stick at one grid instant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Centre {
    /// Mean angular rate with the per-end gyro biases removed, rad/s.
    pub omega: Vec3,
    /// `|ω_red − ω_blue|`, rad/s; zero with one end.
    pub disagreement: f64,
    /// Centre specific force, m/s²; only with both ends, because a single
    /// end carries lever-arm terms.
    pub f_centre: Option<Vec3>,
    /// Some input channel was at full scale.
    pub clipped: bool,
    /// Which ends contributed.
    pub ends: EndsUsed,
}

/// Combines the two IMU readings after removing the per-end gyro biases.
pub fn combine_imu(
    red: Option<&ImuReading>,
    blue: Option<&ImuReading>,
    bias: &[Vec3; 2],
) -> Option<Centre> {
    let ends = EndsUsed::from_presence(red.is_some(), blue.is_some())?;
    let r = red.map(|s| s.gyro - bias[End::Red.index()]);
    let b = blue.map(|s| s.gyro - bias[End::Blue.index()]);
    let clipped = red.is_some_and(|s| s.clipped) || blue.is_some_and(|s| s.clipped);
    Some(match (red, blue, r, b) {
        (Some(rs), Some(bs), Some(rw), Some(bw)) => Centre {
            omega: (rw + bw) / 2.0,
            disagreement: (rw - bw).norm(),
            f_centre: Some((rs.accel + bs.accel) / 2.0),
            clipped,
            ends,
        },
        (_, _, Some(w), None) | (_, _, None, Some(w)) => Centre {
            omega: w,
            disagreement: 0.0,
            f_centre: None,
            clipped,
            ends,
        },
        _ => return None,
    })
}

/// Combined magnetic field of the two tips (plan.md §2.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagCombined {
    /// Grid time in seconds.
    pub t: f64,
    /// Combined field, body frame, µT.
    pub m_c: Vec3,
    /// Disturbance meter `|m_red − m_blue| / 2`, µT; zero with one end.
    pub d: f64,
    /// Which ends contributed.
    pub mode: EndsUsed,
    /// An end reported overflow and was left out (or, with none left, the
    /// output has no field).
    pub clipped: bool,
}

/// Combines the calibrated, time-aligned field readings of both ends.
///
/// An end that reports overflow is left out and marks the result clipped; the
/// other end is then used alone. With no usable end the result is `None`.
pub fn combine_mag(
    t: f64,
    red: Option<&MagReading>,
    blue: Option<&MagReading>,
) -> Option<MagCombined> {
    let clipped = red.is_some_and(|m| m.overflow) || blue.is_some_and(|m| m.overflow);
    let red = red.filter(|m| !m.overflow);
    let blue = blue.filter(|m| !m.overflow);
    let mode = EndsUsed::from_presence(red.is_some(), blue.is_some())?;
    let (m_c, d) = match (red, blue) {
        (Some(r), Some(b)) => ((r.field + b.field) / 2.0, (r.field - b.field).norm() / 2.0),
        (Some(m), None) | (None, Some(m)) => (m.field, 0.0),
        (None, None) => return None,
    };
    Some(MagCombined {
        t,
        m_c,
        d,
        mode,
        clipped,
    })
}

/// Thresholds of the trust score. The values are starting points to be tuned
/// on real data (plan.md H7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrustConfig {
    /// Full trust inside this relative magnitude deviation.
    pub magnitude_full: f64,
    /// Zero trust beyond this relative magnitude deviation (±15 %).
    pub magnitude_zero: f64,
    /// Full trust inside this dip-angle deviation, radians.
    pub dip_full_rad: f64,
    /// Zero trust beyond this dip-angle deviation (±8°), radians.
    pub dip_zero_rad: f64,
    /// Floor of the disturbance threshold, µT.
    pub d_floor_ut: f64,
    /// Disturbance threshold as a fraction of `|B|`.
    pub d_fraction: f64,
    /// Full trust below this angular rate, rad/s.
    pub omega_full: f64,
    /// Zero trust above this angular rate, rad/s.
    pub omega_zero: f64,
    /// Factor applied when only one end contributes.
    pub single_end_factor: f64,
}

impl Default for TrustConfig {
    fn default() -> Self {
        TrustConfig {
            magnitude_full: 0.075,
            magnitude_zero: 0.15,
            dip_full_rad: 4f64.to_radians(),
            dip_zero_rad: 8f64.to_radians(),
            d_floor_ut: 2.0,
            d_fraction: 0.05,
            omega_full: 120f64.to_radians(),
            omega_zero: 360f64.to_radians(),
            single_end_factor: 0.5,
        }
    }
}

/// The field learned at session-zero, in terms the trust score can compare.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagReference {
    /// Field magnitude, µT.
    pub magnitude_ut: f64,
    /// Angle between the field and the up direction, radians.
    pub inclination_rad: f64,
    /// Field vector in the room frame, µT.
    pub field_room: Vec3,
}

impl MagReference {
    /// Captures the reference from a combined field and the attitude
    /// (body to room) at the same instant.
    pub fn capture(m_c_body: &Vec3, q_body_to_room: &Quat) -> MagReference {
        let up_body = q_body_to_room.inverse() * Vec3::z();
        MagReference {
            magnitude_ut: m_c_body.norm(),
            inclination_rad: angle_between(m_c_body, &up_body),
            field_room: q_body_to_room * m_c_body,
        }
    }

    /// Dip angle below the horizon, radians.
    pub fn dip_rad(&self) -> f64 {
        self.inclination_rad - std::f64::consts::FRAC_PI_2
    }
}

/// Trust score in `[0, 1]` for a combined field reading.
///
/// Factors: magnitude against the learned field, dip against the learned dip
/// (using the filter's own gravity), the two-end disagreement, the overflow
/// flag and the angular rate. A single end is scaled down. Without a
/// reference the magnitude and dip factors are skipped.
pub fn trust(
    cfg: &TrustConfig,
    mag: &MagCombined,
    reference: Option<&MagReference>,
    up_body: &Vec3,
    omega: f64,
) -> f64 {
    if mag.clipped && mag.mode == EndsUsed::Both {
        return 0.0;
    }
    let b = mag.m_c.norm();
    let mut score = 1.0;
    if let Some(r) = reference {
        if r.magnitude_ut > 0.0 {
            let rel = (b - r.magnitude_ut).abs() / r.magnitude_ut;
            score *= 1.0 - smoothstep(cfg.magnitude_full, cfg.magnitude_zero, rel);
        }
        let dev = (angle_between(&mag.m_c, up_body) - r.inclination_rad).abs();
        score *= 1.0 - smoothstep(cfg.dip_full_rad, cfg.dip_zero_rad, dev);
    }
    let threshold = cfg.d_floor_ut.max(cfg.d_fraction * b);
    score *= 1.0 - smoothstep(0.5 * threshold, threshold, mag.d);
    score *= 1.0 - smoothstep(cfg.omega_full, cfg.omega_zero, omega);
    if mag.mode != EndsUsed::Both {
        score *= cfg.single_end_factor;
    }
    score.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::GRAVITY;

    fn imu(accel: Vec3, gyro: Vec3, clipped: bool) -> ImuReading {
        ImuReading {
            accel,
            gyro,
            clipped,
        }
    }

    #[test]
    fn centre_averages_rates_and_forces() {
        let r = imu(
            Vec3::new(1.0, 0.0, GRAVITY),
            Vec3::new(0.0, 0.0, 1.0),
            false,
        );
        let b = imu(
            Vec3::new(-1.0, 0.0, GRAVITY),
            Vec3::new(0.0, 0.0, 1.2),
            false,
        );
        let bias = [Vec3::new(0.0, 0.0, 0.1), Vec3::new(0.0, 0.0, 0.3)];
        let c = combine_imu(Some(&r), Some(&b), &bias).unwrap();
        assert_eq!(c.ends, EndsUsed::Both);
        assert!((c.omega.z - 0.9).abs() < 1e-12);
        assert!((c.disagreement - 0.0).abs() < 1e-12, "{}", c.disagreement);
        let f = c.f_centre.unwrap();
        assert!(f.x.abs() < 1e-12 && (f.z - GRAVITY).abs() < 1e-12);
        assert!(!c.clipped);
        let skew = combine_imu(Some(&r), Some(&b), &[Vec3::zeros(); 2]).unwrap();
        assert!((skew.disagreement - 0.2).abs() < 1e-12);
    }

    #[test]
    fn one_end_gives_the_rate_but_no_centre_force() {
        let r = imu(Vec3::z() * GRAVITY, Vec3::new(0.5, 0.0, 0.0), true);
        let zero = [Vec3::zeros(); 2];
        let c = combine_imu(Some(&r), None, &zero).unwrap();
        assert_eq!(c.ends, EndsUsed::Red);
        assert_eq!(c.ends.single(), Some(End::Red));
        assert!(c.f_centre.is_none() && c.clipped);
        assert_eq!(c.omega.x, 0.5);
        let c = combine_imu(None, Some(&r), &zero).unwrap();
        assert_eq!(c.ends.single(), Some(End::Blue));
        assert!(combine_imu(None, None, &zero).is_none());
        assert_eq!(EndsUsed::Both.single(), None);
    }

    #[test]
    fn mag_combination_averages_and_measures_disagreement() {
        let a = MagReading {
            field: Vec3::new(10.0, 0.0, -40.0),
            overflow: false,
        };
        let b = MagReading {
            field: Vec3::new(14.0, 0.0, -40.0),
            overflow: false,
        };
        let m = combine_mag(1.0, Some(&a), Some(&b)).unwrap();
        assert_eq!(m.mode, EndsUsed::Both);
        assert!((m.m_c.x - 12.0).abs() < 1e-12);
        assert!((m.d - 2.0).abs() < 1e-12);
        assert!(!m.clipped);
        let single = combine_mag(1.0, Some(&a), None).unwrap();
        assert_eq!((single.mode, single.d), (EndsUsed::Red, 0.0));
        assert!(combine_mag(1.0, None, None).is_none());
    }

    #[test]
    fn an_overflowing_end_is_dropped_and_flagged() {
        let ok = MagReading {
            field: Vec3::new(10.0, 0.0, -40.0),
            overflow: false,
        };
        let bad = MagReading {
            field: Vec3::new(500.0, 0.0, 0.0),
            overflow: true,
        };
        let m = combine_mag(0.0, Some(&bad), Some(&ok)).unwrap();
        assert_eq!(m.mode, EndsUsed::Blue);
        assert!(m.clipped);
        assert_eq!(m.m_c, ok.field);
        assert!(combine_mag(0.0, Some(&bad), Some(&bad)).is_none());
    }

    #[test]
    fn a_linear_gradient_cancels_in_the_mean() {
        let base = Vec3::new(12.0, -3.0, -45.0);
        let grad = Vec3::new(0.7, 0.2, -0.4);
        let r = MagReading {
            field: base + grad,
            overflow: false,
        };
        let b = MagReading {
            field: base - grad,
            overflow: false,
        };
        let m = combine_mag(0.0, Some(&r), Some(&b)).unwrap();
        assert!((m.m_c - base).norm() < 1e-12);
        assert!((m.d - grad.norm()).abs() < 1e-12);
    }

    fn clean_mag() -> (MagCombined, MagReference, Vec3) {
        let q = Quat::identity();
        let field = Vec3::new(14.6, 0.0, -47.8);
        let up = Vec3::z();
        let mag = MagCombined {
            t: 0.0,
            m_c: field,
            d: 0.0,
            mode: EndsUsed::Both,
            clipped: false,
        };
        (mag, MagReference::capture(&field, &q), up)
    }

    #[test]
    fn reference_capture_records_magnitude_dip_and_room_field() {
        let (_, r, _) = clean_mag();
        assert!((r.magnitude_ut - 50.0).abs() < 0.05);
        assert!((r.dip_rad().to_degrees() - 73.0).abs() < 0.1);
        assert!((r.field_room - Vec3::new(14.6, 0.0, -47.8)).norm() < 1e-12);
        let tilted = Quat::from_euler_angles(0.0, -0.4, 0.0);
        let rt = MagReference::capture(&(tilted.inverse() * r.field_room), &tilted);
        assert!((rt.inclination_rad - r.inclination_rad).abs() < 1e-9);
        assert!((rt.field_room - r.field_room).norm() < 1e-9);
    }

    #[test]
    fn a_clean_field_is_fully_trusted() {
        let (mag, reference, up) = clean_mag();
        let t = trust(&TrustConfig::default(), &mag, Some(&reference), &up, 0.0);
        assert!((t - 1.0).abs() < 1e-9);
        let t = trust(&TrustConfig::default(), &mag, None, &up, 0.0);
        assert!((t - 1.0).abs() < 1e-9);
    }

    #[test]
    fn each_gate_lowers_the_trust() {
        let cfg = TrustConfig::default();
        let (mag, reference, up) = clean_mag();
        let strong = MagCombined {
            m_c: mag.m_c * 1.2,
            ..mag
        };
        assert_eq!(trust(&cfg, &strong, Some(&reference), &up, 0.0), 0.0);
        let dipped = MagCombined {
            m_c: crate::units::Quat::from_euler_angles(0.0, 0.2, 0.0) * mag.m_c,
            ..mag
        };
        assert_eq!(trust(&cfg, &dipped, Some(&reference), &up, 0.0), 0.0);
        let disturbed = MagCombined { d: 5.0, ..mag };
        assert_eq!(trust(&cfg, &disturbed, Some(&reference), &up, 0.0), 0.0);
        let half = MagCombined {
            d: 0.75 * 2.5,
            ..mag
        };
        let t = trust(&cfg, &half, Some(&reference), &up, 0.0);
        assert!(t > 0.0 && t < 1.0);
        assert_eq!(trust(&cfg, &mag, Some(&reference), &up, 10.0), 0.0);
        let single = MagCombined {
            mode: EndsUsed::Red,
            ..mag
        };
        assert!((trust(&cfg, &single, Some(&reference), &up, 0.0) - 0.5).abs() < 1e-9);
        let clipped = MagCombined {
            clipped: true,
            ..mag
        };
        assert_eq!(trust(&cfg, &clipped, Some(&reference), &up, 0.0), 0.0);
        let clipped_single = MagCombined {
            clipped: true,
            mode: EndsUsed::Blue,
            ..mag
        };
        assert!(trust(&cfg, &clipped_single, Some(&reference), &up, 0.0) > 0.0);
        let degenerate = MagReference {
            magnitude_ut: 0.0,
            ..reference
        };
        assert!(trust(&cfg, &mag, Some(&degenerate), &up, 0.0) > 0.9);
    }
}
