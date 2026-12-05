//! Build-time settings and the task schedule.

use core::fmt::Write;

use shirotaru_proto::{DEVICE_NAME_PREFIX, FirmwareVersion};

/// IMU FIFO poll interval.
pub const IMU_POLL_US: u64 = 50_000;
/// Magnetometer poll interval.
pub const MAG_POLL_US: u64 = 10_000;
/// Battery report interval.
pub const BATTERY_INTERVAL_US: u64 = 30_000_000;
/// ADC samples averaged per battery measurement.
pub const BATTERY_SAMPLES: usize = 16;
/// Sync beacon interval.
pub const BEACON_INTERVAL_US: u64 = 1_000_000;
/// Hardware watchdog timeout.
pub const WATCHDOG_TIMEOUT_MS: u64 = 5_000;
/// Longest wait for the `PowerNotice` indication.
pub const POWER_NOTICE_TIMEOUT_MS: u64 = 500;
/// Sleep beacons sent to the follower before the master sleeps.
pub const SLEEP_BEACONS: u8 = 5;
/// Timer wake of a follower without an INT1 line.
pub const FOLLOWER_TIMER_WAKE_US: u64 = 2_000_000;
/// How long a timer-woken follower listens for a beacon (they are 1 s apart).
pub const FOLLOWER_LISTEN_US: u64 = 1_200_000;
/// Default ESP-NOW Wi-Fi channel.
pub const DEFAULT_ESPNOW_CHANNEL: u8 = 1;

/// Watchdog heartbeat bits.
pub mod beat {
    /// IMU poll task.
    pub const IMU: u8 = 1 << 0;
    /// Magnetometer poll task.
    pub const MAG: u8 = 1 << 1;
    /// Buffer task.
    pub const TX: u8 = 1 << 2;
    /// All of them.
    pub const ALL: u8 = IMU | MAG | TX;
}

/// Parses a decimal `u8` at compile time.
pub const fn parse_u8(text: &str) -> Option<u8> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut value: u16 = 0;
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            return None;
        }
        value = value * 10 + (bytes[i] - b'0') as u16;
        if value > u8::MAX as u16 {
            return None;
        }
        i += 1;
    }
    Some(value as u8)
}

/// `SHIROTARU_STICK_ID`. Panics, which in a `const` fails the build.
pub const fn stick_id(value: &str) -> u8 {
    match parse_u8(value) {
        Some(id) => id,
        None => panic!("SHIROTARU_STICK_ID must be a number from 0 to 255"),
    }
}

/// `SHIROTARU_ESPNOW_CHANNEL`, default 1.
pub const fn espnow_channel(value: Option<&str>) -> u8 {
    match value {
        None => DEFAULT_ESPNOW_CHANNEL,
        Some(text) => match parse_u8(text) {
            Some(channel @ 1..=13) => channel,
            _ => panic!("SHIROTARU_ESPNOW_CHANNEL must be a Wi-Fi channel from 1 to 13"),
        },
    }
}

/// Version from the three `CARGO_PKG_VERSION_*` parts.
pub const fn version(major: &str, minor: &str, patch: &str) -> FirmwareVersion {
    match (parse_u8(major), parse_u8(minor), parse_u8(patch)) {
        (Some(major), Some(minor), Some(patch)) => FirmwareVersion {
            major,
            minor,
            patch,
        },
        _ => panic!("each version part must be a number from 0 to 255"),
    }
}

/// BLE local name, `shirotaru-<id>`.
pub fn device_name(stick_id: u8) -> heapless::String<16> {
    let mut name = heapless::String::new();
    // "shirotaru-255" is 13 bytes.
    let _ = write!(name, "{DEVICE_NAME_PREFIX}{stick_id}");
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numbers() {
        assert_eq!(parse_u8("0"), Some(0));
        assert_eq!(parse_u8("255"), Some(255));
        for bad in ["", "256", "-1", "7a", "99999"] {
            assert_eq!(parse_u8(bad), None, "{bad}");
        }
        assert_eq!(stick_id("7"), 7);
        assert_eq!(espnow_channel(None), 1);
        assert_eq!(espnow_channel(Some("11")), 11);
        let v = version("1", "2", "3");
        assert_eq!((v.major, v.minor, v.patch), (1, 2, 3));
    }

    #[test]
    #[should_panic(expected = "STICK_ID")]
    fn bad_stick_id_panics() {
        stick_id("x");
    }

    #[test]
    #[should_panic(expected = "channel")]
    fn bad_channel_panics() {
        espnow_channel(Some("14"));
    }

    #[test]
    #[should_panic(expected = "version")]
    fn bad_version_panics() {
        version("1", "2", "x");
    }

    #[test]
    fn names_the_stick() {
        assert_eq!(device_name(7).as_str(), "shirotaru-7");
        assert_eq!(device_name(255).len(), 13);
    }
}
