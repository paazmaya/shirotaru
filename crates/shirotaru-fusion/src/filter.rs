//! Rigid-body attitude filter: a Mahony complementary filter with smooth
//! accelerometer gating and a yaw-only magnetic correction (plan.md Phase 2,
//! decision D32).
//!
//! The orientation `q` rotates body-frame vectors into the room frame
//! (X forward, Y left, Z up). The filter is fed the *centre* quantities of the
//! two ends ([`crate::combine`]).

use crate::units::{GRAVITY, Quat, Vec3, smoothstep};

/// Gains and gates of the filter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FilterConfig {
    /// Gravity correction gain, 1/s.
    pub kp_accel: f64,
    /// Heading correction gain at full trust, 1/s.
    pub kp_mag: f64,
    /// Accelerometer weight is 1 below this `| |f| − g | / g`.
    pub accel_dev_full: f64,
    /// Accelerometer weight is 0 above this `| |f| − g | / g` (0.15 g).
    pub accel_dev_zero: f64,
    /// Accelerometer weight is 1 below this angular rate, rad/s.
    pub accel_omega_full: f64,
    /// Accelerometer weight is 0 above this angular rate, rad/s (200 °/s).
    pub accel_omega_zero: f64,
    /// Heading gain starts to drop above this angular rate, rad/s.
    pub mag_omega_full: f64,
    /// Heading gain is 0 above this angular rate, rad/s.
    pub mag_omega_zero: f64,
    /// Smallest horizontal field component that fixes a heading, µT.
    pub min_horizontal_ut: f64,
}

impl Default for FilterConfig {
    fn default() -> Self {
        FilterConfig {
            kp_accel: 2.0,
            kp_mag: 0.6,
            accel_dev_full: 0.05,
            accel_dev_zero: 0.15,
            accel_omega_full: 100f64.to_radians(),
            accel_omega_zero: 200f64.to_radians(),
            mag_omega_full: 120f64.to_radians(),
            mag_omega_zero: 360f64.to_radians(),
            min_horizontal_ut: 3.0,
        }
    }
}

/// A combined magnetic reading with its trust.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagInput {
    /// Combined field, body frame, µT.
    pub field_body: Vec3,
    /// Trust score in `[0, 1]`.
    pub trust: f64,
}

/// What one update did, for the drift detector and the tests.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UpdateInfo {
    /// Weight given to the gravity correction.
    pub accel_weight: f64,
    /// Gain fraction given to the heading correction.
    pub mag_weight: f64,
    /// Heading error seen by the magnetometer, radians.
    pub yaw_error: f64,
}

/// The record stored at session-zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeadingZero {
    /// Heading the stick had before it was zeroed, radians.
    pub yaw_offset_rad: f64,
    /// Local field in the room frame after zeroing, if one was available.
    pub field_room: Option<Vec3>,
}

/// Mahony MARG filter.
#[derive(Debug, Clone)]
pub struct Mahony {
    q: Quat,
    cfg: FilterConfig,
    field_ref_room: Option<Vec3>,
}

impl Mahony {
    /// Starts level with heading 0.
    pub fn new(cfg: FilterConfig) -> Self {
        Mahony {
            q: Quat::identity(),
            cfg,
            field_ref_room: None,
        }
    }

    /// Current orientation, body to room.
    pub fn quaternion(&self) -> Quat {
        self.q
    }

    /// Replaces the orientation.
    pub fn set_quaternion(&mut self, q: Quat) {
        self.q = q;
    }

    /// The reference field the heading is held against, room frame.
    pub fn field_ref(&self) -> Option<Vec3> {
        self.field_ref_room
    }

    /// Sets or clears the reference field, room frame.
    pub fn set_field_ref(&mut self, field_room: Option<Vec3>) {
        self.field_ref_room = field_room;
    }

    /// Aligns roll and pitch with the measured specific force `f` and sets
    /// the heading of the body X axis to `yaw` radians.
    pub fn init_from_gravity(&mut self, f: &Vec3, yaw: f64) {
        let tilt = Quat::rotation_between(f, &Vec3::z()).unwrap_or_else(|| {
            Quat::from_axis_angle(
                &nalgebra::Unit::new_normalize(Vec3::x()),
                std::f64::consts::PI,
            )
        });
        self.q = Quat::from_axis_angle(&Vec3::z_axis(), yaw) * tilt;
    }

    /// Heading of the body X axis about the room Z axis, radians. Undefined
    /// (0) when the stick points straight up or down.
    pub fn yaw(&self) -> f64 {
        yaw_of(&self.q)
    }

    /// Sets the heading to 0 and stores the field in the room frame
    /// (session-zero and re-zero).
    pub fn zero_heading(&mut self, m_c_body: Option<&Vec3>) -> HeadingZero {
        let yaw = self.yaw();
        self.q = Quat::from_axis_angle(&Vec3::z_axis(), -yaw) * self.q;
        let field_room = m_c_body.map(|m| self.q * m);
        self.field_ref_room = field_room;
        HeadingZero {
            yaw_offset_rad: yaw,
            field_room,
        }
    }

    /// Advances the filter by `dt` seconds.
    ///
    /// `omega` is the bias-corrected body rate, `accel` the centre specific
    /// force when both ends delivered it and no channel clipped, `mag` the
    /// combined field. The magnetometer only corrects yaw, against the
    /// filter's own tilt estimate.
    pub fn update(
        &mut self,
        dt: f64,
        omega: &Vec3,
        accel: Option<&Vec3>,
        mag: Option<&MagInput>,
    ) -> UpdateInfo {
        let mut info = UpdateInfo::default();
        let w = omega.norm();
        let mut correction = Vec3::zeros();

        if let Some(f) = accel {
            let norm = f.norm();
            if norm > 1e-6 {
                let dev = (norm - GRAVITY).abs() / GRAVITY;
                let weight = (1.0
                    - smoothstep(self.cfg.accel_dev_full, self.cfg.accel_dev_zero, dev))
                    * (1.0 - smoothstep(self.cfg.accel_omega_full, self.cfg.accel_omega_zero, w));
                let up_est = self.q.inverse() * Vec3::z();
                correction += (f / norm).cross(&up_est) * (self.cfg.kp_accel * weight);
                info.accel_weight = weight;
            }
        }

        if let (Some(m), Some(b_ref)) = (mag, self.field_ref_room) {
            let m_room = self.q * m.field_body;
            let (mh, bh) = (horizontal(&m_room), horizontal(&b_ref));
            if mh.norm() >= self.cfg.min_horizontal_ut && bh.norm() >= self.cfg.min_horizontal_ut {
                let err = mh.cross(&bh).z.atan2(mh.dot(&bh));
                let weight = m.trust.clamp(0.0, 1.0)
                    * (1.0 - smoothstep(self.cfg.mag_omega_full, self.cfg.mag_omega_zero, w));
                let yaw_rate = self.cfg.kp_mag * weight * err;
                correction += self.q.inverse() * Vec3::new(0.0, 0.0, yaw_rate);
                info.mag_weight = weight;
                info.yaw_error = err;
            }
        }

        let step = (omega + correction) * dt;
        self.q *= Quat::from_scaled_axis(step);
        info
    }
}

fn horizontal(v: &Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, 0.0)
}

/// Heading of the body X axis about Z, radians.
pub fn yaw_of(q: &Quat) -> f64 {
    let x = q * Vec3::x();
    if x.x.hypot(x.y) < 1e-9 {
        0.0
    } else {
        x.y.atan2(x.x)
    }
}

/// Smallest rotation angle between two orientations, radians.
pub fn angle_error(a: &Quat, b: &Quat) -> f64 {
    a.angle_to(b)
}

/// Roll and pitch error between two orientations in radians: the angle
/// between their "up" vectors in the body frame.
pub fn tilt_error(a: &Quat, b: &Quat) -> f64 {
    let ua = a.inverse() * Vec3::z();
    let ub = b.inverse() * Vec3::z();
    crate::units::angle_between(&ua, &ub)
}

/// Heading error between two orientations in radians, wrapped to `±π`: the
/// rotation about the room Z axis (the twist of `a ⊗ b⁻¹`). Unlike a
/// difference of headings it stays well defined when the stick points up.
pub fn yaw_error(a: &Quat, b: &Quat) -> f64 {
    let r = a * b.inverse();
    let d = 2.0 * r.k.atan2(r.w);
    (d + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combine::MagReference;
    use crate::synth::earth_field;

    fn run_still(f: &mut Mahony, q_true: &Quat, seconds: f64, with_mag: bool) {
        let up = q_true.inverse() * Vec3::z() * GRAVITY;
        let field = q_true.inverse() * earth_field(50.0, 73.0);
        let dt = 1.0 / 104.0;
        for _ in 0..(seconds / dt) as usize {
            let mag = with_mag.then_some(MagInput {
                field_body: field,
                trust: 1.0,
            });
            f.update(dt, &Vec3::zeros(), Some(&up), mag.as_ref());
        }
    }

    #[test]
    fn init_from_gravity_levels_the_stick() {
        let q_true = Quat::from_euler_angles(0.3, -0.5, 0.0);
        let f_body = q_true.inverse() * Vec3::z() * GRAVITY;
        let mut f = Mahony::new(FilterConfig::default());
        f.init_from_gravity(&f_body, 0.7);
        assert!(tilt_error(&f.quaternion(), &q_true) < 1e-9);
        assert!(
            (f.yaw()
                - yaw_of(
                    &(Quat::from_axis_angle(&Vec3::z_axis(), 0.7)
                        * Quat::rotation_between(&f_body, &Vec3::z()).unwrap())
                ))
            .abs()
                < 1e-9
        );
        // Upside down: the fallback rotates half a turn.
        let mut g = Mahony::new(FilterConfig::default());
        g.init_from_gravity(&(-Vec3::z() * GRAVITY), 0.0);
        assert!(((g.quaternion() * -Vec3::z()) - Vec3::z()).norm() < 1e-9);
    }

    #[test]
    fn gravity_pulls_a_wrong_tilt_back() {
        let q_true = Quat::from_euler_angles(0.2, 0.3, 0.0);
        let mut f = Mahony::new(FilterConfig::default());
        let info = {
            let up = q_true.inverse() * Vec3::z() * GRAVITY;
            f.update(0.01, &Vec3::zeros(), Some(&up), None)
        };
        assert!((info.accel_weight - 1.0).abs() < 1e-9);
        run_still(&mut f, &q_true, 6.0, false);
        assert!(tilt_error(&f.quaternion(), &q_true).to_degrees() < 0.05);
    }

    #[test]
    fn accelerometer_weight_falls_with_force_error_and_rate() {
        let mut f = Mahony::new(FilterConfig::default());
        let still = Vec3::z() * GRAVITY;
        assert!(
            (f.update(0.01, &Vec3::zeros(), Some(&still), None)
                .accel_weight
                - 1.0)
                .abs()
                < 1e-9
        );
        let strong = Vec3::z() * GRAVITY * 1.2;
        assert_eq!(
            f.update(0.01, &Vec3::zeros(), Some(&strong), None)
                .accel_weight,
            0.0
        );
        let fast = Vec3::new(0.0, 0.0, 250f64.to_radians());
        assert_eq!(f.update(0.001, &fast, Some(&still), None).accel_weight, 0.0);
        let mid = f.update(
            0.001,
            &Vec3::new(0.0, 0.0, 150f64.to_radians()),
            Some(&still),
            None,
        );
        assert!(mid.accel_weight > 0.0 && mid.accel_weight < 1.0);
        let none = f.update(0.01, &Vec3::zeros(), Some(&Vec3::zeros()), None);
        assert_eq!(none.accel_weight, 0.0);
        let without = f.update(0.01, &Vec3::zeros(), None, None);
        assert_eq!(without.accel_weight, 0.0);
    }

    #[test]
    fn the_magnetometer_corrects_yaw_only() {
        let q_true = Quat::from_euler_angles(0.0, 0.0, 0.0);
        let mut f = Mahony::new(FilterConfig::default());
        let field = q_true.inverse() * earth_field(50.0, 73.0);
        f.zero_heading(Some(&field));
        // Disturb heading by 30° and tilt by 0: only yaw may change.
        f.set_quaternion(Quat::from_euler_angles(0.0, 0.0, 30f64.to_radians()));
        let tilt_before = tilt_error(&f.quaternion(), &q_true);
        let info = {
            let up = Vec3::z() * GRAVITY;
            let mag = MagInput {
                field_body: field,
                trust: 1.0,
            };
            f.update(0.0, &Vec3::zeros(), Some(&up), Some(&mag))
        };
        assert!(info.yaw_error.abs() > 0.4, "{}", info.yaw_error);
        run_still(&mut f, &q_true, 15.0, true);
        assert!(yaw_error(&f.quaternion(), &q_true).to_degrees().abs() < 0.2);
        assert!(tilt_error(&f.quaternion(), &q_true) <= tilt_before + 1e-9);
    }

    #[test]
    fn no_trust_or_no_reference_means_no_heading_correction() {
        let q_true = Quat::identity();
        let field = earth_field(50.0, 73.0);
        let mut f = Mahony::new(FilterConfig::default());
        f.set_quaternion(Quat::from_euler_angles(0.0, 0.0, 0.5));
        let up = Vec3::z() * GRAVITY;
        let mag = MagInput {
            field_body: field,
            trust: 1.0,
        };
        let info = f.update(0.01, &Vec3::zeros(), Some(&up), Some(&mag));
        assert_eq!(info.mag_weight, 0.0, "no reference stored yet");
        f.set_field_ref(Some(field));
        assert_eq!(f.field_ref(), Some(field));
        let distrusted = MagInput { trust: 0.0, ..mag };
        let info = f.update(0.01, &Vec3::zeros(), Some(&up), Some(&distrusted));
        assert_eq!(info.mag_weight, 0.0);
        assert!(info.yaw_error.abs() > 0.1, "the error is still reported");
        let fast = Vec3::new(0.0, 0.0, 400f64.to_radians());
        let info = f.update(0.0, &fast, Some(&up), Some(&mag));
        assert_eq!(info.mag_weight, 0.0);
        // A vertical stick with a purely vertical field has no heading.
        let vertical = MagInput {
            field_body: Vec3::new(0.0, 0.0, -50.0),
            trust: 1.0,
        };
        let info = f.update(0.01, &Vec3::zeros(), Some(&up), Some(&vertical));
        assert_eq!(info.mag_weight, 0.0);
        let _ = q_true;
    }

    #[test]
    fn zeroing_sets_the_heading_and_stores_the_field() {
        let mut f = Mahony::new(FilterConfig::default());
        f.set_quaternion(Quat::from_euler_angles(0.1, 0.2, 1.0));
        let before = f.yaw();
        let m = f.quaternion().inverse() * earth_field(50.0, 73.0);
        let z = f.zero_heading(Some(&m));
        assert!((z.yaw_offset_rad - before).abs() < 1e-12);
        assert!(f.yaw().abs() < 1e-9);
        assert!((z.field_room.unwrap() - f.quaternion() * m).norm() < 1e-9);
        assert_eq!(f.field_ref(), z.field_room);
        let z2 = f.zero_heading(None);
        assert!(z2.field_room.is_none() && f.field_ref().is_none());
        let reference = MagReference::capture(&m, &f.quaternion());
        assert!(reference.magnitude_ut > 0.0);
    }

    #[test]
    fn yaw_helpers_wrap_and_handle_the_vertical() {
        assert_eq!(
            yaw_of(&Quat::from_euler_angles(
                0.0,
                -std::f64::consts::FRAC_PI_2,
                0.0
            )),
            0.0
        );
        let a = Quat::from_euler_angles(0.0, 0.0, 3.0);
        let b = Quat::from_euler_angles(0.0, 0.0, -3.0);
        let e = yaw_error(&a, &b);
        assert!(
            (e - (6.0 - std::f64::consts::TAU)).abs() < 1e-9,
            "wrapped: {e}"
        );
        assert!((angle_error(&a, &b) - (std::f64::consts::TAU - 6.0)).abs() < 1e-9);
        assert!(tilt_error(&a, &b) < 1e-9);
    }

    #[test]
    fn integration_follows_a_constant_spin() {
        let mut f = Mahony::new(FilterConfig::default());
        let omega = Vec3::new(0.0, 0.0, 1.0);
        for _ in 0..1000 {
            f.update(0.001, &omega, None, None);
        }
        assert!((f.yaw() - 1.0).abs() < 1e-9);
    }
}
