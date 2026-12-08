//! Conversions between the fusion crate's types and the bridge DTOs.

use shirotaru_fusion::calib::quat_to_array;
use shirotaru_fusion::combine::EndsUsed;
use shirotaru_fusion::drift::HeadingSource;
use shirotaru_fusion::floorzero::{Check, FieldReference, Status};
use shirotaru_fusion::fuse::FusedSample;
use shirotaru_fusion::plane::{
    PlaneErrors, PlaneMask, Target, margin_deg, plane_errors, target_quaternion,
};
use shirotaru_fusion::units::{Quat, Vec3};
use shirotaru_proto::{
    Battery, CommandResult, ConfigReport, DeviceInfo, Diagnostics, End, MagInfo, MagPart, Owner,
};

use crate::api::types::*;

/// Wire end to bridge end.
pub fn end_id(end: End) -> EndId {
    match end {
        End::Red => EndId::Red,
        End::Blue => EndId::Blue,
    }
}

/// Bridge end to wire end.
pub fn wire_end(end: EndId) -> End {
    match end {
        EndId::Red => End::Red,
        EndId::Blue => End::Blue,
    }
}

/// Which ends fed a pose.
pub fn ends_used(e: EndsUsed) -> EndsUsedDto {
    match e {
        EndsUsed::Both => EndsUsedDto::Both,
        EndsUsed::Red => EndsUsedDto::Red,
        EndsUsed::Blue => EndsUsedDto::Blue,
    }
}

/// Heading source.
pub fn heading(h: HeadingSource) -> HeadingSourceDto {
    match h {
        HeadingSource::Magnetic => HeadingSourceDto::Magnetic,
        HeadingSource::GyroOnly => HeadingSourceDto::GyroOnly,
    }
}

/// Tracking state implied by the ends that fed the newest pose.
pub fn tracking_of(e: EndsUsed) -> TrackingState {
    match e {
        EndsUsed::Both => TrackingState::Ok,
        EndsUsed::Red => TrackingState::MissingEnd(EndId::Blue),
        EndsUsed::Blue => TrackingState::MissingEnd(EndId::Red),
    }
}

/// Elevation, azimuth and roll of a body-to-room rotation, degrees.
///
/// Elevation is the angle of the stick axis above the horizontal, azimuth is
/// measured from shomen (+X) towards the left (+Y), and roll is the twist of
/// the body +Y axis about the stick axis relative to the horizontal "left".
pub fn euler_deg(q: &Quat) -> (f64, f64, f64) {
    let x = q * Vec3::x();
    let elevation = x.z.clamp(-1.0, 1.0).asin().to_degrees();
    let azimuth = x.y.atan2(x.x).to_degrees();
    let left = Vec3::z().cross(&x);
    let roll = if left.norm() < 1e-6 {
        0.0
    } else {
        let left = left.normalize();
        let y = q * Vec3::y();
        left.cross(&y).dot(&x).atan2(left.dot(&y)).to_degrees()
    };
    (elevation, azimuth, roll)
}

/// A pose DTO from a fused sample; `epoch_s` is the time that counts as 0.
pub fn pose_dto(s: &FusedSample, epoch_s: f64) -> PoseDto {
    let (elevation_deg, azimuth_deg, roll_deg) = euler_deg(&s.q);
    PoseDto {
        t_s: s.t_s - epoch_s,
        quat_wxyz: quat_to_array(&s.q).to_vec(),
        elevation_deg,
        azimuth_deg,
        roll_deg,
        yaw_sigma_deg: s.sigma_yaw.to_degrees(),
        heading: heading(s.heading),
        ends: ends_used(s.ends),
    }
}

/// A drill config as the fusion target.
pub fn target_of(d: &DrillConfig) -> Target {
    Target {
        elevation_deg: d.elevation_deg,
        azimuth_deg: d.azimuth_deg,
        roll_deg: d.roll_deg,
        margin_pct: d.margin_pct,
    }
}

/// Per-plane errors of `q` against `target`.
pub fn errors_dto(target: &Target, q: &Quat) -> (PlaneErrors, PlaneMask, PlaneErrorsDto) {
    let errors = plane_errors(&target_quaternion(target), q);
    let mask = PlaneMask::for_target(target);
    let worst = errors.worst_used(mask);
    let dto = PlaneErrorsDto {
        xy_deg: errors.xy_deg,
        xz_deg: errors.xz_deg,
        yz_deg: errors.yz_deg,
        worst_used_deg: worst,
        on_target: worst <= margin_deg(target.margin_pct),
    };
    (errors, mask, dto)
}

/// Battery message.
pub fn battery_dto(b: &Battery) -> BatteryDto {
    BatteryDto {
        soc_pct: b.reading.map(|r| r.soc_pct),
        millivolts: b.reading.map(|r| r.millivolts),
        charging: b.charging,
    }
}

/// Diagnostics message.
pub fn diagnostics_dto(d: &Diagnostics) -> DiagnosticsDto {
    let end = |i: usize| EndDiagnosticsDto {
        imu_bus_errors: d.per_end[i].imu_bus_errors,
        mag_bus_errors: d.per_end[i].mag_bus_errors,
        mag_skipped: d.per_end[i].mag_skipped,
        mag_overflow: d.per_end[i].mag_overflow,
        fifo_overruns: d.per_end[i].fifo_overruns,
    };
    DiagnosticsDto {
        red: end(0),
        blue: end(1),
        dropped_packets: d.dropped_packets,
        ring_high_water_pct: d.ring_high_water_pct,
        bad_frames: d.bad_frames,
        sync_residual_us: d.sync.map(|s| s.residual_us),
        missed_beacons: d.sync.map(|s| s.missed_beacons),
    }
}

fn mag_part(m: &MagInfo) -> MagPartDto {
    MagPartDto {
        part: match m.part {
            MagPart::None => MagPartKind::None,
            MagPart::Qmc5883l => MagPartKind::Qmc5883l,
            MagPart::Hmc5883l => MagPartKind::Hmc5883l,
            MagPart::Unsupported => MagPartKind::Unsupported,
        },
        odr_hz: m.odr_hz,
        range_mg: m.range_mg,
    }
}

/// Device info message.
pub fn device_info_dto(i: &DeviceInfo) -> DeviceInfoDto {
    DeviceInfoDto {
        proto_major: i.proto_major,
        proto_minor: i.proto_minor,
        firmware: format!(
            "{}.{}.{}",
            i.fw_version.major, i.fw_version.minor, i.fw_version.patch
        ),
        boot_id: i.boot_id,
        paired: i.topology == shirotaru_proto::Topology::Paired,
        stick_id: i.stick_id,
        battery_sense: i.pins.battery_sense,
        mag_red: mag_part(&i.mag[0]),
        mag_blue: mag_part(&i.mag[1]),
        imu_odr_hz: i.imu_odr_hz,
        accel_range_g: i.accel_range_g,
        gyro_range_dps: i.gyro_range_dps,
        follower_present: i.follower.is_some(),
        pairing_open: i.pairing_open,
    }
}

/// Config report message.
pub fn config_dto(c: &ConfigReport) -> ConfigReportDto {
    ConfigReportDto {
        owner: match c.owner {
            Owner::None => OwnerDto::None,
            Owner::Trainer => OwnerDto::Trainer,
            Owner::Game => OwnerDto::Game,
        },
        idle_timeout_s: c.idle_timeout_s,
        active_timeout_s: c.active_timeout_s,
        last_result: match c.last_result {
            CommandResult::Ok => CommandResultDto::Ok,
            CommandResult::NotOwner => CommandResultDto::NotOwner,
            CommandResult::Busy => CommandResultDto::Busy,
            CommandResult::OutOfRange => CommandResultDto::OutOfRange,
        },
    }
}

/// Floor-zero check kind.
pub fn check_kind(c: Check) -> FloorZeroCheckKind {
    match c {
        Check::Level => FloorZeroCheckKind::Level,
        Check::Still => FloorZeroCheckKind::Still,
        Check::Consistent => FloorZeroCheckKind::Consistent,
        Check::Pointing => FloorZeroCheckKind::Pointing,
        Check::MagneticField => FloorZeroCheckKind::MagneticField,
    }
}

/// Floor-zero check status.
pub fn check_status(s: Status) -> CheckStatus {
    match s {
        Status::Pass => CheckStatus::Pass,
        Status::Fail => CheckStatus::Fail,
        Status::Warning => CheckStatus::Warning,
        Status::Skipped => CheckStatus::Skipped,
    }
}

/// A field reference to its DTO.
pub fn field_ref_dto(f: &FieldReference) -> FieldReferenceDto {
    FieldReferenceDto {
        field_body: vec![f.field_body.x, f.field_body.y, f.field_body.z],
        magnitude_ut: f.magnitude_ut,
        dip_deg: f.dip_deg,
    }
}

/// Flattens `(a, b)` intervals to `a, b, a, b, …`.
pub fn flatten_pairs(pairs: &[(f64, f64)]) -> Vec<f64> {
    pairs.iter().flat_map(|(a, b)| [*a, *b]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn euler_of_known_rotations() {
        let (e, a, r) = euler_deg(&Quat::identity());
        assert!(e.abs() < 1e-9 && a.abs() < 1e-9 && r.abs() < 1e-9);
        // Pitch the red tip up 30°: elevation +30.
        let q = Quat::from_euler_angles(0.0, -30f64.to_radians(), 0.0);
        let (e, a, _) = euler_deg(&q);
        assert!((e - 30.0).abs() < 1e-9 && a.abs() < 1e-9);
        // Turn 40° to the left: azimuth +40.
        let q = Quat::from_euler_angles(0.0, 0.0, 40f64.to_radians());
        let (e, a, r) = euler_deg(&q);
        assert!(e.abs() < 1e-9 && (a - 40.0).abs() < 1e-9 && r.abs() < 1e-9);
        // Twist about the stick axis: roll.
        let q = Quat::from_euler_angles(25f64.to_radians(), 0.0, 0.0);
        let (e, _, r) = euler_deg(&q);
        assert!(e.abs() < 1e-9 && (r - 25.0).abs() < 1e-9, "{r}");
        // Straight up: roll is undefined and reported as 0.
        let q = Quat::from_euler_angles(0.0, -90f64.to_radians(), 0.0);
        assert_eq!(euler_deg(&q).2, 0.0);
    }

    #[test]
    fn errors_use_the_target_planes_and_margin() {
        let target = Target {
            elevation_deg: 0.0,
            azimuth_deg: 0.0,
            roll_deg: None,
            margin_pct: 50.0,
        };
        let (_, mask, dto) = errors_dto(&target, &Quat::identity());
        assert!(mask.xy && mask.xz && !mask.yz);
        assert!(dto.on_target && dto.worst_used_deg < 1e-9);
        let off = Quat::from_euler_angles(0.0, -30f64.to_radians(), 0.0);
        let (_, _, dto) = errors_dto(&target, &off);
        assert!(!dto.on_target, "30° is outside the 22.5° margin");
        assert!((dto.worst_used_deg - 30.0).abs() < 1e-6);
    }

    #[test]
    fn small_helpers_cover_their_cases() {
        assert_eq!(end_id(wire_end(EndId::Blue)), EndId::Blue);
        assert_eq!(end_id(wire_end(EndId::Red)), EndId::Red);
        assert_eq!(tracking_of(EndsUsed::Both), TrackingState::Ok);
        assert_eq!(
            tracking_of(EndsUsed::Red),
            TrackingState::MissingEnd(EndId::Blue)
        );
        assert_eq!(
            tracking_of(EndsUsed::Blue),
            TrackingState::MissingEnd(EndId::Red)
        );
        assert_eq!(ends_used(EndsUsed::Blue), EndsUsedDto::Blue);
        assert_eq!(heading(HeadingSource::GyroOnly), HeadingSourceDto::GyroOnly);
        assert_eq!(
            flatten_pairs(&[(1.0, 2.0), (3.0, 4.0)]),
            [1.0, 2.0, 3.0, 4.0]
        );
        for (s, d) in [
            (Status::Pass, CheckStatus::Pass),
            (Status::Fail, CheckStatus::Fail),
            (Status::Warning, CheckStatus::Warning),
            (Status::Skipped, CheckStatus::Skipped),
        ] {
            assert_eq!(check_status(s), d);
        }
        for (c, d) in [
            (Check::Level, FloorZeroCheckKind::Level),
            (Check::Still, FloorZeroCheckKind::Still),
            (Check::Consistent, FloorZeroCheckKind::Consistent),
            (Check::Pointing, FloorZeroCheckKind::Pointing),
            (Check::MagneticField, FloorZeroCheckKind::MagneticField),
        ] {
            assert_eq!(check_kind(c), d);
        }
    }
}
