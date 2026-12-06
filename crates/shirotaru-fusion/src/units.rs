//! Units, physical constants and frame conversions (plan.md §2.2).

use nalgebra::{Matrix3, UnitQuaternion, Vector3};
use shirotaru_proto::{End, MagInfo, R_SB_BLUE, R_SB_RED};

/// Three-vector of `f64`.
pub type Vec3 = Vector3<f64>;
/// Unit quaternion of `f64`.
pub type Quat = UnitQuaternion<f64>;

/// Standard gravity in m/s².
pub const GRAVITY: f64 = 9.806_65;
/// Microtesla per gauss.
pub const UT_PER_GAUSS: f64 = 100.0;
/// Fusion grid rate in Hz (the IMU output data rate).
pub const GRID_HZ: f64 = 104.0;
/// Standard magnetometer sensitivity: the QMC5883L at ±2 G, µT per count.
pub const STANDARD_MAG_UT_PER_LSB: f64 = UT_PER_GAUSS / 12_000.0;

/// Degrees to radians.
pub fn deg_to_rad(deg: f64) -> f64 {
    deg.to_radians()
}

/// Radians to degrees.
pub fn rad_to_deg(rad: f64) -> f64 {
    rad.to_degrees()
}

/// Microseconds to seconds.
pub fn us_to_s(us: i64) -> f64 {
    us as f64 * 1e-6
}

/// Seconds to whole microseconds, rounded to the nearest.
pub fn s_to_us(s: f64) -> i64 {
    (s * 1e6).round() as i64
}

/// Sensor-to-body rotation of `end` as a matrix (plan.md §2.2, D15).
pub fn r_sb(end: End) -> Matrix3<f64> {
    let m = match end {
        End::Red => R_SB_RED,
        End::Blue => R_SB_BLUE,
    };
    matrix_from_i8(&m)
}

/// Converts a small integer matrix, rows first.
pub fn matrix_from_i8(m: &[[i8; 3]; 3]) -> Matrix3<f64> {
    Matrix3::from_fn(|r, c| f64::from(m[r][c]))
}

/// Angle in radians between two vectors, 0 when either is zero.
pub fn angle_between(a: &Vec3, b: &Vec3) -> f64 {
    let na = a.norm();
    let nb = b.norm();
    if na < 1e-12 || nb < 1e-12 {
        return 0.0;
    }
    (a.dot(b) / (na * nb)).clamp(-1.0, 1.0).acos()
}

/// Smooth step from 0 at `lo` to 1 at `hi`, clamped.
pub fn smoothstep(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Conversion factors for raw IMU counts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuScale {
    /// m/s² per accelerometer count.
    pub accel_mps2_per_lsb: f64,
    /// rad/s per gyroscope count.
    pub gyro_rads_per_lsb: f64,
}

impl ImuScale {
    /// The planned ±16 g / ±2000 dps ranges.
    pub const STANDARD: ImuScale = ImuScale {
        accel_mps2_per_lsb: 16.0 * GRAVITY / 32768.0,
        gyro_rads_per_lsb: 0.070 * std::f64::consts::PI / 180.0,
    };

    /// Builds the factors from the full-scale ranges in `DeviceInfo`.
    ///
    /// Accelerometer sensitivity is `range / 32768`. Gyroscope sensitivity
    /// follows the LSM6DS3 datasheet table (4.375 mdps/LSB at ±125 dps up to
    /// 70 mdps/LSB at ±2000 dps); other ranges fall back to `range / 32768`.
    pub fn from_ranges(accel_range_g: u8, gyro_range_dps: u16) -> Self {
        let accel = f64::from(accel_range_g.max(1)) * GRAVITY / 32768.0;
        let mdps = match gyro_range_dps {
            125 => 4.375,
            245 | 250 => 8.75,
            500 => 17.5,
            1000 => 35.0,
            2000 => 70.0,
            other => f64::from(other.max(1)) * 1000.0 / 32768.0,
        };
        ImuScale {
            accel_mps2_per_lsb: accel,
            gyro_rads_per_lsb: mdps * 1e-3 * std::f64::consts::PI / 180.0,
        }
    }
}

/// µT per count for a magnetometer, `None` without a usable chip.
pub fn mag_ut_per_lsb(info: &MagInfo) -> Option<f64> {
    if info.lsb_per_gauss == 0 {
        None
    } else {
        Some(UT_PER_GAUSS / f64::from(info.lsb_per_gauss))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shirotaru_proto::MagPart;

    #[test]
    fn conversions_round_trip() {
        assert!((rad_to_deg(deg_to_rad(37.5)) - 37.5).abs() < 1e-12);
        assert_eq!(s_to_us(us_to_s(1_234_567)), 1_234_567);
        assert_eq!(s_to_us(0.5), 500_000);
    }

    #[test]
    fn r_sb_is_a_proper_rotation() {
        for end in End::ALL {
            let m = r_sb(end);
            assert!((m.determinant() - 1.0).abs() < 1e-12);
            assert!((m * m.transpose() - Matrix3::identity()).norm() < 1e-12);
        }
        assert_eq!(r_sb(End::Red), Matrix3::identity());
        assert_eq!(
            r_sb(End::Blue) * Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(-1.0, -2.0, 3.0)
        );
    }

    #[test]
    fn angle_between_handles_edges() {
        let x = Vec3::x();
        assert!((angle_between(&x, &Vec3::y()) - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(angle_between(&Vec3::zeros(), &x), 0.0);
        assert_eq!(angle_between(&x, &Vec3::zeros()), 0.0);
        assert!(angle_between(&x, &x).abs() < 1e-7);
        assert!((angle_between(&x, &-x) - std::f64::consts::PI).abs() < 1e-7);
    }

    #[test]
    fn smoothstep_is_clamped_and_monotonic() {
        assert_eq!(smoothstep(1.0, 2.0, 0.0), 0.0);
        assert_eq!(smoothstep(1.0, 2.0, 3.0), 1.0);
        assert!((smoothstep(1.0, 2.0, 1.5) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn imu_scale_matches_the_datasheet() {
        let s = ImuScale::from_ranges(16, 2000);
        assert!((s.accel_mps2_per_lsb - ImuScale::STANDARD.accel_mps2_per_lsb).abs() < 1e-15);
        assert!((s.gyro_rads_per_lsb - ImuScale::STANDARD.gyro_rads_per_lsb).abs() < 1e-15);
        // 0.488 mg per count at ±16 g.
        assert!((s.accel_mps2_per_lsb / GRAVITY * 1000.0 - 0.488).abs() < 1e-3);
        for (range, mdps) in [
            (125, 4.375),
            (250, 8.75),
            (245, 8.75),
            (500, 17.5),
            (1000, 35.0),
        ] {
            let s = ImuScale::from_ranges(2, range);
            assert!((s.gyro_rads_per_lsb.to_degrees() * 1000.0 - mdps).abs() < 1e-9);
        }
        let odd = ImuScale::from_ranges(0, 0);
        assert!(odd.accel_mps2_per_lsb > 0.0 && odd.gyro_rads_per_lsb > 0.0);
        let fallback = ImuScale::from_ranges(4, 300);
        assert!((fallback.gyro_rads_per_lsb.to_degrees() * 32768.0 - 300.0).abs() < 1e-6);
    }

    #[test]
    fn mag_scale_needs_a_sensitivity() {
        let mut info = MagInfo {
            part: MagPart::Qmc5883l,
            odr_hz: 50,
            range_mg: 2000,
            lsb_per_gauss: 12000,
        };
        assert!((mag_ut_per_lsb(&info).unwrap() - STANDARD_MAG_UT_PER_LSB).abs() < 1e-15);
        info.lsb_per_gauss = 0;
        assert!(mag_ut_per_lsb(&info).is_none());
    }
}
