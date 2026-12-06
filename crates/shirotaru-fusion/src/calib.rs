//! Per-stick calibration and the conversion of raw counts to calibrated SI
//! values in the body frame (plan.md §2.2, §2.5, §7).

use nalgebra::{Matrix3, Quaternion};
use serde::{Deserialize, Serialize};
use shirotaru_proto::{DeviceInfo, End, ImuSample, MagSample, R_SB_BLUE, R_SB_RED};

use crate::units::{
    ImuScale, Quat, STANDARD_MAG_UT_PER_LSB, Vec3, mag_ut_per_lsb, matrix_from_i8, r_sb,
};

/// Converts `[w, x, y, z]` to a unit quaternion; a zero or non-finite input
/// gives the identity.
pub fn quat_from_array(a: [f64; 4]) -> Quat {
    let q = Quaternion::new(a[0], a[1], a[2], a[3]);
    if a.iter().all(|v| v.is_finite()) && q.norm() > 1e-12 {
        Quat::from_quaternion(q)
    } else {
        Quat::identity()
    }
}

/// Converts a unit quaternion to `[w, x, y, z]`.
pub fn quat_to_array(q: &Quat) -> [f64; 4] {
    [q.w, q.i, q.j, q.k]
}

/// Magnetic calibration of one end: `corrected = S·(raw − h)` in counts,
/// then scaled to µT and rotated into the body frame with `R_sm`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MagCalibration {
    /// Hard-iron offset in raw counts.
    pub hard_iron: [f64; 3],
    /// Soft-iron matrix, rows first, dimensionless.
    pub soft_iron: [[f64; 3]; 3],
    /// µT per count.
    pub ut_per_lsb: f64,
    /// Magnetometer-to-body mapping, a signed axis permutation.
    pub r_sm: [[i8; 3]; 3],
}

impl MagCalibration {
    /// No correction beyond scale and the default mounting of `end`.
    pub fn uncalibrated(end: End, ut_per_lsb: f64) -> Self {
        MagCalibration {
            hard_iron: [0.0; 3],
            soft_iron: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            ut_per_lsb,
            r_sm: match end {
                End::Red => R_SB_RED,
                End::Blue => R_SB_BLUE,
            },
        }
    }

    /// Calibrated field in µT, body frame.
    pub fn apply(&self, raw: MagSample) -> Vec3 {
        let h = Vec3::from(self.hard_iron);
        let s = Matrix3::from_fn(|r, c| self.soft_iron[r][c]);
        let sensor = Vec3::new(f64::from(raw[0]), f64::from(raw[1]), f64::from(raw[2]));
        matrix_from_i8(&self.r_sm) * (s * (sensor - h)) * self.ut_per_lsb
    }
}

/// Everything needed to turn raw frames into calibrated body-frame values.
///
/// It is snapshotted into every session, so old sessions stay re-fusable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    /// Floor-zero body-to-room rotation as `[w, x, y, z]`.
    pub floor_zero: [f64; 4],
    /// Gyroscope offsets per end (red, blue), body frame, rad/s.
    pub gyro_offset_radps: [[f64; 3]; 2],
    /// Magnetic calibration per end; `None` means uncalibrated.
    pub mag: [Option<MagCalibration>; 2],
    /// Accelerometer full scale in g.
    pub accel_range_g: u8,
    /// Gyroscope full scale in dps.
    pub gyro_range_dps: u16,
    /// µT per count per end, used while an end is uncalibrated.
    pub mag_ut_per_lsb: [f64; 2],
    /// Yaw offset stored at session-zero, radians.
    pub yaw_offset_rad: f64,
    /// Local field in the room frame stored at session-zero, µT.
    pub field_ref_ut: Option<[f64; 3]>,
}

impl Calibration {
    /// The planned ranges, no offsets and no magnetic calibration.
    pub fn standard() -> Self {
        Calibration {
            floor_zero: [1.0, 0.0, 0.0, 0.0],
            gyro_offset_radps: [[0.0; 3]; 2],
            mag: [None, None],
            accel_range_g: shirotaru_proto::ACCEL_RANGE_G,
            gyro_range_dps: shirotaru_proto::GYRO_RANGE_DPS,
            mag_ut_per_lsb: [STANDARD_MAG_UT_PER_LSB; 2],
            yaw_offset_rad: 0.0,
            field_ref_ut: None,
        }
    }

    /// Starts from the ranges and magnetometer sensitivities in `info`.
    pub fn from_device_info(info: &DeviceInfo) -> Self {
        let mut cal = Calibration::standard();
        cal.accel_range_g = info.accel_range_g;
        cal.gyro_range_dps = info.gyro_range_dps;
        for end in End::ALL {
            if let Some(scale) = mag_ut_per_lsb(&info.mag[end.index()]) {
                cal.mag_ut_per_lsb[end.index()] = scale;
            }
        }
        cal
    }

    /// Conversion factors for raw IMU counts.
    pub fn imu_scale(&self) -> ImuScale {
        ImuScale::from_ranges(self.accel_range_g, self.gyro_range_dps)
    }

    /// Floor-zero rotation as a unit quaternion.
    pub fn floor_zero_quat(&self) -> Quat {
        quat_from_array(self.floor_zero)
    }

    /// Whether `end` has a stored magnetic calibration.
    pub fn mag_calibrated(&self, end: End) -> bool {
        self.mag[end.index()].is_some()
    }

    /// Raw IMU sample (wire order `[gx, gy, gz, ax, ay, az]`) to calibrated
    /// body-frame `(accel m/s², gyro rad/s)`.
    pub fn imu_to_body(&self, end: End, raw: ImuSample) -> (Vec3, Vec3) {
        let scale = self.imu_scale();
        let r = r_sb(end);
        let gyro = Vec3::new(f64::from(raw[0]), f64::from(raw[1]), f64::from(raw[2]));
        let accel = Vec3::new(f64::from(raw[3]), f64::from(raw[4]), f64::from(raw[5]));
        (
            r * accel * scale.accel_mps2_per_lsb,
            r * gyro * scale.gyro_rads_per_lsb - Vec3::from(self.gyro_offset_radps[end.index()]),
        )
    }

    /// Raw magnetometer sample to the field in µT, body frame.
    pub fn mag_to_body(&self, end: End, raw: MagSample) -> Vec3 {
        match &self.mag[end.index()] {
            Some(cal) => cal.apply(raw),
            None => MagCalibration::uncalibrated(end, self.mag_ut_per_lsb[end.index()]).apply(raw),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::GRAVITY;

    #[test]
    fn quaternion_array_round_trip_and_fallback() {
        let q = Quat::from_euler_angles(0.1, -0.2, 0.3);
        let back = quat_from_array(quat_to_array(&q));
        assert!(q.angle_to(&back) < 1e-12);
        assert_eq!(quat_from_array([0.0; 4]), Quat::identity());
        assert_eq!(quat_from_array([f64::NAN, 0.0, 0.0, 1.0]), Quat::identity());
    }

    #[test]
    fn imu_conversion_uses_the_end_mounting_and_offsets() {
        let mut cal = Calibration::standard();
        cal.gyro_offset_radps[1] = [0.01, 0.0, 0.0];
        // One g on sensor +Z, a spin about sensor +X.
        let raw: ImuSample = [1000, 0, 0, 0, 0, 2048];
        let (a, g) = cal.imu_to_body(End::Red, raw);
        assert!((a.z - 2048.0 * 16.0 * GRAVITY / 32768.0).abs() < 1e-9);
        assert!(g.x > 0.0 && g.y == 0.0);
        let (ab, gb) = cal.imu_to_body(End::Blue, raw);
        assert!(ab.z > 0.0, "blue +Z is body +Z");
        assert!(gb.x < 0.0, "blue sensor +X is body -X, minus the offset");
        assert!((gb.x + g.x + 0.01).abs() < 1e-12);
    }

    #[test]
    fn magnetometer_calibration_is_applied_per_end() {
        let mut cal = Calibration::standard();
        let raw: MagSample = [1200, 0, 600];
        let plain = cal.mag_to_body(End::Red, raw);
        assert!((plain.x - 1200.0 * STANDARD_MAG_UT_PER_LSB).abs() < 1e-12);
        assert!(!cal.mag_calibrated(End::Red));
        let blue = cal.mag_to_body(End::Blue, raw);
        assert!((blue.x + plain.x).abs() < 1e-12, "blue is mirrored");
        let mut mc = MagCalibration::uncalibrated(End::Red, STANDARD_MAG_UT_PER_LSB);
        mc.hard_iron = [1200.0, 0.0, 0.0];
        cal.mag[0] = Some(mc);
        assert!(cal.mag_calibrated(End::Red));
        let shifted = cal.mag_to_body(End::Red, raw);
        assert!(shifted.x.abs() < 1e-12);
        assert!((shifted.z - plain.z).abs() < 1e-12);
    }

    #[test]
    fn device_info_supplies_ranges_and_sensitivity() {
        use shirotaru_proto::{
            DeviceInfo, FirmwareVersion, FittedPins, MagInfo, MagPart, Topology,
        };
        let qmc = MagInfo {
            part: MagPart::Qmc5883l,
            odr_hz: 50,
            range_mg: 2000,
            lsb_per_gauss: 12000,
        };
        let hmc = MagInfo {
            part: MagPart::Hmc5883l,
            odr_hz: 75,
            range_mg: 1900,
            lsb_per_gauss: 820,
        };
        let info = DeviceInfo {
            proto_major: 1,
            proto_minor: 0,
            fw_version: FirmwareVersion::default(),
            boot_id: 1,
            topology: Topology::Single,
            pins: FittedPins::default(),
            stick_id: 1,
            gateway_mac: [0; 6],
            follower: None,
            imu_who_am_i: [0x6A; 2],
            mag: [qmc, hmc],
            imu_odr_hz: 104,
            accel_range_g: 8,
            gyro_range_dps: 1000,
            i2c_switch: true,
            ring_capacity_bytes: 0,
            pairing_open: false,
        };
        let cal = Calibration::from_device_info(&info);
        assert_eq!(cal.accel_range_g, 8);
        assert_eq!(cal.gyro_range_dps, 1000);
        assert!((cal.mag_ut_per_lsb[1] - 100.0 / 820.0).abs() < 1e-12);
        let mut none = info;
        none.mag[0] = MagInfo::default();
        let cal = Calibration::from_device_info(&none);
        assert!((cal.mag_ut_per_lsb[0] - STANDARD_MAG_UT_PER_LSB).abs() < 1e-15);
    }

    #[test]
    fn calibration_serialises() {
        let mut cal = Calibration::standard();
        cal.field_ref_ut = Some([20.0, 0.0, -45.0]);
        let json = serde_json::to_string(&cal).unwrap();
        let back: Calibration = serde_json::from_str(&json).unwrap();
        assert_eq!(cal, back);
        assert_eq!(cal.floor_zero_quat(), Quat::identity());
    }
}
