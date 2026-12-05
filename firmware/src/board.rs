//! All pin assignments and the sensor bus layout. Task code never names a pin.
//!
//! | Signal            | GPIO | Notes                                        |
//! |-------------------|------|----------------------------------------------|
//! | I²C SDA           | 6    |                                              |
//! | I²C SCL           | 7    |                                              |
//! | Switch `RESET`    | 10   | `single` only, active low                    |
//! | Button            | 3    | to ground, internal pull-up, deep-sleep wake |
//! | Battery divider   | 1    | ADC1, 100 kΩ / 100 kΩ                        |
//! | Follower IMU INT1 | 4    | `paired` follower, deep-sleep wake           |
//!
//! The deep-sleep wake pins must be in GPIO0–5.

use esp_hal::peripherals;
use shirotaru_proto::End;
#[cfg(feature = "gateway")]
use shirotaru_proto::Topology;

/// I²C data.
pub const SDA: u8 = 6;
/// I²C clock.
pub const SCL: u8 = 7;

/// I²C SDA pin.
pub type SdaPin = peripherals::GPIO6<'static>;
/// I²C SCL pin.
pub type SclPin = peripherals::GPIO7<'static>;
/// Switch reset pin.
pub type SwitchResetPin = peripherals::GPIO10<'static>;
/// Button pin.
#[cfg(feature = "gateway")]
pub type ButtonPin = peripherals::GPIO3<'static>;
/// Battery divider pin.
#[cfg(feature = "gateway")]
pub type BatteryPin = peripherals::GPIO1<'static>;
/// Follower motion interrupt pin.
#[cfg(feature = "topology-paired-follower")]
pub type Int1Pin = peripherals::GPIO4<'static>;

/// I²C bus clock. Fall back to 100 kHz if long cables cause errors.
pub const I2C_KHZ: u32 = 400;

/// TCA9543A / PCA9543A address, `single` only.
pub const SWITCH_ADDRESS: Option<u8> = if cfg!(feature = "topology-single") {
    Some(0x70)
} else {
    None
};
/// The sensor pairs on this board: end and switch channel (ignored without a
/// switch).
#[cfg(feature = "topology-single")]
pub const ENDS: &[(End, u8)] = &[(End::Red, 0), (End::Blue, 1)];
/// The sensor pairs on this board.
#[cfg(feature = "topology-paired-master")]
pub const ENDS: &[(End, u8)] = &[(End::Red, 0)];
/// The sensor pairs on this board.
#[cfg(feature = "topology-paired-follower")]
pub const ENDS: &[(End, u8)] = &[(End::Blue, 0)];

/// The battery divider is fitted.
#[cfg(feature = "gateway")]
pub const BATTERY_FITTED: bool = true;
/// The follower's INT1 line is wired.
#[cfg(feature = "topology-paired-follower")]
pub const INT1_FITTED: bool = true;

/// Flash offset of the settings log: the `nvs` entry in `partitions.csv`.
#[cfg(feature = "gateway")]
pub const STORAGE_OFFSET: u32 = 0x9000;

/// Built topology.
#[cfg(feature = "gateway")]
pub const TOPOLOGY: Topology = if cfg!(feature = "topology-single") {
    Topology::Single
} else {
    Topology::Paired
};
