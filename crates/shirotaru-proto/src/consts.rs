//! Constants shared by the firmware and the app.

/// Semantic wire version, major part. The app refuses a different major.
pub const PROTO_MAJOR: u8 = 1;
/// Semantic wire version, minor part. Minor bumps are backward-compatible.
pub const PROTO_MINOR: u8 = 0;

// --- Stick geometry (plan.md §2.2, D10) -------------------------------------

/// Stick length in millimetres.
pub const STICK_LENGTH_MM: u16 = 1820;
/// Stick diameter in millimetres.
pub const STICK_DIAMETER_MM: u16 = 30;
/// Distance of each sensor pair from its tip in millimetres.
pub const SENSOR_INSET_MM: u16 = 30;
/// Lever arm of each sensor pair from the stick centre in millimetres.
pub const LEVER_ARM_MM: u16 = STICK_LENGTH_MM / 2 - SENSOR_INSET_MM;

/// Sensor-to-body rotation of the red end (identity), rows first.
pub const R_SB_RED: [[i8; 3]; 3] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
/// Sensor-to-body rotation of the blue end (180° about Z), rows first.
pub const R_SB_BLUE: [[i8; 3]; 3] = [[-1, 0, 0], [0, -1, 0], [0, 0, 1]];

// --- Sensors -----------------------------------------------------------------

/// IMU output data rate in Hz.
pub const IMU_ODR_HZ: u16 = 104;
/// QMC5883L output data rate in Hz.
pub const MAG_ODR_HZ_QMC: u16 = 50;
/// HMC5883L output data rate in Hz.
pub const MAG_ODR_HZ_HMC: u16 = 75;
/// Accelerometer full scale in g.
pub const ACCEL_RANGE_G: u8 = 16;
/// Gyroscope full scale in degrees per second.
pub const GYRO_RANGE_DPS: u16 = 2000;
/// QMC5883L range in milligauss (±2 G).
pub const MAG_RANGE_MG_QMC: u16 = 2000;
/// QMC5883L sensitivity at ±2 G, LSB per gauss.
pub const MAG_LSB_PER_G_QMC: u16 = 12000;
/// HMC5883L range in milligauss (±1.9 G).
pub const MAG_RANGE_MG_HMC: u16 = 1900;
/// HMC5883L sensitivity at ±1.9 G, LSB per gauss.
pub const MAG_LSB_PER_G_HMC: u16 = 820;

// --- Packets (plan.md §3.1) --------------------------------------------------

/// Capacity of `ImuPacket::samples`.
pub const IMU_SAMPLES_MAX: usize = 12;
/// Capacity of `MagPacket::samples`.
pub const MAG_SAMPLES_MAX: usize = 8;
/// IMU samples per packet in the `standard` profile (≈100 ms).
pub const IMU_BATCH_STANDARD: u8 = 10;
/// IMU samples per packet in the `low_latency` profile or at a small MTU.
pub const IMU_BATCH_SMALL: u8 = 5;
/// Packet duration of the `standard` profile in milliseconds.
pub const PACKET_MS_STANDARD: u16 = 100;
/// Packet duration of the `low_latency` profile in milliseconds.
pub const PACKET_MS_LOW_LATENCY: u16 = 50;
/// Upper bound of any encoded frame in bytes (fits ESP-NOW and ATT MTU 185).
pub const MAX_FRAME_LEN: usize = 180;
/// ESP-NOW payload limit.
pub const ESPNOW_MAX_PAYLOAD: usize = 250;

// --- BLE (plan.md §3.5) ------------------------------------------------------

/// Target ATT MTU.
pub const ATT_MTU_TARGET: u16 = 247;
/// Minimum supported ATT MTU; below it the firmware sends smaller batches.
pub const ATT_MTU_MIN: u16 = 185;
/// ATT notification header size.
pub const ATT_HEADER_LEN: u16 = 3;

/// Shirotaru GATT service UUID `7a3c0001-5b10-4c9e-9a42-736869726f74`.
pub const SERVICE_UUID: u128 = 0x7a3c0001_5b10_4c9e_9a42_736869726f74;
/// `DeviceInfo` characteristic (read, notify).
pub const CHAR_DEVICE_INFO_UUID: u128 = 0x7a3c0002_5b10_4c9e_9a42_736869726f74;
/// `TelemetryStream` characteristic (notify).
pub const CHAR_TELEMETRY_UUID: u128 = 0x7a3c0003_5b10_4c9e_9a42_736869726f74;
/// `Control` characteristic (indicate).
pub const CHAR_CONTROL_UUID: u128 = 0x7a3c0004_5b10_4c9e_9a42_736869726f74;
/// `Ack` characteristic (write without response).
pub const CHAR_ACK_UUID: u128 = 0x7a3c0005_5b10_4c9e_9a42_736869726f74;
/// `Command` characteristic (write).
pub const CHAR_COMMAND_UUID: u128 = 0x7a3c0006_5b10_4c9e_9a42_736869726f74;
/// `Config` characteristic (read, notify).
pub const CHAR_CONFIG_UUID: u128 = 0x7a3c0007_5b10_4c9e_9a42_736869726f74;

/// BLE local name prefix; the stick ID is appended.
pub const DEVICE_NAME_PREFIX: &str = "shirotaru-";

// --- Policy ------------------------------------------------------------------

/// Default stillness timeout (idle and active) in seconds.
pub const TIMEOUT_DEFAULT_S: u16 = 60;
/// Smallest accepted stillness timeout in seconds.
pub const TIMEOUT_MIN_S: u16 = 10;
/// Largest accepted stillness timeout in seconds.
pub const TIMEOUT_MAX_S: u16 = 3600;
/// Button hold at power-on or wake that clears the BLE bond.
pub const BOND_RESET_HOLD_MS: u32 = 5000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lever_arm_is_88_cm() {
        assert_eq!(LEVER_ARM_MM, 880);
    }

    #[test]
    fn rotations_are_proper_permutations() {
        for m in [R_SB_RED, R_SB_BLUE] {
            let det = m[0][0] * m[1][1] * m[2][2];
            assert_eq!(det, 1);
        }
    }

    #[test]
    fn characteristic_uuids_follow_the_base() {
        let chars = [
            CHAR_DEVICE_INFO_UUID,
            CHAR_TELEMETRY_UUID,
            CHAR_CONTROL_UUID,
            CHAR_ACK_UUID,
            CHAR_COMMAND_UUID,
            CHAR_CONFIG_UUID,
        ];
        for (i, uuid) in chars.iter().enumerate() {
            assert_eq!(uuid - SERVICE_UUID, ((i + 1) as u128) << 96);
        }
    }

    #[test]
    fn frames_fit_both_transports() {
        const {
            assert!(MAX_FRAME_LEN <= (ATT_MTU_MIN - ATT_HEADER_LEN) as usize);
            assert!(MAX_FRAME_LEN <= ESPNOW_MAX_PAYLOAD);
        }
    }
}
