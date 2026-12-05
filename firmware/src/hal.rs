//! The traits between the portable code and the hardware (plan.md §9).

use shirotaru_proto::{ImuSample, MagInfo, MagSample};

/// Monotonic microseconds since boot.
pub trait Clock {
    /// Now.
    fn now_us(&self) -> u64;
}

/// Recovery of a stuck I²C bus segment.
pub trait BusRecover {
    /// 9-clock SCL bus clear, plus a switch reset when one is fitted.
    async fn recover(&mut self);
}

/// The raw controller under the switch wrapper.
pub trait BusControl {
    /// Clocks SCL nine times and issues a STOP.
    async fn clear_bus(&mut self);
    /// Pulses the switch `RESET` pin, if fitted.
    async fn reset_switch(&mut self);
}

/// IMU variant, from `WHO_AM_I`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImuChip {
    /// LSM6DS3, `0x69`.
    Lsm6ds3,
    /// LSM6DS3TR-C, `0x6A`.
    Lsm6ds3trC,
}

impl ImuChip {
    /// The `WHO_AM_I` value.
    pub const fn who_am_i(self) -> u8 {
        match self {
            ImuChip::Lsm6ds3 => 0x69,
            ImuChip::Lsm6ds3trC => 0x6A,
        }
    }
}

/// Result of one FIFO read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Drain {
    /// Samples written to the output.
    pub count: usize,
    /// Complete samples still waiting in the FIFO.
    pub remaining: u16,
    /// Data was lost (overrun or realignment) before these samples.
    pub overrun: bool,
}

/// An IMU with a FIFO.
pub trait ImuRead {
    /// Driver error.
    type Error;
    /// Identifies and configures the chip for 104 Hz FIFO sampling.
    async fn init(&mut self) -> Result<ImuChip, Self::Error>;
    /// Reads up to `out.len()` samples from the FIFO.
    async fn drain(&mut self, out: &mut [ImuSample]) -> Result<Drain, Self::Error>;
    /// Powers the sensor down.
    async fn power_down(&mut self) -> Result<(), Self::Error>;
    /// Leaves only low-power motion detection on INT1 running.
    async fn arm_wake(&mut self) -> Result<(), Self::Error>;
    /// Recovers the bus after a failed transfer.
    async fn recover(&mut self);
}

/// One new magnetometer measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MagReading {
    /// Raw `[x, y, z]` in chip axes.
    pub raw: MagSample,
    /// The measurement exceeded the range.
    pub overflow: bool,
    /// The chip reports that a sample was missed.
    pub skipped: bool,
}

/// A magnetometer without FIFO.
pub trait MagRead {
    /// Driver error.
    type Error;
    /// Probes for a supported chip.
    async fn detect(&mut self) -> MagInfo;
    /// Starts continuous measurement. Does nothing without a supported chip.
    async fn init(&mut self) -> Result<(), Self::Error>;
    /// Returns a measurement if a new one is ready.
    async fn poll(&mut self) -> Result<Option<MagReading>, Self::Error>;
    /// Stops measuring.
    async fn standby(&mut self) -> Result<(), Self::Error>;
    /// Recovers the bus after a failed transfer.
    async fn recover(&mut self);
}

/// Connectionless board-to-board radio (ESP-NOW).
pub trait RadioSend {
    /// Sends one frame; `true` when the peer's MAC layer acknowledged it.
    async fn send(&mut self, peer: [u8; 6], frame: &[u8]) -> bool;
}

/// The connected BLE central.
pub trait BleLink {
    /// Sends one telemetry notification; `false` if the link failed.
    async fn notify(&mut self, frame: &[u8]) -> bool;
}
