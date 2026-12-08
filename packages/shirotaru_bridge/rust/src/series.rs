//! Series keys and their values (plan.md §15.3 and §15.7.5).
//!
//! A key is `<end>.<quantity>.<axis>`, for example `red.accel_si.x` or
//! `stick.plane_err.xz`. Keys that have no axis are `<end>.<quantity>`
//! (`stick.yaw_sigma`). Keys are part of URLs and presets, so a spelling
//! here is never changed without an alias.

use shirotaru_fusion::downsample::lttb;
use shirotaru_fusion::fuse::{FusedSample, FusedSession};
use shirotaru_fusion::plane::{REFERENCE_DEG, Target, plane_errors, target_quaternion};
use shirotaru_fusion::session::{ImuRow, MagRow};
use shirotaru_fusion::units::{Vec3, angle_between};
use shirotaru_proto::STICK_LENGTH_MM;

use crate::api::types::{ChartSeriesData, FrameDto};
use crate::convert::{euler_deg, flatten_pairs};
use crate::error::BridgeError;

/// Which source a series comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEnd {
    /// The red end's sensors.
    Red,
    /// The blue end's sensors.
    Blue,
    /// The combined stick.
    Stick,
}

/// What is measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantity {
    /// Accelerometer counts.
    AccelRaw,
    /// Gyroscope counts.
    GyroRaw,
    /// Magnetometer counts.
    MagRaw,
    /// Specific force, m/s².
    AccelSi,
    /// Angular rate, rad/s.
    GyroSi,
    /// Magnetic field, µT.
    MagSi,
    /// Linear acceleration without gravity (stick).
    LinAccel,
    /// Angular acceleration (stick).
    AngAccel,
    /// Tip speed (stick).
    TipSpeed,
    /// Gyro disagreement between the tips (stick).
    TipDisagreement,
    /// Magnetometer disagreement `d` (stick).
    MagDisagreement,
    /// Angle between the field and gravity (stick).
    MagDip,
    /// Magnetic trust (stick).
    MagTrust,
    /// Heading uncertainty (stick).
    YawSigma,
    /// Roll, pitch, yaw (stick).
    Orientation,
    /// Per-plane error against the target (stick).
    PlaneErr,
    /// Accuracy against the target (stick).
    Accuracy,
}

/// Which component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    /// X.
    X,
    /// Y.
    Y,
    /// Z.
    Z,
    /// Magnitude.
    Mag,
    /// Roll.
    Roll,
    /// Pitch (elevation of the stick axis).
    Pitch,
    /// Yaw (azimuth of the stick axis).
    Yaw,
    /// Left/right plane.
    Xy,
    /// Up/down plane.
    Xz,
    /// Twist plane.
    Yz,
    /// The quantity has no axis.
    None,
}

/// A parsed key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeriesKey {
    /// Source.
    pub end: KeyEnd,
    /// Quantity.
    pub quantity: Quantity,
    /// Component.
    pub axis: Axis,
}

fn unknown(key: &str) -> BridgeError {
    BridgeError::UnknownSeries(key.to_string())
}

/// Parses and validates a key.
pub fn parse_key(key: &str) -> Result<SeriesKey, BridgeError> {
    let parts: Vec<&str> = key.split('.').collect();
    let (end, quantity, axis) = match parts.as_slice() {
        [e, q] => (*e, *q, None),
        [e, q, a] => (*e, *q, Some(*a)),
        _ => return Err(unknown(key)),
    };
    let end = match end {
        "red" => KeyEnd::Red,
        "blue" => KeyEnd::Blue,
        "stick" => KeyEnd::Stick,
        _ => return Err(unknown(key)),
    };
    let quantity = match quantity {
        "accel_raw" => Quantity::AccelRaw,
        "gyro_raw" => Quantity::GyroRaw,
        "mag_raw" => Quantity::MagRaw,
        "accel_si" => Quantity::AccelSi,
        "gyro_si" => Quantity::GyroSi,
        "mag_si" => Quantity::MagSi,
        "lin_accel" => Quantity::LinAccel,
        "ang_accel" => Quantity::AngAccel,
        "tip_speed" => Quantity::TipSpeed,
        "tip_disagreement" => Quantity::TipDisagreement,
        "mag_disagreement" => Quantity::MagDisagreement,
        "mag_dip" => Quantity::MagDip,
        "mag_trust" => Quantity::MagTrust,
        "yaw_sigma" => Quantity::YawSigma,
        "orientation" => Quantity::Orientation,
        "plane_err" => Quantity::PlaneErr,
        "accuracy" => Quantity::Accuracy,
        _ => return Err(unknown(key)),
    };
    let axis = match axis {
        None => Axis::None,
        Some("x") => Axis::X,
        Some("y") => Axis::Y,
        Some("z") => Axis::Z,
        Some("mag") => Axis::Mag,
        Some("roll") => Axis::Roll,
        Some("pitch") => Axis::Pitch,
        Some("yaw") => Axis::Yaw,
        Some("xy") => Axis::Xy,
        Some("xz") => Axis::Xz,
        Some("yz") => Axis::Yz,
        Some(_) => return Err(unknown(key)),
    };
    let vector = matches!(axis, Axis::X | Axis::Y | Axis::Z | Axis::Mag);
    let valid = match (end, quantity) {
        (
            KeyEnd::Red | KeyEnd::Blue,
            Quantity::AccelRaw
            | Quantity::GyroRaw
            | Quantity::MagRaw
            | Quantity::AccelSi
            | Quantity::GyroSi
            | Quantity::MagSi,
        ) => vector,
        (
            KeyEnd::Stick,
            Quantity::AccelSi
            | Quantity::GyroSi
            | Quantity::MagSi
            | Quantity::LinAccel
            | Quantity::AngAccel,
        ) => vector,
        (
            KeyEnd::Stick,
            Quantity::TipSpeed | Quantity::TipDisagreement | Quantity::MagDisagreement,
        ) => axis == Axis::Mag,
        (KeyEnd::Stick, Quantity::MagDip | Quantity::MagTrust | Quantity::YawSigma)
        | (KeyEnd::Stick, Quantity::Accuracy) => axis == Axis::None,
        (KeyEnd::Stick, Quantity::Orientation) => {
            matches!(axis, Axis::Roll | Axis::Pitch | Axis::Yaw)
        }
        (KeyEnd::Stick, Quantity::PlaneErr) => matches!(axis, Axis::Xy | Axis::Xz | Axis::Yz),
        _ => false,
    };
    if valid {
        Ok(SeriesKey {
            end,
            quantity,
            axis,
        })
    } else {
        Err(unknown(key))
    }
}

/// The unit string of a quantity.
pub fn unit_of(q: Quantity) -> &'static str {
    match q {
        Quantity::AccelRaw | Quantity::GyroRaw | Quantity::MagRaw => "counts",
        Quantity::AccelSi | Quantity::LinAccel => "m/s2",
        Quantity::GyroSi | Quantity::TipDisagreement => "rad/s",
        Quantity::MagSi | Quantity::MagDisagreement => "uT",
        Quantity::AngAccel => "rad/s2",
        Quantity::TipSpeed => "m/s",
        Quantity::MagDip | Quantity::YawSigma | Quantity::Orientation | Quantity::PlaneErr => "deg",
        Quantity::MagTrust => "1",
        Quantity::Accuracy => "%",
    }
}

/// Everything a series can be read from.
pub struct Source<'a> {
    /// IMU rows per end (red, blue), sorted by time.
    pub imu: &'a [Vec<ImuRow>; 2],
    /// Magnetometer rows per end, sorted by time.
    pub mag: &'a [Vec<MagRow>; 2],
    /// The fused session.
    pub fused: &'a FusedSession,
    /// Target of `plane_err` and `accuracy`.
    pub target: &'a Target,
}

/// Samples in `[from, to]` plus one neighbour on each side, so a line leaves
/// the viewport instead of stopping at its edge.
fn window<T>(items: &[T], time: impl Fn(&T) -> f64, from: f64, to: f64) -> &[T] {
    let lo = items.partition_point(|i| time(i) < from).saturating_sub(1);
    let hi = (items.partition_point(|i| time(i) <= to) + 1).min(items.len());
    &items[lo.min(hi)..hi]
}

fn component(v: &Vec3, axis: Axis) -> f64 {
    match axis {
        Axis::X => v.x,
        Axis::Y => v.y,
        Axis::Z => v.z,
        _ => v.norm(),
    }
}

fn counts(raw: &[i16], offset: usize, axis: Axis) -> f64 {
    let v = [
        f64::from(raw[offset]),
        f64::from(raw[offset + 1]),
        f64::from(raw[offset + 2]),
    ];
    match axis {
        Axis::X => v[0],
        Axis::Y => v[1],
        Axis::Z => v[2],
        _ => (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(),
    }
}

/// `(t, value, clipped)` triples of a stick-level series.
fn stick_value(s: &FusedSample, key: &SeriesKey, frame: FrameDto, target: &Target) -> Option<f64> {
    let inv = s.q.inverse();
    match key.quantity {
        Quantity::AccelSi => s.f_centre.map(|f| component(&f, key.axis)),
        Quantity::GyroSi => Some(component(
            &match frame {
                FrameDto::Body => s.omega,
                FrameDto::Room => s.q * s.omega,
            },
            key.axis,
        )),
        Quantity::MagSi => s.mag.map(|m| component(&m.m_c, key.axis)),
        Quantity::LinAccel => s.movement.map(|m| {
            component(
                &match frame {
                    FrameDto::Room => m,
                    FrameDto::Body => inv * m,
                },
                key.axis,
            )
        }),
        Quantity::AngAccel => Some(component(
            &match frame {
                FrameDto::Body => s.ang_accel,
                FrameDto::Room => s.q * s.ang_accel,
            },
            key.axis,
        )),
        Quantity::TipSpeed => {
            let r = f64::from(STICK_LENGTH_MM) / 2000.0;
            Some(r * (s.omega.y * s.omega.y + s.omega.z * s.omega.z).sqrt())
        }
        Quantity::TipDisagreement => Some(s.disagreement),
        Quantity::MagDisagreement => s.mag.map(|m| m.d),
        Quantity::MagDip => s
            .mag
            .map(|m| angle_between(&m.m_c, &(inv * Vec3::z())).to_degrees()),
        Quantity::MagTrust => s.mag.map(|m| m.trust),
        Quantity::YawSigma => Some(s.sigma_yaw.to_degrees()),
        Quantity::Orientation => {
            let (elevation, azimuth, roll) = euler_deg(&s.q);
            Some(match key.axis {
                Axis::Roll => roll,
                Axis::Pitch => elevation,
                _ => azimuth,
            })
        }
        Quantity::PlaneErr => {
            let e = plane_errors(&target_quaternion(target), &s.q);
            Some(match key.axis {
                Axis::Xy => e.xy_deg,
                Axis::Xz => e.xz_deg,
                _ => e.yz_deg,
            })
        }
        Quantity::Accuracy => {
            let e = plane_errors(&target_quaternion(target), &s.q);
            let mask = shirotaru_fusion::plane::PlaneMask::for_target(target);
            Some((100.0 - e.worst_used(mask) / REFERENCE_DEG * 100.0).clamp(0.0, 100.0))
        }
        _ => None,
    }
}

struct Raw {
    t: Vec<f64>,
    v: Vec<f64>,
    clipped: Vec<(f64, f64)>,
}

fn push_clip(runs: &mut Vec<(f64, f64)>, open: &mut Option<f64>, t: f64, clipped: bool) {
    match (clipped, *open) {
        (true, None) => *open = Some(t),
        (false, Some(start)) => {
            runs.push((start, t));
            *open = None;
        }
        _ => {}
    }
}

fn collect<T>(
    items: &[T],
    time: impl Fn(&T) -> f64,
    value: impl Fn(&T) -> Option<f64>,
    clipped: impl Fn(&T) -> bool,
) -> Raw {
    let mut raw = Raw {
        t: Vec::with_capacity(items.len()),
        v: Vec::with_capacity(items.len()),
        clipped: Vec::new(),
    };
    let mut open = None;
    for item in items {
        let t = time(item);
        let Some(v) = value(item) else { continue };
        raw.t.push(t);
        raw.v.push(v);
        push_clip(&mut raw.clipped, &mut open, t, clipped(item));
    }
    if let (Some(start), Some(last)) = (open, raw.t.last()) {
        raw.clipped.push((start, *last));
    }
    raw
}

fn us(t: i64) -> f64 {
    t as f64 * 1e-6
}

/// Reads one series and downsamples it to `max_points` for `[from_s, to_s]`.
pub fn query(
    src: &Source<'_>,
    key_text: &str,
    frame: FrameDto,
    from_s: f64,
    to_s: f64,
    max_points: u32,
) -> Result<ChartSeriesData, BridgeError> {
    let key = parse_key(key_text)?;
    let raw = match key.end {
        KeyEnd::Red | KeyEnd::Blue => {
            let i = usize::from(key.end == KeyEnd::Blue);
            match key.quantity {
                Quantity::AccelRaw | Quantity::GyroRaw | Quantity::AccelSi | Quantity::GyroSi => {
                    let rows = window(&src.imu[i], |r| us(r.t_us), from_s, to_s);
                    collect(
                        rows,
                        |r| us(r.t_us),
                        |r| match key.quantity {
                            Quantity::AccelRaw => r.raw.map(|x| counts(&x, 3, key.axis)),
                            Quantity::GyroRaw => r.raw.map(|x| counts(&x, 0, key.axis)),
                            Quantity::AccelSi => Some(component(&Vec3::from(r.accel), key.axis)),
                            _ => Some(component(&Vec3::from(r.gyro), key.axis)),
                        },
                        |r| r.clipped,
                    )
                }
                _ => {
                    let rows = window(&src.mag[i], |r| us(r.t_us), from_s, to_s);
                    collect(
                        rows,
                        |r| us(r.t_us),
                        |r| match key.quantity {
                            Quantity::MagRaw => r.raw.map(|x| counts(&x, 0, key.axis)),
                            _ => Some(component(&Vec3::from(r.field_ut), key.axis)),
                        },
                        |r| r.overflow,
                    )
                }
            }
        }
        KeyEnd::Stick => {
            let rows = window(&src.fused.samples, |s| s.t_s, from_s, to_s);
            collect(
                rows,
                |s| s.t_s,
                |s| stick_value(s, &key, frame, src.target),
                |s| s.clipped,
            )
        }
    };

    let keep: Vec<usize> = if max_points >= 3 && raw.t.len() > max_points as usize {
        let points: Vec<(f64, f64)> = raw.t.iter().copied().zip(raw.v.iter().copied()).collect();
        lttb(&points, max_points as usize)
    } else {
        (0..raw.t.len()).collect()
    };
    let in_window = |(a, b): &(f64, f64)| *b >= from_s && *a <= to_s;
    let cut = |(a, b): (f64, f64)| (a.max(from_s), b.min(to_s));
    let gaps: Vec<(f64, f64)> = src
        .fused
        .gaps
        .iter()
        .filter(|g| in_window(g))
        .map(|g| cut(*g))
        .collect();
    let clipped: Vec<(f64, f64)> = raw
        .clipped
        .iter()
        .filter(|g| in_window(g))
        .map(|g| cut(*g))
        .collect();
    Ok(ChartSeriesData {
        key: key_text.to_string(),
        unit: unit_of(key.quantity).to_string(),
        t: keep.iter().map(|&i| raw.t[i]).collect(),
        v: keep.iter().map(|&i| raw.v[i]).collect(),
        gaps: flatten_pairs(&gaps),
        clipped: flatten_pairs(&clipped),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_parse_and_validate() {
        let k = parse_key("red.accel_si.x").unwrap();
        assert_eq!(
            (k.end, k.quantity, k.axis),
            (KeyEnd::Red, Quantity::AccelSi, Axis::X)
        );
        assert!(parse_key("stick.plane_err.xz").is_ok());
        assert!(parse_key("stick.yaw_sigma").is_ok());
        assert!(parse_key("stick.orientation.pitch").is_ok());
        assert!(parse_key("stick.mag_disagreement.mag").is_ok());
        assert!(parse_key("blue.gyro_raw.mag").is_ok());
        for bad in [
            "",
            "red",
            "red.accel_si",
            "red.lin_accel.x",
            "stick.accuracy.x",
            "stick.plane_err.x",
            "stick.orientation.x",
            "stick.accel_si.roll",
            "green.accel_si.x",
            "red.nothing.x",
            "red.accel_si.w",
            "a.b.c.d",
            "stick.tip_speed.x",
        ] {
            assert!(
                matches!(parse_key(bad), Err(BridgeError::UnknownSeries(_))),
                "{bad}"
            );
        }
    }

    #[test]
    fn every_quantity_has_a_unit() {
        let all = [
            Quantity::AccelRaw,
            Quantity::GyroRaw,
            Quantity::MagRaw,
            Quantity::AccelSi,
            Quantity::GyroSi,
            Quantity::MagSi,
            Quantity::LinAccel,
            Quantity::AngAccel,
            Quantity::TipSpeed,
            Quantity::TipDisagreement,
            Quantity::MagDisagreement,
            Quantity::MagDip,
            Quantity::MagTrust,
            Quantity::YawSigma,
            Quantity::Orientation,
            Quantity::PlaneErr,
            Quantity::Accuracy,
        ];
        for q in all {
            assert!(!unit_of(q).is_empty());
        }
    }

    #[test]
    fn windows_keep_one_neighbour_on_each_side() {
        let t: Vec<f64> = (0..10).map(f64::from).collect();
        let w = window(&t, |x| *x, 3.5, 6.5);
        assert_eq!(w, &[3.0, 4.0, 5.0, 6.0, 7.0]);
        assert_eq!(window(&t, |x| *x, -5.0, -1.0), &[0.0]);
        assert!(window(&t, |x| *x, 20.0, 30.0).len() <= 1);
        assert!(window::<f64>(&[], |x| *x, 0.0, 1.0).is_empty());
    }

    #[test]
    fn clipped_runs_are_closed_at_the_end() {
        let items = [
            (0.0, false),
            (1.0, true),
            (2.0, true),
            (3.0, false),
            (4.0, true),
        ];
        let raw = collect(&items, |i| i.0, |i| Some(i.0), |i| i.1);
        assert_eq!(raw.clipped, vec![(1.0, 3.0), (4.0, 4.0)]);
    }
}
