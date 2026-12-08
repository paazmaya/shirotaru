//! Shared helpers of the bridge tests: simulated frames from a known motion.

use shirotaru_fusion::calib::MagCalibration;
use shirotaru_fusion::synth::{SimConfig, Trajectory, simulate};
use shirotaru_fusion::units::STANDARD_MAG_UT_PER_LSB;
use shirotaru_proto::{
    DeviceInfo, End, FirmwareVersion, FittedPins, MagInfo, MagPart, Message, Topology,
};

use crate::api::live::{LiveSessionHandle, encode_message};
use crate::api::types::{EndId, LiveMode, LiveStepResult};

/// The gateway description every test uses.
pub fn device_info(boot_id: u32) -> DeviceInfo {
    let mag = MagInfo {
        part: MagPart::Qmc5883l,
        odr_hz: 50,
        range_mg: 2000,
        lsb_per_gauss: 12_000,
    };
    DeviceInfo {
        proto_major: 1,
        proto_minor: 0,
        fw_version: FirmwareVersion {
            major: 0,
            minor: 3,
            patch: 1,
        },
        boot_id,
        topology: Topology::Single,
        pins: FittedPins::default(),
        stick_id: 7,
        gateway_mac: [0; 6],
        follower: None,
        imu_who_am_i: [0x6A; 2],
        mag: [mag; 2],
        imu_odr_hz: 104,
        accel_range_g: 16,
        gyro_range_dps: 2000,
        i2c_switch: false,
        ring_capacity_bytes: 0,
        pairing_open: false,
    }
}

/// Encodes a message as a frame.
pub fn frame(msg: &Message) -> Vec<u8> {
    encode_message(msg).expect("encodes")
}

/// `DeviceInfo` followed by the packets of a simulated motion.
pub fn messages(traj: &Trajectory, cfg: &SimConfig, boot_id: u32) -> Vec<Message> {
    let mut msgs = vec![Message::DeviceInfo(device_info(boot_id))];
    msgs.extend(simulate(traj, cfg).packetize(10, 7));
    msgs
}

/// The same as encoded frames.
pub fn frames(traj: &Trajectory, cfg: &SimConfig) -> Vec<Vec<u8>> {
    messages(traj, cfg, 5).iter().map(frame).collect()
}

/// A fresh free-mode handle.
pub fn handle() -> LiveSessionHandle {
    LiveSessionHandle::new(None, LiveMode::Free, 600).expect("handle")
}

/// A handle whose magnetometers count as calibrated with the identity fit.
pub fn calibrated_handle(mode: LiveMode) -> LiveSessionHandle {
    let mut h = LiveSessionHandle::new(None, mode, 600).expect("handle");
    for end in [End::Red, End::Blue] {
        let cal = MagCalibration::uncalibrated(end, STANDARD_MAG_UT_PER_LSB);
        h.set_mag_calibration(
            if end == End::Red {
                EndId::Red
            } else {
                EndId::Blue
            },
            Some(serde_json::to_string(&cal).unwrap()),
        )
        .unwrap();
    }
    h
}

/// Pushes every frame and returns the results.
pub fn feed(h: &mut LiveSessionHandle, frames: &[Vec<u8>]) -> Vec<LiveStepResult> {
    frames
        .iter()
        .map(|f| h.push_frame(f.clone()).expect("frame accepted"))
        .collect()
}
