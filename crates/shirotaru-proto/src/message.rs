//! Message types (plan.md §3).
//!
//! The order of variants and fields is the wire format. Only append: new
//! fields go at the end of a struct, new variants at the end of an enum.

use heapless::Vec;
use serde::{Deserialize, Serialize};

use crate::consts::{IMU_SAMPLES_MAX, MAG_SAMPLES_MAX};

/// Raw IMU sample, `[gx, gy, gz, ax, ay, az]`.
pub type ImuSample = [i16; 6];
/// Raw magnetometer sample, `[mx, my, mz]`.
pub type MagSample = [i16; 3];
/// Sample vector of an [`ImuPacket`].
pub type ImuSamples = Vec<ImuSample, IMU_SAMPLES_MAX>;
/// Sample vector of a [`MagPacket`].
pub type MagSamples = Vec<MagSample, MAG_SAMPLES_MAX>;

/// Which end of the stick data belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum End {
    /// Red end: points at shomen in the floor-zero pose; the paired master.
    Red,
    /// Blue end: points at the user; the paired follower.
    Blue,
}

impl End {
    /// Both ends, red first. Matches [`End::index`].
    pub const ALL: [End; 2] = [End::Red, End::Blue];

    /// Index into per-end arrays: red 0, blue 1.
    pub const fn index(self) -> usize {
        match self {
            End::Red => 0,
            End::Blue => 1,
        }
    }

    /// Friendly name shown to users (decision Q8).
    pub const fn friendly_name(self) -> &'static str {
        match self {
            End::Red => "Red end",
            End::Blue => "Blue end",
        }
    }
}

/// Build-time topology of the stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Topology {
    /// One ESP32-C3 reads both ends.
    Single,
    /// One ESP32-C3 per end.
    Paired,
}

/// Semantic firmware version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirmwareVersion {
    /// Major part.
    pub major: u8,
    /// Minor part.
    pub minor: u8,
    /// Patch part.
    pub patch: u8,
}

/// Optional pins that are fitted (plan.md §1.1.2).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FittedPins {
    /// Battery voltage divider on an ADC1 pin.
    pub battery_sense: bool,
    /// Follower IMU INT1 wake line.
    pub follower_wake: bool,
}

/// Magnetometer chip found on one end.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MagPart {
    /// No device answered.
    #[default]
    None,
    /// QMC5883L at 0x0D.
    Qmc5883l,
    /// HMC5883L at 0x1E.
    Hmc5883l,
    /// A device answered but is not a supported chip.
    Unsupported,
}

/// Magnetometer description, enough to convert raw counts to µT.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MagInfo {
    /// Detected chip.
    pub part: MagPart,
    /// Output data rate in Hz, 0 without a chip.
    pub odr_hz: u8,
    /// Full-scale range in milligauss.
    pub range_mg: u16,
    /// Sensitivity in LSB per gauss.
    pub lsb_per_gauss: u16,
}

/// The follower board as seen by the master (`paired`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowerDetails {
    /// Follower MAC address.
    pub mac: [u8; 6],
    /// Follower firmware version.
    pub fw_version: FirmwareVersion,
}

/// Gateway description, sent on connect and when the follower joins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// Wire major version.
    pub proto_major: u8,
    /// Wire minor version.
    pub proto_minor: u8,
    /// Gateway firmware version.
    pub fw_version: FirmwareVersion,
    /// Increments on every boot and wake.
    pub boot_id: u32,
    /// Build-time topology.
    pub topology: Topology,
    /// Fitted optional pins.
    pub pins: FittedPins,
    /// Build-time stick ID.
    pub stick_id: u8,
    /// Gateway MAC address.
    pub gateway_mac: [u8; 6],
    /// Follower board, when `paired` and seen.
    pub follower: Option<FollowerDetails>,
    /// IMU `WHO_AM_I` per end (red, blue); 0 when not detected.
    pub imu_who_am_i: [u8; 2],
    /// Magnetometer per end (red, blue).
    pub mag: [MagInfo; 2],
    /// IMU output data rate in Hz.
    pub imu_odr_hz: u16,
    /// Accelerometer full scale in g.
    pub accel_range_g: u8,
    /// Gyroscope full scale in dps.
    pub gyro_range_dps: u16,
    /// An I²C switch is fitted.
    pub i2c_switch: bool,
    /// Ring buffer capacity per end in bytes.
    pub ring_capacity_bytes: u32,
    /// No bond is stored, so a new phone may pair.
    pub pairing_open: bool,
}

/// Quality of the follower's clock synchronisation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncQuality {
    /// Synchronised (always the case in `single`).
    #[default]
    Ok,
    /// Beacons missing for more than 5 s.
    Degraded,
}

/// Bits of [`ImuPacket::clipping`], one per channel in sample order.
pub mod clip {
    /// Gyroscope X reached full scale.
    pub const GX: u8 = 1 << 0;
    /// Gyroscope Y reached full scale.
    pub const GY: u8 = 1 << 1;
    /// Gyroscope Z reached full scale.
    pub const GZ: u8 = 1 << 2;
    /// Accelerometer X reached full scale.
    pub const AX: u8 = 1 << 3;
    /// Accelerometer Y reached full scale.
    pub const AY: u8 = 1 << 4;
    /// Accelerometer Z reached full scale.
    pub const AZ: u8 = 1 << 5;
}

/// Bits of [`MagPacket::status`].
pub mod mag_status {
    /// At least one sample overflowed the measurement range.
    pub const OVERFLOW: u8 = 1 << 0;
    /// At least one sample was skipped before or inside the packet.
    pub const SKIPPED: u8 = 1 << 1;
}

/// A burst of raw IMU samples from one end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImuPacket {
    /// Source end.
    pub end: End,
    /// Build-time stick ID; the master ignores other sticks.
    pub stick_id: u8,
    /// Per-end sequence number shared with [`MagPacket`].
    pub seq: u32,
    /// Time of the first sample in gateway microseconds.
    pub t_us: u64,
    /// Estimated output data rate × 100.
    pub odr_hz_x100: u16,
    /// Clock synchronisation quality.
    pub sync: SyncQuality,
    /// Full-scale clipping bitmask, see [`clip`].
    pub clipping: u8,
    /// Raw samples, at most 12.
    #[serde(with = "crate::samples")]
    pub samples: ImuSamples,
}

/// A burst of raw magnetometer samples from one end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MagPacket {
    /// Source end.
    pub end: End,
    /// Build-time stick ID; the master ignores other sticks.
    pub stick_id: u8,
    /// Per-end sequence number shared with [`ImuPacket`].
    pub seq: u32,
    /// Time of the first sample in gateway microseconds.
    pub t_us: u64,
    /// Estimated output data rate × 100.
    pub odr_hz_x100: u16,
    /// Status bitmask, see [`mag_status`].
    pub status: u8,
    /// Raw samples, at most 8.
    #[serde(with = "crate::samples")]
    pub samples: MagSamples,
}

/// Debounced button edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ButtonKind {
    /// The button went down.
    PressStart,
    /// The button came up.
    PressEnd,
}

/// Button event; click and long press are derived by the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonEvent {
    /// Edge.
    pub kind: ButtonKind,
    /// Edge time in gateway microseconds.
    pub t_us: u64,
    /// Event counter, starts at 0 on boot.
    pub seq: u32,
}

/// Battery measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatteryReading {
    /// Cell voltage in millivolts.
    pub millivolts: u16,
    /// Estimated state of charge, 0–100.
    pub soc_pct: u8,
}

/// Battery state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Battery {
    /// `None` when the battery pin is not fitted or unreadable.
    pub reading: Option<BatteryReading>,
    /// `None` when the hardware cannot tell.
    pub charging: Option<bool>,
}

/// Per-end error counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndDiagnostics {
    /// IMU I²C bus errors.
    pub imu_bus_errors: u32,
    /// Magnetometer I²C bus errors.
    pub mag_bus_errors: u32,
    /// Magnetometer samples skipped.
    pub mag_skipped: u32,
    /// Magnetometer overflows.
    pub mag_overflow: u32,
    /// IMU FIFO overruns and realignments.
    pub fifo_overruns: u32,
}

/// Follower synchronisation statistics (`paired`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncDiagnostics {
    /// Residual of the latest beacon against the clock fit.
    pub residual_us: i32,
    /// Beacons missed since boot.
    pub missed_beacons: u32,
}

/// Health counters, sent every 5 s.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostics {
    /// Counters per end (red, blue).
    pub per_end: [EndDiagnostics; 2],
    /// Packets lost to ring-buffer or queue overflow.
    pub dropped_packets: u32,
    /// Highest ring-buffer fill level in percent.
    pub ring_high_water_pct: u8,
    /// Frames dropped because they failed to decode.
    pub bad_frames: u32,
    /// Synchronisation statistics, `paired` only.
    pub sync: Option<SyncDiagnostics>,
}

/// Master clock broadcast (`paired`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncBeacon {
    /// Build-time stick ID.
    pub stick_id: u8,
    /// Master time at transmission in microseconds.
    pub t_us: u64,
    /// Beacon counter, starts at 0 on master boot.
    pub counter: u32,
    /// The follower must enter deep sleep.
    pub sleep: bool,
    /// IMU samples per packet the follower must use.
    pub imu_batch: u8,
    /// Packet duration in milliseconds for magnetometer batches.
    pub packet_ms: u16,
}

/// Follower description (`paired`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FollowerInfo {
    /// Build-time stick ID.
    pub stick_id: u8,
    /// Follower MAC address.
    pub mac: [u8; 6],
    /// Follower firmware version.
    pub fw_version: FirmwareVersion,
    /// Blue IMU `WHO_AM_I`.
    pub imu_who_am_i: u8,
    /// INT1 wake line fitted.
    pub wake_pin_fitted: bool,
    /// Blue magnetometer.
    pub mag: MagInfo,
}

/// Cumulative acknowledgement from the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ack {
    /// Owner nonce from `Claim`.
    pub nonce: u32,
    /// Boot the sequence numbers belong to.
    pub boot_id: u32,
    /// Highest contiguous red `seq` received, if any.
    pub red: Option<u32>,
    /// Highest contiguous blue `seq` received, if any.
    pub blue: Option<u32>,
}

/// Which app claims the stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientKind {
    /// The training app.
    Trainer,
    /// The game.
    Game,
}

/// Owner-reported activity; selects the stillness timeout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Activity {
    /// Nothing is being recorded or played.
    #[default]
    Idle,
    /// Recording or a game round in progress.
    Active,
}

/// Packet duration profile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamProfile {
    /// ≈100 ms packets.
    #[default]
    Standard,
    /// ≈50 ms packets.
    LowLatency,
}

/// Command written by the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Take ownership of an unowned stick.
    Claim {
        /// Which app.
        client: ClientKind,
        /// Random value that authorises later commands.
        nonce: u32,
    },
    /// Give up ownership.
    Release {
        /// Owner nonce.
        nonce: u32,
    },
    /// Change both stillness timeouts.
    SetTimeouts {
        /// Owner nonce.
        nonce: u32,
        /// Idle timeout in seconds.
        idle_s: u16,
        /// Active timeout in seconds.
        active_s: u16,
    },
    /// Report what the owner is doing.
    SetActivity {
        /// Owner nonce.
        nonce: u32,
        /// Current activity.
        activity: Activity,
    },
    /// Choose the packet duration.
    SetStreamProfile {
        /// Owner nonce.
        nonce: u32,
        /// Profile to use.
        profile: StreamProfile,
    },
}

/// Current owner.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Owner {
    /// Unowned.
    #[default]
    None,
    /// Owned by the training app.
    Trainer,
    /// Owned by the game.
    Game,
}

/// Result of the last command.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandResult {
    /// Applied.
    #[default]
    Ok,
    /// The nonce is not the owner's.
    NotOwner,
    /// The stick is already owned.
    Busy,
    /// A value is outside the accepted range.
    OutOfRange,
}

/// Applied configuration, read after `Claim` and notified on change.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigReport {
    /// Current owner.
    pub owner: Owner,
    /// Applied idle timeout in seconds.
    pub idle_timeout_s: u16,
    /// Applied active timeout in seconds.
    pub active_timeout_s: u16,
    /// Current activity.
    pub activity: Activity,
    /// Current stream profile.
    pub profile: StreamProfile,
    /// Result of the last command.
    pub last_result: CommandResult,
}

/// Why the stick is going to sleep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerReason {
    /// The stillness timeout elapsed.
    NoMotion,
}

/// Sent just before deep sleep.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerNotice {
    /// Reason.
    pub reason: PowerReason,
}

/// Sequence numbers that can no longer be delivered, inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gap {
    /// Affected end.
    pub end: End,
    /// First lost `seq`.
    pub start_seq: u32,
    /// Last lost `seq`.
    pub end_seq: u32,
}

/// Every message that can travel in a frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Message {
    /// Gateway description.
    DeviceInfo(DeviceInfo),
    /// IMU samples.
    ImuPacket(ImuPacket),
    /// Magnetometer samples.
    MagPacket(MagPacket),
    /// Button edge.
    ButtonEvent(ButtonEvent),
    /// Battery state.
    Battery(Battery),
    /// Health counters.
    Diagnostics(Diagnostics),
    /// Master clock broadcast.
    SyncBeacon(SyncBeacon),
    /// Follower description.
    FollowerInfo(FollowerInfo),
    /// Cumulative acknowledgement.
    Ack(Ack),
    /// App command.
    Command(Command),
    /// Applied configuration.
    ConfigReport(ConfigReport),
    /// Sleep notice.
    PowerNotice(PowerNotice),
    /// Lost data.
    Gap(Gap),
}

impl Message {
    /// Number of variants known to this version.
    pub const VARIANTS: u32 = 13;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_helpers() {
        assert_eq!(End::ALL.map(End::index), [0, 1]);
        assert_eq!(End::Red.friendly_name(), "Red end");
        assert_eq!(End::Blue.friendly_name(), "Blue end");
    }
}
