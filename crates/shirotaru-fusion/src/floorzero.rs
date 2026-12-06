//! Floor-zero acceptance checks (plan.md §2.2).
//!
//! The stick lies button-up on the floor with the red tip towards shomen. The
//! body frame equals the room frame in that pose, so the checks verify that
//! both IMUs read gravity on body +Z, that nothing moves, and that the
//! magnetometers (when calibrated) see a sane and consistent field.

use crate::session::{ImuRow, MagRow};
use crate::units::{GRAVITY, Quat, Vec3, angle_between};

/// Largest allowed tilt of either IMU, degrees.
pub const LEVEL_MAX_DEG: f64 = 2.0;
/// Largest allowed disagreement of the two gravity directions, degrees.
pub const CONSISTENT_MAX_DEG: f64 = 2.0;
/// Largest gyro deviation from the window mean, °/s.
pub const STILL_GYRO_DPS: f64 = 1.5;
/// Largest `| |f| − g |` as a fraction of g.
pub const STILL_ACCEL_FRACTION: f64 = 0.05;
/// How long the stick must stay still, seconds.
pub const STILL_SECONDS: f64 = 0.5;
/// Plausible field magnitude range after calibration, µT.
pub const FIELD_RANGE_UT: (f64, f64) = (20.0, 70.0);
/// Largest magnitude disagreement between ends or against the previous run.
pub const FIELD_MAGNITUDE_TOLERANCE: f64 = 0.10;
/// Largest direction disagreement between ends, degrees.
pub const FIELD_ENDS_DIRECTION_DEG: f64 = 15.0;
/// Largest direction change against the previous floor-zero, degrees.
pub const FIELD_PREVIOUS_DIRECTION_DEG: f64 = 15.0;

/// The five checks of plan.md §2.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    /// Gravity within 2° of body +Z for both IMUs.
    Level,
    /// No motion for 500 ms.
    Still,
    /// Both IMUs agree on the gravity direction.
    Consistent,
    /// The user confirmed that red points at shomen.
    Pointing,
    /// The magnetic field is sane and consistent.
    MagneticField,
}

/// Outcome of one check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Met.
    Pass,
    /// Not met: the user must reposition the stick.
    Fail,
    /// Not met, but only worth a warning.
    Warning,
    /// Could not be evaluated, for example without calibrated magnetometers.
    Skipped,
}

/// One check with the exact reason and, where numeric, the measured value.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckOutcome {
    /// Which check.
    pub check: Check,
    /// Result.
    pub status: Status,
    /// Text for the setup view.
    pub message: String,
    /// Measured value (degrees, or µT for the field magnitude), when numeric.
    pub value: Option<f64>,
}

/// The field recorded at floor-zero, a plausibility reference for later runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldReference {
    /// Mean combined field in the body frame, µT.
    pub field_body: Vec3,
    /// Its magnitude, µT.
    pub magnitude_ut: f64,
    /// Dip below the horizontal, degrees.
    pub dip_deg: f64,
}

/// Samples of the still window and what the user confirmed.
#[derive(Debug, Clone, Copy)]
pub struct FloorZeroInput<'a> {
    /// Calibrated body-frame IMU rows per end (red, blue).
    pub imu: [&'a [ImuRow]; 2],
    /// Calibrated magnetometer rows per end.
    pub mag: [&'a [MagRow]; 2],
    /// Whether each end has a magnetic calibration.
    pub mag_calibrated: [bool; 2],
    /// The user confirmed that the red tip points at shomen.
    pub pointing_confirmed: bool,
    /// The field of the previous floor-zero, if any.
    pub previous: Option<FieldReference>,
}

/// Result of all checks.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorZeroResult {
    /// One outcome per check, in [`Check`] order.
    pub outcomes: Vec<CheckOutcome>,
    /// No check failed (warnings and skipped checks do not block).
    pub passed: bool,
    /// Body-to-room rotation: removes the small tilt of the mean gravity.
    pub body_to_room: Option<Quat>,
    /// Mean gyro reading per end, body frame, rad/s: the first gyro offsets.
    pub gyro_offsets: [Vec3; 2],
    /// The field seen now, for the next run's comparison.
    pub field: Option<FieldReference>,
}

impl FloorZeroResult {
    /// The outcome of one check.
    pub fn outcome(&self, check: Check) -> Option<&CheckOutcome> {
        self.outcomes.iter().find(|o| o.check == check)
    }
}

fn mean(vs: impl Iterator<Item = Vec3>) -> Option<Vec3> {
    let (sum, n) = vs.fold((Vec3::zeros(), 0usize), |(s, n), v| (s + v, n + 1));
    (n > 0).then(|| sum / n as f64)
}

fn outcome(
    check: Check,
    status: Status,
    message: impl Into<String>,
    value: Option<f64>,
) -> CheckOutcome {
    CheckOutcome {
        check,
        status,
        message: message.into(),
        value,
    }
}

fn end_name(i: usize) -> &'static str {
    if i == 0 { "red" } else { "blue" }
}

/// Runs the five acceptance checks.
pub fn check_floor_zero(input: &FloorZeroInput<'_>) -> FloorZeroResult {
    let mean_accel: [Option<Vec3>; 2] =
        [0, 1].map(|i| mean(input.imu[i].iter().map(|r| Vec3::from(r.accel))));
    let mean_gyro: [Option<Vec3>; 2] =
        [0, 1].map(|i| mean(input.imu[i].iter().map(|r| Vec3::from(r.gyro))));
    let mut outcomes = Vec::with_capacity(5);

    // Level.
    let mut level = outcome(
        Check::Level,
        Status::Pass,
        "Both IMUs read gravity on +Z.",
        None,
    );
    let mut worst = 0.0f64;
    for (i, accel) in mean_accel.iter().enumerate() {
        match *accel {
            None => {
                level = outcome(
                    Check::Level,
                    Status::Fail,
                    format!("No data from the {} end.", end_name(i)),
                    None,
                );
                break;
            }
            Some(a) => {
                let tilt = angle_between(&a, &Vec3::z()).to_degrees();
                worst = worst.max(tilt);
                if tilt > LEVEL_MAX_DEG {
                    level = outcome(
                        Check::Level,
                        Status::Fail,
                        format!(
                            "The {} end is tilted {tilt:.1}° (limit {LEVEL_MAX_DEG}°). Lay the stick flat, button up.",
                            end_name(i)
                        ),
                        Some(tilt),
                    );
                    break;
                }
            }
        }
    }
    if level.status == Status::Pass {
        level.value = Some(worst);
    }
    outcomes.push(level);

    // Still.
    let mut still = outcome(Check::Still, Status::Pass, "The stick was still.", None);
    'ends: for i in 0..2 {
        let rows = input.imu[i];
        let (Some(first), Some(last)) = (rows.first(), rows.last()) else {
            still = outcome(
                Check::Still,
                Status::Fail,
                format!("No data from the {} end.", end_name(i)),
                None,
            );
            break;
        };
        let seconds = (last.t_us - first.t_us) as f64 * 1e-6;
        if seconds < STILL_SECONDS {
            still = outcome(
                Check::Still,
                Status::Fail,
                format!(
                    "Only {seconds:.2} s of data from the {} end; hold still for {STILL_SECONDS} s.",
                    end_name(i)
                ),
                Some(seconds),
            );
            break;
        }
        let gyro_mean = mean_gyro[i].unwrap_or_else(Vec3::zeros);
        for r in rows {
            let dev = (Vec3::from(r.gyro) - gyro_mean).norm().to_degrees();
            let force = (Vec3::from(r.accel).norm() - GRAVITY).abs() / GRAVITY;
            if dev > STILL_GYRO_DPS || force > STILL_ACCEL_FRACTION {
                still = outcome(
                    Check::Still,
                    Status::Fail,
                    format!(
                        "The {} end moved ({dev:.1} °/s, force {:.0} % off). Hold still.",
                        end_name(i),
                        force * 100.0
                    ),
                    Some(dev),
                );
                break 'ends;
            }
        }
    }
    outcomes.push(still);

    // Consistent.
    let consistent = match (mean_accel[0], mean_accel[1]) {
        (Some(a), Some(b)) => {
            let diff = angle_between(&a, &b).to_degrees();
            if diff <= CONSISTENT_MAX_DEG {
                outcome(
                    Check::Consistent,
                    Status::Pass,
                    "Both IMUs agree on gravity.",
                    Some(diff),
                )
            } else {
                outcome(
                    Check::Consistent,
                    Status::Fail,
                    format!(
                        "The IMUs disagree by {diff:.1}° (limit {CONSISTENT_MAX_DEG}°): check the mounting."
                    ),
                    Some(diff),
                )
            }
        }
        _ => outcome(
            Check::Consistent,
            Status::Fail,
            "Both ends are needed to compare gravity.",
            None,
        ),
    };
    outcomes.push(consistent);

    // Pointing.
    outcomes.push(if input.pointing_confirmed {
        outcome(
            Check::Pointing,
            Status::Pass,
            "Red tip confirmed towards shomen.",
            None,
        )
    } else {
        outcome(
            Check::Pointing,
            Status::Fail,
            "Confirm that the red tip points at shomen.",
            None,
        )
    });

    // Magnetic field.
    let (field_outcome, field) = check_field(input, &mean_accel);
    outcomes.push(field_outcome);

    let passed = outcomes.iter().all(|o| o.status != Status::Fail);
    let body_to_room = match (mean_accel[0], mean_accel[1]) {
        (Some(a), Some(b)) => Quat::rotation_between(&(a.normalize() + b.normalize()), &Vec3::z()),
        _ => None,
    };
    FloorZeroResult {
        outcomes,
        passed,
        body_to_room,
        gyro_offsets: [
            mean_gyro[0].unwrap_or_else(Vec3::zeros),
            mean_gyro[1].unwrap_or_else(Vec3::zeros),
        ],
        field,
    }
}

fn check_field(
    input: &FloorZeroInput<'_>,
    mean_accel: &[Option<Vec3>; 2],
) -> (CheckOutcome, Option<FieldReference>) {
    let fields: [Option<Vec3>; 2] = [0, 1].map(|i| {
        if input.mag_calibrated[i] {
            mean(input.mag[i].iter().map(|r| Vec3::from(r.field_ut)))
        } else {
            None
        }
    });
    let present: Vec<Vec3> = fields.iter().flatten().copied().collect();
    if present.is_empty() {
        return (
            outcome(
                Check::MagneticField,
                Status::Skipped,
                "No calibrated magnetometer: heading will use the gyroscopes only.",
                None,
            ),
            None,
        );
    }
    for (i, f) in fields.iter().enumerate() {
        if let Some(f) = f {
            let b = f.norm();
            if b < FIELD_RANGE_UT.0 || b > FIELD_RANGE_UT.1 {
                return (
                    outcome(
                        Check::MagneticField,
                        Status::Fail,
                        format!(
                            "The {} field is {b:.0} µT, outside {}–{} µT. Move away from steel and electronics.",
                            end_name(i),
                            FIELD_RANGE_UT.0,
                            FIELD_RANGE_UT.1
                        ),
                        Some(b),
                    ),
                    None,
                );
            }
        }
    }
    if let [a, b] = present[..] {
        let mag_diff = (a.norm() - b.norm()).abs() / a.norm().max(b.norm());
        let dir_diff = angle_between(&a, &b).to_degrees();
        if mag_diff > FIELD_MAGNITUDE_TOLERANCE || dir_diff > FIELD_ENDS_DIRECTION_DEG {
            return (
                outcome(
                    Check::MagneticField,
                    Status::Fail,
                    format!(
                        "The two magnetometers disagree ({:.0} % in magnitude, {dir_diff:.0}° in direction).",
                        mag_diff * 100.0
                    ),
                    Some(dir_diff),
                ),
                None,
            );
        }
    }
    let combined = present.iter().fold(Vec3::zeros(), |s, v| s + v) / present.len() as f64;
    let up = [mean_accel[0], mean_accel[1]]
        .into_iter()
        .flatten()
        .fold(Vec3::zeros(), |s, a| s + a.normalize());
    let dip = angle_between(&combined, &up).to_degrees() - 90.0;
    let reference = FieldReference {
        field_body: combined,
        magnitude_ut: combined.norm(),
        dip_deg: dip,
    };
    if let Some(prev) = input.previous {
        let mag_diff =
            (reference.magnitude_ut - prev.magnitude_ut).abs() / prev.magnitude_ut.max(1e-9);
        let dir_diff = angle_between(&reference.field_body, &prev.field_body).to_degrees();
        if mag_diff > FIELD_MAGNITUDE_TOLERANCE || dir_diff > FIELD_PREVIOUS_DIRECTION_DEG {
            return (
                outcome(
                    Check::MagneticField,
                    Status::Warning,
                    format!(
                        "The field differs from the previous floor-zero ({:.0} %, {dir_diff:.0}°): the stick may be in a different spot.",
                        mag_diff * 100.0
                    ),
                    Some(dir_diff),
                ),
                Some(reference),
            );
        }
    }
    (
        outcome(
            Check::MagneticField,
            Status::Pass,
            "The magnetic field is sane.",
            Some(reference.magnitude_ut),
        ),
        Some(reference),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calib::Calibration;
    use crate::magnetics::fit_mag_calibration;
    use crate::session::SessionData;
    use crate::synth::{SimConfig, Trajectory, simulate};
    use crate::units::STANDARD_MAG_UT_PER_LSB;
    use shirotaru_proto::End;

    fn session(q: Quat, cfg: &SimConfig, cal: &Calibration) -> SessionData {
        simulate(&Trajectory::still(q), cfg).to_session(cal)
    }

    fn run(
        s: &SessionData,
        calibrated: bool,
        confirmed: bool,
        previous: Option<FieldReference>,
    ) -> FloorZeroResult {
        let imu: [Vec<ImuRow>; 2] = [0, 1].map(|i| s.imu_of(End::ALL[i]).copied().collect());
        let mag: [Vec<MagRow>; 2] = [0, 1].map(|i| s.mag_of(End::ALL[i]).copied().collect());
        check_floor_zero(&FloorZeroInput {
            imu: [&imu[0], &imu[1]],
            mag: [&mag[0], &mag[1]],
            mag_calibrated: [calibrated; 2],
            pointing_confirmed: confirmed,
            previous,
        })
    }

    #[test]
    fn a_level_still_stick_passes_everything() {
        let s = session(
            Quat::identity(),
            &SimConfig::ideal(1.0),
            &Calibration::standard(),
        );
        let r = run(&s, true, true, None);
        assert!(r.passed, "{:#?}", r.outcomes);
        assert_eq!(r.outcomes.len(), 5);
        assert!(r.outcomes.iter().all(|o| o.status == Status::Pass));
        let q = r.body_to_room.unwrap();
        assert!(q.angle() < 1e-6);
        let f = r.field.unwrap();
        assert!((f.magnitude_ut - 50.0).abs() < 0.1);
        assert!((f.dip_deg - 73.0).abs() < 0.2, "{}", f.dip_deg);
        assert_eq!(r.outcome(Check::Level).unwrap().status, Status::Pass);
    }

    #[test]
    fn gyro_offsets_are_the_window_means() {
        let mut cfg = SimConfig::ideal(1.0);
        cfg.gyro_bias_dps = [Vec3::new(3.0, -2.0, 1.0), Vec3::new(-1.0, 2.0, 0.5)];
        let s = session(Quat::identity(), &cfg, &Calibration::standard());
        let r = run(&s, false, true, None);
        assert!(
            r.passed,
            "a constant offset is not motion: {:#?}",
            r.outcomes
        );
        assert!((r.gyro_offsets[0].x.to_degrees() - 3.0).abs() < 0.05);
        assert!((r.gyro_offsets[1].y.to_degrees() - 2.0).abs() < 0.05);
    }

    #[test]
    fn a_tilted_stick_fails_level_and_reports_the_angle() {
        let tilted = Quat::from_euler_angles(0.0, 5f64.to_radians(), 0.0);
        let s = session(tilted, &SimConfig::ideal(1.0), &Calibration::standard());
        let r = run(&s, false, true, None);
        assert!(!r.passed);
        let level = r.outcome(Check::Level).unwrap();
        assert_eq!(level.status, Status::Fail);
        assert!((level.value.unwrap() - 5.0).abs() < 0.1);
        assert!(level.message.contains("tilted"));
        let q = r.body_to_room.unwrap();
        // The tilt is removed: gravity maps to +Z.
        let g = tilted.inverse() * Vec3::z();
        assert!(angle_between(&(q * g), &Vec3::z()) < 1e-3);
    }

    #[test]
    fn motion_fails_the_still_check() {
        let traj = Trajectory::euler(|t| (0.0, 0.0, 0.5 * t));
        let s = simulate(&traj, &SimConfig::ideal(1.0)).to_session(&Calibration::standard());
        let imu: [Vec<ImuRow>; 2] = [0, 1].map(|i| s.imu_of(End::ALL[i]).copied().collect());
        // The rotation is about Z, so the level check still passes.
        let r = check_floor_zero(&FloorZeroInput {
            imu: [&imu[0], &imu[1]],
            mag: [&[], &[]],
            mag_calibrated: [false; 2],
            pointing_confirmed: true,
            previous: None,
        });
        // Constant rate means no deviation from the mean: still passes. Accelerate instead.
        assert_eq!(r.outcome(Check::Still).unwrap().status, Status::Pass);
        let shaky = Trajectory::euler(|t| (0.0, 0.0, 0.3 * (10.0 * t).sin()));
        let s = simulate(&shaky, &SimConfig::ideal(1.0)).to_session(&Calibration::standard());
        let r = run(&s, false, true, None);
        let still = r.outcome(Check::Still).unwrap();
        assert_eq!(still.status, Status::Fail, "{still:?}");
        assert!(still.message.contains("moved"));
    }

    #[test]
    fn a_short_window_or_missing_end_fails() {
        let s = session(
            Quat::identity(),
            &SimConfig::ideal(0.3),
            &Calibration::standard(),
        );
        let r = run(&s, false, true, None);
        let still = r.outcome(Check::Still).unwrap();
        assert_eq!(still.status, Status::Fail);
        assert!(still.message.contains("hold still"));
        let r = check_floor_zero(&FloorZeroInput {
            imu: [&[], &[]],
            mag: [&[], &[]],
            mag_calibrated: [false; 2],
            pointing_confirmed: true,
            previous: None,
        });
        assert!(!r.passed);
        assert!(r.body_to_room.is_none());
        assert_eq!(r.outcome(Check::Level).unwrap().status, Status::Fail);
        assert_eq!(r.outcome(Check::Still).unwrap().status, Status::Fail);
        assert_eq!(r.outcome(Check::Consistent).unwrap().status, Status::Fail);
        assert_eq!(
            r.outcome(Check::MagneticField).unwrap().status,
            Status::Skipped
        );
        assert_eq!(r.gyro_offsets, [Vec3::zeros(); 2]);
        // Only the blue end present.
        let full = session(
            Quat::identity(),
            &SimConfig::ideal(1.0),
            &Calibration::standard(),
        );
        let blue: Vec<ImuRow> = full.imu_of(End::Blue).copied().collect();
        let r = check_floor_zero(&FloorZeroInput {
            imu: [&[], &blue],
            mag: [&[], &[]],
            mag_calibrated: [false; 2],
            pointing_confirmed: true,
            previous: None,
        });
        assert!(r.outcome(Check::Level).unwrap().message.contains("red"));
        assert!(r.outcome(Check::Still).unwrap().message.contains("red"));
    }

    #[test]
    fn a_mismounted_imu_fails_consistency() {
        let mut s = session(
            Quat::identity(),
            &SimConfig::ideal(1.0),
            &Calibration::standard(),
        );
        let tilt = Quat::from_euler_angles(0.0, 3f64.to_radians(), 0.0);
        for r in s.imu.iter_mut().filter(|r| r.end == End::Blue) {
            r.accel = (tilt * Vec3::from(r.accel)).into();
        }
        let r = run(&s, false, true, None);
        let c = r.outcome(Check::Consistent).unwrap();
        assert_eq!(c.status, Status::Fail);
        assert!((c.value.unwrap() - 3.0).abs() < 0.1);
        assert_eq!(
            r.outcome(Check::Level).unwrap().status,
            Status::Fail,
            "3° exceeds the 2° level limit too"
        );
        let mut slight = session(
            Quat::identity(),
            &SimConfig::ideal(1.0),
            &Calibration::standard(),
        );
        let small = Quat::from_euler_angles(0.0, 1.5f64.to_radians(), 0.0);
        for r in slight.imu.iter_mut().filter(|r| r.end == End::Blue) {
            r.accel = (small * Vec3::from(r.accel)).into();
        }
        let r = run(&slight, false, true, None);
        assert_eq!(r.outcome(Check::Level).unwrap().status, Status::Pass);
        assert_eq!(r.outcome(Check::Consistent).unwrap().status, Status::Pass);
    }

    #[test]
    fn pointing_must_be_confirmed() {
        let s = session(
            Quat::identity(),
            &SimConfig::ideal(1.0),
            &Calibration::standard(),
        );
        let r = run(&s, false, false, None);
        assert!(!r.passed);
        assert_eq!(r.outcome(Check::Pointing).unwrap().status, Status::Fail);
        assert_eq!(
            r.outcome(Check::MagneticField).unwrap().status,
            Status::Skipped
        );
    }

    fn calibrated(cfg: &SimConfig) -> Calibration {
        // Calibrate from a sweep with the same iron effects.
        let sweep = simulate(
            &Trajectory::tumble(),
            &SimConfig {
                duration_s: 60.0,
                ..cfg.clone()
            },
        );
        let mut cal = Calibration::standard();
        for end in End::ALL {
            let raw: Vec<[i16; 3]> = sweep
                .mag
                .iter()
                .filter(|r| r.end == end)
                .map(|r| r.raw)
                .collect();
            let fit = fit_mag_calibration(end, &raw, STANDARD_MAG_UT_PER_LSB)
                .unwrap()
                .calibration;
            cal.mag[end.index()] = Some(fit);
        }
        cal
    }

    #[test]
    fn the_field_checks_use_calibrated_magnetometers() {
        let cfg = SimConfig::realistic(1.0, 4);
        let cal = calibrated(&cfg);
        let s = session(Quat::identity(), &cfg, &cal);
        let r = run(&s, true, true, None);
        assert!(r.passed, "{:#?}", r.outcomes);
        let field = r.outcome(Check::MagneticField).unwrap();
        assert_eq!(field.status, Status::Pass);
        let reference = r.field.unwrap();
        // The same place again: no warning. A rotated or weaker field: warning.
        let again = run(&s, true, true, Some(reference));
        assert_eq!(
            again.outcome(Check::MagneticField).unwrap().status,
            Status::Pass
        );
        let moved = FieldReference {
            field_body: Quat::from_euler_angles(0.0, 40f64.to_radians(), 0.0)
                * reference.field_body,
            ..reference
        };
        let warned = run(&s, true, true, Some(moved));
        assert_eq!(
            warned.outcome(Check::MagneticField).unwrap().status,
            Status::Warning
        );
        assert!(warned.passed, "a warning does not block");
        let weaker = FieldReference {
            magnitude_ut: reference.magnitude_ut * 1.5,
            ..reference
        };
        assert_eq!(
            run(&s, true, true, Some(weaker))
                .outcome(Check::MagneticField)
                .unwrap()
                .status,
            Status::Warning
        );
    }

    #[test]
    fn implausible_or_inconsistent_fields_fail() {
        let mut cfg = SimConfig::ideal(1.0);
        cfg.field_room_ut = Vec3::new(100.0, 0.0, 0.0);
        let s = session(Quat::identity(), &cfg, &Calibration::standard());
        let r = run(&s, true, true, None);
        let f = r.outcome(Check::MagneticField).unwrap();
        assert_eq!(f.status, Status::Fail);
        assert!(f.message.contains("outside"));
        assert!(!r.passed && r.field.is_none());

        let mut cfg = SimConfig::ideal(1.0);
        cfg.hard_iron[1] = Vec3::new(0.0, 3000.0, 0.0);
        let s = session(Quat::identity(), &cfg, &Calibration::standard());
        let r = run(&s, true, true, None);
        let f = r.outcome(Check::MagneticField).unwrap();
        assert_eq!(f.status, Status::Fail);
        assert!(f.message.contains("disagree"), "{}", f.message);

        // Only one calibrated end: its field is used alone.
        let s = session(
            Quat::identity(),
            &SimConfig::ideal(1.0),
            &Calibration::standard(),
        );
        let imu: [Vec<ImuRow>; 2] = [0, 1].map(|i| s.imu_of(End::ALL[i]).copied().collect());
        let mag: [Vec<MagRow>; 2] = [0, 1].map(|i| s.mag_of(End::ALL[i]).copied().collect());
        let r = check_floor_zero(&FloorZeroInput {
            imu: [&imu[0], &imu[1]],
            mag: [&mag[0], &mag[1]],
            mag_calibrated: [false, true],
            pointing_confirmed: true,
            previous: None,
        });
        assert_eq!(
            r.outcome(Check::MagneticField).unwrap().status,
            Status::Pass
        );
        assert!(r.field.is_some());
        let r = check_floor_zero(&FloorZeroInput {
            imu: [&imu[0], &imu[1]],
            mag: [&mag[0], &mag[1]],
            mag_calibrated: [true, false],
            pointing_confirmed: true,
            previous: None,
        });
        assert_eq!(
            r.outcome(Check::MagneticField).unwrap().status,
            Status::Pass
        );
    }
}
