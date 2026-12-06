//! Per-plane error, margin and accuracy, and the cue interval (plan.md §2.4,
//! Phase 6 thrust drills).

use serde::{Deserialize, Serialize};

use crate::units::{Quat, Vec3};

/// 100 % margin, per plane, in degrees.
pub const REFERENCE_DEG: f64 = 45.0;
/// Cue interval for errors at or beyond the reference, milliseconds.
pub const CUE_FAR_INTERVAL_MS: f64 = 2000.0;
/// Shortest cue interval, reached at the edge of the margin, milliseconds.
pub const CUE_MIN_INTERVAL_MS: f64 = 250.0;

fn clamp_margin(margin_pct: f64) -> f64 {
    margin_pct.clamp(1.0, 100.0)
}

/// Margin percentage to an angle in degrees (clamped to 1–100 %).
pub fn margin_deg(margin_pct: f64) -> f64 {
    REFERENCE_DEG * clamp_margin(margin_pct) / 100.0
}

/// Accuracy shown to the user: `100 − margin %`.
pub fn accuracy_pct(margin_pct: f64) -> f64 {
    100.0 - clamp_margin(margin_pct)
}

/// A thrust target: where the red tip should point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Target {
    /// Degrees above the horizontal.
    pub elevation_deg: f64,
    /// Degrees from shomen, positive to the left.
    pub azimuth_deg: f64,
    /// Twist about the stick axis; `None` ignores roll.
    pub roll_deg: Option<f64>,
    /// Margin as a percentage of [`REFERENCE_DEG`].
    pub margin_pct: f64,
}

/// The three planes of the error (plan.md §2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaneMask {
    /// XY, rotation about Z: left/right.
    pub xy: bool,
    /// XZ, rotation about Y: up/down.
    pub xz: bool,
    /// YZ, rotation about X: twist.
    pub yz: bool,
}

impl PlaneMask {
    /// Azimuth and elevation, roll ignored.
    pub const THRUST: PlaneMask = PlaneMask {
        xy: true,
        xz: true,
        yz: false,
    };
    /// All three planes.
    pub const ALL: PlaneMask = PlaneMask {
        xy: true,
        xz: true,
        yz: true,
    };

    /// The planes a thrust target uses: roll only when the target sets it.
    pub fn for_target(target: &Target) -> PlaneMask {
        PlaneMask {
            yz: target.roll_deg.is_some(),
            ..PlaneMask::THRUST
        }
    }
}

/// Signed error per plane, degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneErrors {
    /// Left/right (about Z).
    pub xy_deg: f64,
    /// Up/down (about Y).
    pub xz_deg: f64,
    /// Twist (about X).
    pub yz_deg: f64,
}

impl PlaneErrors {
    /// The largest absolute error among the used planes; 0 when none is used.
    pub fn worst_used(&self, mask: PlaneMask) -> f64 {
        [
            (mask.xy, self.xy_deg),
            (mask.xz, self.xz_deg),
            (mask.yz, self.yz_deg),
        ]
        .into_iter()
        .filter(|(used, _)| *used)
        .fold(0.0, |m, (_, e)| m.max(e.abs()))
    }

    /// Every used plane is within the margin.
    pub fn on_target(&self, mask: PlaneMask, margin_pct: f64) -> bool {
        self.worst_used(mask) <= margin_deg(margin_pct)
    }
}

/// Orientation (body to room) that points the red tip at `target`.
pub fn target_quaternion(target: &Target) -> Quat {
    let roll = target.roll_deg.unwrap_or(0.0).to_radians();
    let pitch = -target.elevation_deg.to_radians();
    let yaw = target.azimuth_deg.to_radians();
    Quat::from_euler_angles(roll, pitch, yaw)
}

/// Per-plane error of `actual` against `target`, from the rotation vector of
/// `target⁻¹ ⊗ actual`. There is no gimbal-lock singularity.
pub fn plane_errors(target: &Quat, actual: &Quat) -> PlaneErrors {
    let v = (target.inverse() * actual).scaled_axis();
    PlaneErrors {
        xy_deg: v.z.to_degrees(),
        xz_deg: v.y.to_degrees(),
        yz_deg: v.x.to_degrees(),
    }
}

/// How often the practice beep sounds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CueInterval {
    /// On target: no beeps.
    Silence,
    /// A beep every this many milliseconds.
    Every(f64),
}

/// Maps the worst used error to a beep interval (Phase 6): every 2 s at the
/// reference error and beyond, shrinking linearly to `min_interval_ms` at the
/// margin, silence inside the margin.
pub fn cue_interval(worst_deg: f64, margin_pct: f64, min_interval_ms: f64) -> CueInterval {
    let margin = margin_deg(margin_pct);
    let e = worst_deg.abs();
    if e <= margin {
        CueInterval::Silence
    } else if e >= REFERENCE_DEG {
        CueInterval::Every(CUE_FAR_INTERVAL_MS)
    } else {
        let u = (e - margin) / (REFERENCE_DEG - margin);
        CueInterval::Every(min_interval_ms + (CUE_FAR_INTERVAL_MS - min_interval_ms) * u)
    }
}

/// Elevation of the long (blue to red) axis above the horizontal, degrees.
pub fn long_axis_elevation_deg(q_body_to_room: &Quat) -> f64 {
    let x = q_body_to_room * Vec3::x();
    x.z.clamp(-1.0, 1.0).asin().to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(e: f64, a: f64, r: Option<f64>) -> Target {
        Target {
            elevation_deg: e,
            azimuth_deg: a,
            roll_deg: r,
            margin_pct: 50.0,
        }
    }

    #[test]
    fn margin_and_accuracy_follow_the_spec() {
        assert_eq!(margin_deg(50.0), 22.5);
        assert_eq!(margin_deg(20.0), 9.0);
        assert_eq!(accuracy_pct(20.0), 80.0);
        assert_eq!(margin_deg(0.0), 0.45, "clamped to 1 %");
        assert_eq!(margin_deg(250.0), 45.0, "clamped to 100 %");
        assert_eq!(accuracy_pct(500.0), 0.0);
    }

    #[test]
    fn the_target_quaternion_points_the_red_tip() {
        for (e, a) in [
            (0.0, 0.0),
            (30.0, 0.0),
            (-30.0, 0.0),
            (10.0, 45.0),
            (80.0, -120.0),
        ] {
            let q = target_quaternion(&target(e, a, None));
            let d = q * Vec3::x();
            let (er, ar) = (e.to_radians(), a.to_radians());
            assert!(
                (d - Vec3::new(er.cos() * ar.cos(), er.cos() * ar.sin(), er.sin())).norm() < 1e-12
            );
            assert!((long_axis_elevation_deg(&q) - e).abs() < 1e-9);
        }
    }

    #[test]
    fn errors_are_split_into_the_three_planes() {
        let t = target_quaternion(&target(0.0, 0.0, None));
        let off = |roll: f64, pitch: f64, yaw: f64| {
            plane_errors(
                &t,
                &Quat::from_euler_angles(roll.to_radians(), pitch.to_radians(), yaw.to_radians()),
            )
        };
        let az = off(0.0, 0.0, 12.0);
        assert!(
            (az.xy_deg - 12.0).abs() < 1e-9 && az.xz_deg.abs() < 1e-9 && az.yz_deg.abs() < 1e-9
        );
        let el = off(0.0, -7.0, 0.0);
        assert!((el.xz_deg + 7.0).abs() < 1e-9 && el.xy_deg.abs() < 1e-9);
        let roll = off(9.0, 0.0, 0.0);
        assert!((roll.yz_deg - 9.0).abs() < 1e-9);
        assert!((az.worst_used(PlaneMask::THRUST) - 12.0).abs() < 1e-9);
        assert_eq!(roll.worst_used(PlaneMask::THRUST), 0.0, "roll is ignored");
        assert!((roll.worst_used(PlaneMask::ALL) - 9.0).abs() < 1e-9);
        assert_eq!(
            roll.worst_used(PlaneMask {
                xy: false,
                xz: false,
                yz: false
            }),
            0.0
        );
    }

    #[test]
    fn near_vertical_targets_have_no_singularity() {
        let t = target_quaternion(&target(89.0, 0.0, None));
        for pitch in [-85.0f64, -89.0, -90.0] {
            let actual = Quat::from_euler_angles(0.0, pitch.to_radians(), 0.0);
            let e = plane_errors(&t, &actual);
            assert!(e.xy_deg.is_finite() && e.xz_deg.is_finite() && e.yz_deg.is_finite());
        }
        // 4° of pitch error at the vertical is still 4° in the XZ plane.
        let actual = Quat::from_euler_angles(0.0, (-85.0f64).to_radians(), 0.0);
        let e = plane_errors(&t, &actual);
        assert!((e.xz_deg - 4.0).abs() < 1e-9, "{e:?}");
        // Azimuth is meaningless at the vertical: a 30° swing about Z is a
        // rotation about the stick axis seen from the target frame.
        let swung = Quat::from_euler_angles(0.0, (-89.0f64).to_radians(), 30f64.to_radians());
        let e = plane_errors(&t, &swung);
        assert!(e.xy_deg.abs() < 1.0 && e.yz_deg.abs() > 25.0, "{e:?}");
    }

    #[test]
    fn on_target_uses_only_the_used_planes() {
        let e = PlaneErrors {
            xy_deg: 20.0,
            xz_deg: -22.5,
            yz_deg: 80.0,
        };
        assert!(e.on_target(PlaneMask::THRUST, 50.0));
        assert!(!e.on_target(PlaneMask::ALL, 50.0));
        assert!(!e.on_target(PlaneMask::THRUST, 40.0));
        assert_eq!(
            PlaneMask::for_target(&target(0.0, 0.0, None)),
            PlaneMask::THRUST
        );
        assert_eq!(
            PlaneMask::for_target(&target(0.0, 0.0, Some(0.0))),
            PlaneMask::ALL
        );
    }

    #[test]
    fn cue_interval_shrinks_linearly_and_goes_silent() {
        let m = 50.0; // 22.5°
        assert_eq!(cue_interval(10.0, m, 250.0), CueInterval::Silence);
        assert_eq!(cue_interval(22.5, m, 250.0), CueInterval::Silence);
        assert_eq!(cue_interval(45.0, m, 250.0), CueInterval::Every(2000.0));
        assert_eq!(cue_interval(170.0, m, 250.0), CueInterval::Every(2000.0));
        match cue_interval(33.75, m, 250.0) {
            CueInterval::Every(ms) => assert!((ms - 1125.0).abs() < 1e-9, "{ms}"),
            other => panic!("{other:?}"),
        }
        match cue_interval(22.5001, m, 250.0) {
            CueInterval::Every(ms) => assert!((ms - 250.0).abs() < 1.0),
            other => panic!("{other:?}"),
        }
        assert_eq!(cue_interval(-30.0, m, 250.0), cue_interval(30.0, m, 250.0));
        assert_eq!(cue_interval(45.0, 100.0, 250.0), CueInterval::Silence);
        assert_eq!(cue_interval(46.0, 100.0, 250.0), CueInterval::Every(2000.0));
    }

    #[test]
    fn targets_serialise() {
        let t = target(30.0, -5.0, Some(2.0));
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(serde_json::from_str::<Target>(&json).unwrap(), t);
    }
}
