//! The gateway: everything between the sensor batches and the BLE link
//! (`single`, and the master in `paired`).
//!
//! It owns the ring buffers, ownership and acknowledgement handling, the
//! stillness timer, the follower data and the message encoding. It does no I/O.

use heapless::Deque;
use shirotaru_fw_logic::US_PER_S;
use shirotaru_fw_logic::battery::BatteryEstimator;
use shirotaru_fw_logic::control::{BatchSizes, Control, batch_sizes};
use shirotaru_fw_logic::follower::{Admit, FollowerBridge};
use shirotaru_fw_logic::packetizer::{ImuBatch, MagBatch};
use shirotaru_fw_logic::power::StillDetector;
use shirotaru_fw_logic::store::Settings;
use shirotaru_fw_logic::txqueue::{Outgoing, TxQueue};
use shirotaru_proto::{
    ACCEL_RANGE_G, ATT_HEADER_LEN, ATT_MTU_MIN, Ack, Battery, ButtonEvent, Command, ConfigReport,
    DeviceInfo, Diagnostics, End, EndDiagnostics, FirmwareVersion, FittedPins, FollowerDetails,
    FrameError, GYRO_RANGE_DPS, Gap, IMU_ODR_HZ, ImuPacket, MAX_FRAME_LEN, MagInfo, MagPacket,
    Message, PROTO_MAJOR, PROTO_MINOR, PowerNotice, PowerReason, SyncBeacon, SyncDiagnostics,
    SyncQuality, Topology, decode, encode,
};

/// Interval of `Diagnostics`.
pub const DIAGNOSTICS_INTERVAL_US: u64 = 5 * US_PER_S;
/// Without acknowledgement progress for this long, unacknowledged data is sent
/// again.
pub const RETRANSMIT_AFTER_US: u64 = 5 * US_PER_S;
/// Below this ATT MTU no telemetry is sent.
pub const MIN_STREAM_MTU: u16 = 100;
/// Button events kept while no app is listening.
const EVENT_BACKLOG: usize = 16;
const DEFAULT_ATT_MTU: u16 = 23;

/// A buffer large enough for any frame.
pub type FrameBuf = [u8; MAX_FRAME_LEN];

/// Encodes a message that is known to fit a [`FrameBuf`].
fn frame(message: &Message, out: &mut FrameBuf) -> usize {
    // Every message type fits MAX_FRAME_LEN; `shirotaru-proto` tests that.
    encode(message, out).unwrap_or(0)
}

/// Facts about this board that do not change after boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GatewayConfig {
    /// Build-time topology.
    pub topology: Topology,
    /// Build-time stick ID.
    pub stick_id: u8,
    /// This board's MAC address.
    pub mac: [u8; 6],
    /// Firmware version.
    pub fw_version: FirmwareVersion,
    /// The battery divider is fitted.
    pub battery_sense: bool,
    /// The I²C switch is fitted.
    pub i2c_switch: bool,
}

const UNSET_CONFIG: GatewayConfig = GatewayConfig {
    topology: Topology::Single,
    stick_id: 0,
    mac: [0; 6],
    fw_version: FirmwareVersion {
        major: 0,
        minor: 0,
        patch: 0,
    },
    battery_sense: false,
    i2c_switch: false,
};

/// Result of a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandReply {
    /// New value of the `Config` characteristic.
    pub report: ConfigReport,
    /// The timeouts must be written to flash.
    pub persist: bool,
}

#[derive(Debug, Clone, Copy)]
struct Link {
    subscribed: bool,
    mtu: Option<u16>,
}

const NO_LINK: Link = Link {
    subscribed: false,
    mtu: None,
};

#[derive(Debug, Clone, Copy, Default)]
struct Paired {
    follower: Option<FollowerDetails>,
    wake_pin: bool,
    sync: Option<SyncDiagnostics>,
    dropped: u32,
    beacon_counter: u32,
}

/// Messages waiting to go out ahead of sample data.
#[derive(Debug, Clone, Copy, Default)]
struct Due {
    battery: bool,
    diagnostics: bool,
}

/// Where the last item returned by `next_outgoing` came from.
#[derive(Debug, Clone, Copy)]
enum InFlight {
    Event(ButtonEvent),
    Battery,
    Diagnostics,
    Queue,
}

/// Gateway state with `N` bytes of ring buffer per end.
pub struct GatewayCore<const N: usize> {
    config: GatewayConfig,
    boot_id: u32,
    control: Control,
    still: StillDetector,
    queues: [TxQueue<N>; 2],
    events: Deque<ButtonEvent, EVENT_BACKLOG>,
    battery: Battery,
    battery_estimator: BatteryEstimator,
    imu_who: [u8; 2],
    mag: [MagInfo; 2],
    counters: [EndDiagnostics; 2],
    bridge: FollowerBridge,
    paired: Paired,
    link: Link,
    due: Due,
    in_flight: Option<InFlight>,
    next_end: usize,
    next_diagnostics_us: u64,
    last_progress_us: u64,
    bad_frames: u32,
    dropped_other: u32,
    pairing_open: bool,
    info_changed: bool,
}

impl<const N: usize> Default for GatewayCore<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> GatewayCore<N> {
    /// An unconfigured core. `const` so that the large buffers can live in a
    /// `static`; call [`Self::start`] before use.
    pub const fn new() -> Self {
        Self {
            config: UNSET_CONFIG,
            boot_id: 0,
            control: Control::new(),
            still: StillDetector::new(0),
            queues: [TxQueue::new(), TxQueue::new()],
            events: Deque::new(),
            battery: Battery {
                reading: None,
                charging: None,
            },
            battery_estimator: BatteryEstimator::new(),
            imu_who: [0; 2],
            mag: [MagInfo {
                part: shirotaru_proto::MagPart::None,
                odr_hz: 0,
                range_mg: 0,
                lsb_per_gauss: 0,
            }; 2],
            counters: [EndDiagnostics {
                imu_bus_errors: 0,
                mag_bus_errors: 0,
                mag_skipped: 0,
                mag_overflow: 0,
                fifo_overruns: 0,
            }; 2],
            bridge: FollowerBridge::new(),
            paired: Paired {
                follower: None,
                wake_pin: false,
                sync: None,
                dropped: 0,
                beacon_counter: 0,
            },
            link: NO_LINK,
            due: Due {
                battery: false,
                diagnostics: false,
            },
            in_flight: None,
            next_end: 0,
            next_diagnostics_us: 0,
            last_progress_us: 0,
            bad_frames: 0,
            dropped_other: 0,
            pairing_open: false,
            info_changed: false,
        }
    }

    /// Applies the board facts and the persisted settings.
    pub fn start(&mut self, config: GatewayConfig, settings: &Settings, now_us: u64) {
        self.config = config;
        self.boot_id = settings.boot_id;
        self.control
            .load_timeouts(settings.idle_timeout_s, settings.active_timeout_s);
        self.pairing_open = settings.bond.is_none();
        self.still = StillDetector::new(now_us);
        self.next_diagnostics_us = now_us + DIAGNOSTICS_INTERVAL_US;
        self.info_changed = true;
    }

    /// This boot's ID.
    pub const fn boot_id(&self) -> u32 {
        self.boot_id
    }

    /// Idle and active timeouts to persist.
    pub const fn timeouts(&self) -> (u16, u16) {
        self.control.timeouts()
    }

    /// Records whether a new phone may pair.
    pub fn set_pairing_open(&mut self, open: bool) {
        self.info_changed |= self.pairing_open != open;
        self.pairing_open = open;
    }

    // --- Sensor input --------------------------------------------------------

    /// Records the IMU found at `end` (0 = none).
    pub fn set_imu(&mut self, end: End, who_am_i: u8) {
        let slot = &mut self.imu_who[end.index()];
        self.info_changed |= *slot != who_am_i;
        *slot = who_am_i;
    }

    /// Records the magnetometer found at `end`.
    pub fn set_mag(&mut self, end: End, info: MagInfo) {
        let slot = &mut self.mag[end.index()];
        self.info_changed |= *slot != info;
        *slot = info;
    }

    /// IMU bus error and FIFO overrun counters of `end`.
    pub fn set_imu_counters(&mut self, end: End, bus_errors: u32, fifo_overruns: u32) {
        let c = &mut self.counters[end.index()];
        c.imu_bus_errors = bus_errors;
        c.fifo_overruns = fifo_overruns;
    }

    /// Magnetometer counters of `end`.
    pub fn set_mag_counters(&mut self, end: End, bus_errors: u32, skipped: u32, overflow: u32) {
        let c = &mut self.counters[end.index()];
        c.mag_bus_errors = bus_errors;
        c.mag_skipped = skipped;
        c.mag_overflow = overflow;
    }

    /// Counts a batch that was lost before reaching the buffer.
    pub fn count_dropped(&mut self, count: u32) {
        self.dropped_other = self.dropped_other.saturating_add(count);
    }

    fn store(&mut self, end: End, message: &Message) {
        let mut buf = [0u8; MAX_FRAME_LEN];
        let len = frame(message, &mut buf);
        if self.queues[end.index()].push(&buf[..len]).is_err() {
            self.dropped_other = self.dropped_other.saturating_add(1);
        }
    }

    /// Buffers a local IMU batch.
    pub fn imu(&mut self, batch: &ImuBatch, now_us: u64) {
        self.still.samples(&batch.samples, now_us);
        let message = Message::ImuPacket(ImuPacket {
            end: batch.end,
            stick_id: self.config.stick_id,
            seq: self.queues[batch.end.index()].next_seq(),
            t_us: batch.t_us,
            odr_hz_x100: batch.odr_hz_x100,
            sync: SyncQuality::Ok,
            clipping: batch.clipping,
            samples: batch.samples.clone(),
        });
        self.store(batch.end, &message);
    }

    /// Buffers a local magnetometer batch.
    pub fn mag(&mut self, batch: &MagBatch) {
        let message = Message::MagPacket(MagPacket {
            end: batch.end,
            stick_id: self.config.stick_id,
            seq: self.queues[batch.end.index()].next_seq(),
            t_us: batch.t_us,
            odr_hz_x100: batch.odr_hz_x100,
            status: batch.status,
            samples: batch.samples.clone(),
        });
        self.store(batch.end, &message);
    }

    /// Queues a button event; the oldest is dropped when the backlog is full.
    pub fn button(&mut self, event: ButtonEvent, now_us: u64) {
        self.still.motion(now_us);
        if self.events.is_full() {
            self.events.pop_front();
            self.count_dropped(1);
        }
        let _ = self.events.push_back(event);
    }

    /// Stores a cell voltage (`None` when the pin is not fitted).
    pub fn battery(&mut self, cell_mv: Option<u16>) {
        self.battery.reading = cell_mv.and_then(|mv| self.battery_estimator.update(mv));
        self.due.battery = true;
    }

    // --- Link ----------------------------------------------------------------

    /// A central connected.
    pub fn connect(&mut self, now_us: u64) {
        self.control.connect(now_us);
        self.link = NO_LINK;
    }

    /// The negotiated ATT MTU.
    pub fn set_mtu(&mut self, mtu: u16) {
        self.link.mtu = Some(mtu);
    }

    /// The central subscribed to or left the telemetry characteristic.
    pub fn set_subscribed(&mut self, subscribed: bool, now_us: u64) {
        if subscribed && !self.link.subscribed {
            self.due = Due {
                battery: true,
                diagnostics: true,
            };
            self.last_progress_us = now_us;
        }
        self.link.subscribed = subscribed;
    }

    /// The central disconnected: replay everything unacknowledged next time.
    pub fn disconnect(&mut self) {
        self.control.disconnect();
        self.link = NO_LINK;
        self.in_flight = None;
        for queue in &mut self.queues {
            queue.rewind();
        }
    }

    /// Applies a command from the app.
    pub fn command(&mut self, command: Command, now_us: u64) -> CommandReply {
        let outcome = self.control.handle(command, now_us);
        if outcome.released {
            // The app is done with this data.
            for queue in &mut self.queues {
                queue.discard();
            }
            self.events.clear();
        }
        CommandReply {
            report: self.control.report(),
            persist: outcome.persist,
        }
    }

    /// Applies a cumulative acknowledgement from the owner.
    pub fn ack(&mut self, ack: &Ack, now_us: u64) {
        if !self.control.accepts_ack(ack, self.boot_id) {
            return;
        }
        let mut progressed = false;
        for (queue, acked) in self.queues.iter_mut().zip([ack.red, ack.blue]) {
            if let Some(seq) = acked {
                progressed |= queue.ack(seq);
            }
        }
        if progressed {
            self.control.progress(now_us);
            self.last_progress_us = now_us;
        }
    }

    /// Handles an `Ack` characteristic write.
    pub fn ack_write(&mut self, data: &[u8], now_us: u64) {
        match decode(data) {
            Ok((_, Message::Ack(ack))) => self.ack(&ack, now_us),
            Err(FrameError::UnknownMessage) => {}
            _ => self.bad_frames = self.bad_frames.saturating_add(1),
        }
    }

    /// Handles a `Command` characteristic write; `None` for a bad frame.
    pub fn command_write(&mut self, data: &[u8], now_us: u64) -> Option<CommandReply> {
        if let Ok((_, Message::Command(command))) = decode(data) {
            Some(self.command(command, now_us))
        } else {
            self.bad_frames = self.bad_frames.saturating_add(1);
            None
        }
    }

    /// Packet sizes for the local sensors and the follower.
    pub fn batch_sizes(&self) -> BatchSizes {
        let small_mtu = self.link.mtu.is_some_and(|mtu| mtu < ATT_MTU_MIN);
        batch_sizes(self.control.profile(), small_mtu)
    }

    /// `true` while telemetry may be sent: an owner has subscribed.
    pub fn is_streaming(&self) -> bool {
        self.link.subscribed
            && self.control.is_owned()
            && self.link.mtu.unwrap_or(DEFAULT_ATT_MTU) >= MIN_STREAM_MTU
    }

    /// Copies the next telemetry frame into `out` and returns its length.
    /// Report a failed notification with [`Self::send_failed`].
    pub fn next_outgoing(&mut self, out: &mut FrameBuf) -> Option<usize> {
        self.in_flight = None;
        if !self.is_streaming() {
            return None;
        }
        if let Some(event) = self.events.pop_front() {
            self.in_flight = Some(InFlight::Event(event));
            return Some(frame(&Message::ButtonEvent(event), out));
        }
        if self.due.battery {
            self.due.battery = false;
            self.in_flight = Some(InFlight::Battery);
            return Some(frame(&Message::Battery(self.battery), out));
        }
        if self.due.diagnostics {
            self.due.diagnostics = false;
            self.in_flight = Some(InFlight::Diagnostics);
            let diagnostics = self.diagnostics();
            return Some(frame(&Message::Diagnostics(diagnostics), out));
        }
        let mtu = self.link.mtu.unwrap_or(DEFAULT_ATT_MTU);
        let max_len = usize::from(mtu.saturating_sub(ATT_HEADER_LEN));
        for offset in 0..2 {
            let index = (self.next_end + offset) % 2;
            let Some(item) = self.queues[index].next_outgoing(out, max_len) else {
                continue;
            };
            self.queues[index].mark_sent(item);
            self.next_end = (index + 1) % 2;
            self.in_flight = Some(InFlight::Queue);
            return Some(match item {
                Outgoing::Frame { len, .. } => len,
                Outgoing::Gap(range) => frame(
                    &Message::Gap(Gap {
                        end: End::ALL[index],
                        start_seq: range.start,
                        end_seq: range.end,
                    }),
                    out,
                ),
            });
        }
        None
    }

    /// The notification of the last frame failed: send it again later.
    pub fn send_failed(&mut self) {
        match self.in_flight.take() {
            Some(InFlight::Event(event)) => {
                let _ = self.events.push_front(event);
            }
            Some(InFlight::Battery) => self.due.battery = true,
            Some(InFlight::Diagnostics) => self.due.diagnostics = true,
            Some(InFlight::Queue) => {
                for queue in &mut self.queues {
                    queue.rewind();
                }
            }
            None => {}
        }
    }

    // --- Time ----------------------------------------------------------------

    /// Periodic work. Returns `true` when the stick must go to sleep.
    pub fn tick(&mut self, now_us: u64) -> bool {
        self.control.expire(now_us);
        if now_us >= self.next_diagnostics_us {
            self.next_diagnostics_us = now_us + DIAGNOSTICS_INTERVAL_US;
            self.due.diagnostics = true;
        }
        if self.is_streaming()
            && now_us.saturating_sub(self.last_progress_us) >= RETRANSMIT_AFTER_US
            && self.queues.iter().any(TxQueue::has_unacked)
        {
            self.last_progress_us = now_us;
            for queue in &mut self.queues {
                queue.rewind();
            }
        }
        self.still.still_for_us(now_us) >= self.control.timeout_us()
    }

    // --- Reports -------------------------------------------------------------

    fn diagnostics(&self) -> Diagnostics {
        let dropped = self.queues[0]
            .dropped()
            .saturating_add(self.queues[1].dropped())
            .saturating_add(self.dropped_other)
            .saturating_add(self.paired.dropped);
        Diagnostics {
            per_end: self.counters,
            dropped_packets: dropped,
            ring_high_water_pct: self.queues[0]
                .high_water_pct()
                .max(self.queues[1].high_water_pct()),
            bad_frames: self.bad_frames,
            sync: self.paired.sync,
        }
    }

    /// The `DeviceInfo` value.
    pub fn device_info(&self) -> DeviceInfo {
        DeviceInfo {
            proto_major: PROTO_MAJOR,
            proto_minor: PROTO_MINOR,
            fw_version: self.config.fw_version,
            boot_id: self.boot_id,
            topology: self.config.topology,
            pins: FittedPins {
                battery_sense: self.config.battery_sense,
                follower_wake: self.paired.wake_pin,
            },
            stick_id: self.config.stick_id,
            gateway_mac: self.config.mac,
            follower: self.paired.follower,
            imu_who_am_i: self.imu_who,
            mag: self.mag,
            imu_odr_hz: IMU_ODR_HZ,
            accel_range_g: ACCEL_RANGE_G,
            gyro_range_dps: GYRO_RANGE_DPS,
            i2c_switch: self.config.i2c_switch,
            ring_capacity_bytes: N as u32,
            pairing_open: self.pairing_open,
        }
    }

    /// The `DeviceInfo` frame.
    pub fn device_info_frame(&self, out: &mut FrameBuf) -> usize {
        frame(&Message::DeviceInfo(self.device_info()), out)
    }

    /// The `Config` frame.
    pub fn config_frame(&self, out: &mut FrameBuf) -> usize {
        frame(&Message::ConfigReport(self.control.report()), out)
    }

    /// The `PowerNotice` frame.
    pub fn power_notice_frame(out: &mut FrameBuf) -> usize {
        frame(
            &Message::PowerNotice(PowerNotice {
                reason: PowerReason::NoMotion,
            }),
            out,
        )
    }

    /// `true` once after `DeviceInfo` changed.
    pub fn take_info_changed(&mut self) -> bool {
        core::mem::take(&mut self.info_changed)
    }

    // --- Paired master -------------------------------------------------------

    /// Builds the next sync beacon.
    pub fn beacon_frame(&mut self, now_us: u64, sleep: bool, out: &mut FrameBuf) -> usize {
        let sizes = self.batch_sizes();
        let beacon = SyncBeacon {
            stick_id: self.config.stick_id,
            t_us: now_us,
            counter: self.paired.beacon_counter,
            sleep,
            imu_batch: sizes.imu,
            packet_ms: sizes.packet_ms,
        };
        self.paired.beacon_counter = self.paired.beacon_counter.wrapping_add(1);
        frame(&Message::SyncBeacon(beacon), out)
    }

    /// Admits one follower data packet and re-numbers it.
    fn admit(&mut self, source: [u8; 6], seq: u32, t_us: u64) -> bool {
        self.bridge.learn(source);
        let Admit::Store { lost } = self.bridge.packet(seq, t_us) else {
            return false;
        };
        self.queues[End::Blue.index()].skip(lost);
        true
    }

    /// Handles an ESP-NOW frame received from the follower.
    pub fn follower_frame(&mut self, source: [u8; 6], data: &[u8], now_us: u64) {
        let message = match decode(data) {
            Ok((_, message)) => message,
            Err(FrameError::UnknownMessage) => return,
            Err(_) => {
                self.bad_frames = self.bad_frames.saturating_add(1);
                return;
            }
        };
        let stick = self.config.stick_id;
        let blue = End::Blue.index();
        match message {
            Message::ImuPacket(mut packet)
                if packet.stick_id == stick && packet.end == End::Blue =>
            {
                if self.admit(source, packet.seq, packet.t_us) {
                    self.still.samples(&packet.samples, now_us);
                    packet.seq = self.queues[blue].next_seq();
                    self.store(End::Blue, &Message::ImuPacket(packet));
                }
            }
            Message::MagPacket(mut packet)
                if packet.stick_id == stick && packet.end == End::Blue =>
            {
                if self.admit(source, packet.seq, packet.t_us) {
                    packet.seq = self.queues[blue].next_seq();
                    self.store(End::Blue, &Message::MagPacket(packet));
                }
            }
            Message::FollowerInfo(info) if info.stick_id == stick => {
                self.bridge.learn(source);
                let details = Some(FollowerDetails {
                    mac: info.mac,
                    fw_version: info.fw_version,
                });
                self.info_changed |=
                    self.paired.follower != details || self.paired.wake_pin != info.wake_pin_fitted;
                self.paired.follower = details;
                self.paired.wake_pin = info.wake_pin_fitted;
                self.set_imu(End::Blue, info.imu_who_am_i);
                self.set_mag(End::Blue, info.mag);
            }
            Message::Gap(gap) if self.bridge.is_follower(source) && gap.end == End::Blue => {
                let lost = self.bridge.gap(gap.end_seq);
                self.queues[blue].skip(lost);
            }
            Message::Diagnostics(diagnostics) if self.bridge.is_follower(source) => {
                self.counters[blue] = diagnostics.per_end[blue];
                self.paired.sync = diagnostics.sync;
            }
            // Another stick, or a message that does not belong on this link.
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use shirotaru_proto::{
        Activity, ButtonKind, ClientKind, CommandResult, FollowerInfo, ImuSamples, MagPart,
        MagSamples, Owner, StreamProfile,
    };

    use super::*;
    use crate::mag::info_for;

    const NONCE: u32 = 42;
    const PHONE_MTU: u16 = 247;
    const S: u64 = US_PER_S;
    const FOLLOWER: [u8; 6] = [9; 6];

    type Core = GatewayCore<2048>;

    fn config() -> GatewayConfig {
        GatewayConfig {
            topology: Topology::Paired,
            stick_id: 7,
            mac: [1; 6],
            fw_version: FirmwareVersion {
                major: 0,
                minor: 1,
                patch: 0,
            },
            battery_sense: true,
            i2c_switch: false,
        }
    }

    fn core() -> Core {
        let mut core = Core::default();
        let settings = Settings {
            boot_id: 5,
            ..Settings::default()
        };
        core.start(config(), &settings, 0);
        core
    }

    fn claim(core: &mut Core) {
        let reply = core.command(
            Command::Claim {
                client: ClientKind::Trainer,
                nonce: NONCE,
            },
            0,
        );
        assert_eq!(reply.report.owner, Owner::Trainer);
    }

    /// Connected, claimed and subscribed.
    fn streaming() -> Core {
        let mut core = core();
        core.connect(0);
        core.set_mtu(PHONE_MTU);
        claim(&mut core);
        core.set_subscribed(true, 0);
        core
    }

    fn drain(core: &mut Core) -> Vec<Message> {
        let mut out = Vec::new();
        let mut buf = [0; MAX_FRAME_LEN];
        while let Some(len) = core.next_outgoing(&mut buf) {
            out.push(decode(&buf[..len]).unwrap().1);
        }
        out
    }

    fn data(messages: &[Message]) -> Vec<(End, u32)> {
        messages
            .iter()
            .filter_map(|m| match m {
                Message::ImuPacket(p) => Some((p.end, p.seq)),
                Message::MagPacket(p) => Some((p.end, p.seq)),
                _ => None,
            })
            .collect()
    }

    fn gaps(messages: &[Message]) -> Vec<(End, u32, u32)> {
        messages
            .iter()
            .filter_map(|m| match m {
                Message::Gap(g) => Some((g.end, g.start_seq, g.end_seq)),
                _ => None,
            })
            .collect()
    }

    fn imu_batch(end: End, sample: [i16; 6]) -> ImuBatch {
        let mut samples = ImuSamples::new();
        for _ in 0..10 {
            samples.push(sample).unwrap();
        }
        ImuBatch {
            end,
            t_us: 1_000,
            odr_hz_x100: 10_400,
            clipping: 0,
            samples,
        }
    }

    fn mag_batch(end: End) -> MagBatch {
        let mut samples = MagSamples::new();
        samples.push([1, 2, 3]).unwrap();
        MagBatch {
            end,
            t_us: 2_000,
            odr_hz_x100: 5_000,
            status: 0,
            samples,
        }
    }

    const REST: [i16; 6] = [0, 0, 0, 0, 0, 2049];

    fn ack(red: Option<u32>, blue: Option<u32>) -> Ack {
        Ack {
            nonce: NONCE,
            boot_id: 5,
            red,
            blue,
        }
    }

    #[test]
    fn nothing_is_streamed_without_owner_subscription_and_mtu() {
        let mut core = core();
        core.imu(&imu_batch(End::Red, REST), 0);
        let mut buf = [0; MAX_FRAME_LEN];
        assert_eq!(core.next_outgoing(&mut buf), None);
        core.connect(0);
        core.set_subscribed(true, 0);
        assert!(!core.is_streaming(), "not claimed");
        claim(&mut core);
        assert!(!core.is_streaming(), "default MTU");
        core.set_mtu(PHONE_MTU);
        assert!(core.is_streaming());
        core.send_failed();
    }

    #[test]
    fn sends_status_first_then_both_ends_with_shared_sequence() {
        let mut core = streaming();
        core.battery(Some(3830));
        core.imu(&imu_batch(End::Red, REST), 0);
        core.mag(&mag_batch(End::Red));
        core.imu(&imu_batch(End::Blue, REST), 0);
        core.button(
            ButtonEvent {
                kind: ButtonKind::PressStart,
                t_us: 3,
                seq: 0,
            },
            0,
        );
        let sent = drain(&mut core);
        assert!(matches!(sent[0], Message::ButtonEvent(_)));
        assert!(matches!(sent[1], Message::Battery(b) if b.reading.unwrap().soc_pct == 50));
        assert!(matches!(sent[2], Message::Diagnostics(_)));
        assert_eq!(data(&sent), [(End::Red, 0), (End::Blue, 0), (End::Red, 1)]);
    }

    #[test]
    fn reconnect_replays_everything_unacknowledged() {
        let mut core = streaming();
        for _ in 0..3 {
            core.imu(&imu_batch(End::Red, REST), 0);
        }
        assert_eq!(data(&drain(&mut core)).len(), 3);
        core.ack(&ack(Some(0), None), S);
        core.disconnect();
        core.imu(&imu_batch(End::Red, REST), S);
        core.connect(2 * S);
        core.set_mtu(PHONE_MTU);
        claim(&mut core);
        core.set_subscribed(true, 2 * S);
        assert_eq!(
            data(&drain(&mut core)),
            [(End::Red, 1), (End::Red, 2), (End::Red, 3)]
        );
    }

    #[test]
    fn stale_acks_are_ignored_and_stalls_retransmit() {
        let mut core = streaming();
        core.imu(&imu_batch(End::Red, REST), 0);
        drain(&mut core);
        core.ack(
            &Ack {
                nonce: 1,
                ..ack(Some(0), None)
            },
            S,
        );
        core.ack(
            &Ack {
                boot_id: 4,
                ..ack(Some(0), None)
            },
            S,
        );
        assert!(!core.tick(4 * S));
        assert!(data(&drain(&mut core)).is_empty());
        core.tick(6 * S);
        assert_eq!(data(&drain(&mut core)), [(End::Red, 0)]);
        core.ack(&ack(Some(0), None), 7 * S);
        core.tick(20 * S);
        assert!(data(&drain(&mut core)).is_empty());
    }

    #[test]
    fn overflow_reports_a_gap_and_counts_drops() {
        let mut core = streaming();
        drain(&mut core);
        for _ in 0..20 {
            core.imu(&imu_batch(End::Red, REST), 0);
        }
        let sent = drain(&mut core);
        let (end, start, last) = gaps(&sent)[0];
        assert_eq!((end, start), (End::Red, 0));
        assert_eq!(data(&sent)[0], (End::Red, last + 1));
        core.tick(DIAGNOSTICS_INTERVAL_US);
        let sent = drain(&mut core);
        let Some(Message::Diagnostics(d)) =
            sent.iter().find(|m| matches!(m, Message::Diagnostics(_)))
        else {
            panic!("diagnostics every 5 s");
        };
        assert_eq!(d.dropped_packets, last + 1);
        assert!(d.ring_high_water_pct > 80);
    }

    #[test]
    fn failed_notifications_are_repeated() {
        let mut core = streaming();
        let mut buf = [0; MAX_FRAME_LEN];
        core.button(
            ButtonEvent {
                kind: ButtonKind::PressEnd,
                t_us: 1,
                seq: 1,
            },
            0,
        );
        core.imu(&imu_batch(End::Red, REST), 0);
        for expected in 0..4 {
            let first = core.next_outgoing(&mut buf).unwrap();
            let first = decode(&buf[..first]).unwrap().1;
            core.send_failed();
            let again = core.next_outgoing(&mut buf).unwrap();
            assert_eq!(decode(&buf[..again]).unwrap().1, first, "{expected}");
        }
        assert_eq!(core.next_outgoing(&mut buf), None);
    }

    #[test]
    fn button_backlog_keeps_the_newest_events() {
        let mut core = core();
        for seq in 0..20 {
            core.button(
                ButtonEvent {
                    kind: ButtonKind::PressStart,
                    t_us: u64::from(seq),
                    seq,
                },
                0,
            );
        }
        core.connect(0);
        core.set_mtu(PHONE_MTU);
        claim(&mut core);
        core.set_subscribed(true, 0);
        let first = &drain(&mut core)[0];
        assert!(matches!(first, Message::ButtonEvent(e) if e.seq == 4));
        assert_eq!(core.diagnostics().dropped_packets, 4);
    }

    #[test]
    fn release_discards_the_backlog_and_commands_persist() {
        let mut core = streaming();
        core.imu(&imu_batch(End::Red, REST), 0);
        let reply = core.command(
            Command::SetTimeouts {
                nonce: NONCE,
                idle_s: 30,
                active_s: 600,
            },
            0,
        );
        assert!(reply.persist);
        assert_eq!(core.timeouts(), (30, 600));
        core.command(Command::Release { nonce: NONCE }, 0);
        claim(&mut core);
        assert!(data(&drain(&mut core)).is_empty());
    }

    #[test]
    fn sleeps_on_the_timeout_that_matches_the_activity() {
        let mut core = streaming();
        assert!(!core.tick(59 * S));
        core.imu(&imu_batch(End::Red, [1000, 0, 0, 0, 0, 2049]), 59 * S);
        core.imu(&imu_batch(End::Red, REST), 100 * S);
        assert!(!core.tick(118 * S));
        assert!(core.tick(119 * S));

        core.command(
            Command::SetTimeouts {
                nonce: NONCE,
                idle_s: 10,
                active_s: 300,
            },
            0,
        );
        core.command(
            Command::SetActivity {
                nonce: NONCE,
                activity: Activity::Active,
            },
            0,
        );
        assert!(!core.tick(300 * S));
        // Recording survives a short disconnect, then falls back to idle.
        core.ack(&ack(Some(0), None), 301 * S);
        core.disconnect();
        assert!(!core.tick(320 * S));
        assert!(core.tick(340 * S));
    }

    #[test]
    fn small_mtu_and_profile_change_the_batch_sizes() {
        let mut core = streaming();
        assert_eq!(core.batch_sizes().imu, 10);
        core.set_mtu(150);
        assert_eq!(core.batch_sizes().imu, 5);
        core.command(
            Command::SetStreamProfile {
                nonce: NONCE,
                profile: StreamProfile::LowLatency,
            },
            0,
        );
        core.set_mtu(PHONE_MTU);
        assert_eq!(core.batch_sizes().packet_ms, 50);
    }

    #[test]
    fn characteristic_writes() {
        let mut core = streaming();
        core.imu(&imu_batch(End::Red, REST), 0);
        drain(&mut core);
        let mut buf = [0; MAX_FRAME_LEN];
        let len = frame(&Message::Ack(ack(Some(0), None)), &mut buf);
        core.ack_write(&buf[..len], S);
        assert!(!core.queues[0].has_unacked());

        let len = frame(&Message::Command(Command::Release { nonce: 0 }), &mut buf);
        let reply = core.command_write(&buf[..len], S).unwrap();
        assert_eq!(reply.report.last_result, CommandResult::NotOwner);

        assert_eq!(core.command_write(&[1, 2, 3], S), None);
        core.ack_write(&buf[..len], S); // a command on the Ack characteristic
        assert_eq!(core.diagnostics().bad_frames, 2);

        let mut unknown = vec![PROTO_MAJOR, 0, 99];
        unknown.extend(shirotaru_proto::crc16(&unknown).to_le_bytes());
        core.ack_write(&unknown, S);
        core.follower_frame(FOLLOWER, &unknown, S);
        assert_eq!(core.diagnostics().bad_frames, 2);
    }

    #[test]
    fn reports() {
        let mut core = core();
        assert!(core.take_info_changed());
        assert!(!core.take_info_changed());
        core.set_imu(End::Red, 0x69);
        core.set_mag(End::Red, info_for(MagPart::Hmc5883l));
        core.set_pairing_open(false);
        assert!(core.take_info_changed());
        core.set_imu(End::Red, 0x69);
        core.set_pairing_open(false);
        assert!(!core.take_info_changed());
        core.set_imu_counters(End::Red, 1, 2);
        core.set_mag_counters(End::Red, 3, 4, 5);
        assert_eq!(core.diagnostics().per_end[0].mag_overflow, 5);
        assert_eq!(core.diagnostics().per_end[0].fifo_overruns, 2);

        let mut buf = [0; MAX_FRAME_LEN];
        let len = core.device_info_frame(&mut buf);
        let Message::DeviceInfo(info) = decode(&buf[..len]).unwrap().1 else {
            panic!("device info");
        };
        assert_eq!((info.boot_id, info.stick_id), (core.boot_id(), 7));
        assert_eq!(info.imu_who_am_i, [0x69, 0]);
        assert!(!info.pairing_open);
        assert_eq!(info.ring_capacity_bytes, 2048);
        let len = core.config_frame(&mut buf);
        assert!(matches!(
            decode(&buf[..len]).unwrap().1,
            Message::ConfigReport(c) if c.idle_timeout_s == 60
        ));
        let len = Core::power_notice_frame(&mut buf);
        assert!(matches!(
            decode(&buf[..len]).unwrap().1,
            Message::PowerNotice(_)
        ));
    }

    #[test]
    fn a_frame_larger_than_the_ring_is_counted() {
        let mut core: GatewayCore<32> = GatewayCore::new();
        core.imu(&imu_batch(End::Red, REST), 0);
        assert_eq!(core.diagnostics().dropped_packets, 1);
    }

    fn follower_imu(seq: u32, t_us: u64, stick_id: u8, sample: [i16; 6]) -> Vec<u8> {
        let batch = imu_batch(End::Blue, sample);
        let mut buf = [0; MAX_FRAME_LEN];
        let len = frame(
            &Message::ImuPacket(ImuPacket {
                end: End::Blue,
                stick_id,
                seq,
                t_us,
                odr_hz_x100: 10_400,
                sync: SyncQuality::Degraded,
                clipping: 0,
                samples: batch.samples,
            }),
            &mut buf,
        );
        buf[..len].to_vec()
    }

    fn encoded(message: &Message) -> Vec<u8> {
        let mut buf = [0; MAX_FRAME_LEN];
        let len = frame(message, &mut buf);
        buf[..len].to_vec()
    }

    #[test]
    fn follower_data_is_renumbered_and_losses_become_gaps() {
        let mut core = streaming();
        drain(&mut core);
        core.follower_frame(FOLLOWER, &follower_imu(800, 10, 7, REST), 0);
        core.follower_frame(FOLLOWER, &follower_imu(800, 10, 7, REST), 0); // duplicate
        core.follower_frame(FOLLOWER, &follower_imu(803, 40, 7, REST), 0);
        core.follower_frame(FOLLOWER, &follower_imu(804, 50, 8, REST), 0); // other stick
        let sent = drain(&mut core);
        assert_eq!(gaps(&sent), [(End::Blue, 1, 2)]);
        assert_eq!(data(&sent), [(End::Blue, 0), (End::Blue, 3)]);
        assert!(matches!(
            sent.iter().find(|m| matches!(m, Message::ImuPacket(_))),
            Some(Message::ImuPacket(p)) if p.sync == SyncQuality::Degraded
        ));
    }

    #[test]
    fn follower_mag_gap_info_and_diagnostics() {
        let mut core = streaming();
        drain(&mut core);
        core.take_info_changed();
        let info = Message::FollowerInfo(FollowerInfo {
            stick_id: 7,
            mac: FOLLOWER,
            fw_version: config().fw_version,
            imu_who_am_i: 0x6A,
            wake_pin_fitted: true,
            mag: info_for(MagPart::Qmc5883l),
        });
        core.follower_frame(FOLLOWER, &encoded(&info), 0);
        assert!(core.take_info_changed());
        core.follower_frame(FOLLOWER, &encoded(&info), 0);
        assert!(!core.take_info_changed());
        let device = core.device_info();
        assert_eq!(device.follower.unwrap().mac, FOLLOWER);
        assert!(device.pins.follower_wake);
        assert_eq!(device.imu_who_am_i[1], 0x6A);

        let mag = |seq| {
            encoded(&Message::MagPacket(MagPacket {
                end: End::Blue,
                stick_id: 7,
                seq,
                t_us: u64::from(seq) + 1,
                odr_hz_x100: 5_000,
                status: 0,
                samples: mag_batch(End::Blue).samples,
            }))
        };
        core.follower_frame(FOLLOWER, &mag(0), 0);
        let gap = encoded(&Message::Gap(Gap {
            end: End::Blue,
            start_seq: 1,
            end_seq: 2,
        }));
        core.follower_frame([3; 6], &gap, 0); // stranger
        core.follower_frame(FOLLOWER, &gap, 0);
        core.follower_frame(FOLLOWER, &mag(3), 0);
        core.follower_frame(FOLLOWER, &mag(3), 0);
        let sent = drain(&mut core);
        assert_eq!(gaps(&sent), [(End::Blue, 1, 2)]);
        assert_eq!(data(&sent), [(End::Blue, 0), (End::Blue, 3)]);

        let mut counters = [EndDiagnostics::default(); 2];
        counters[1].imu_bus_errors = 11;
        let diagnostics = Message::Diagnostics(Diagnostics {
            per_end: counters,
            sync: Some(SyncDiagnostics {
                residual_us: 120,
                missed_beacons: 2,
            }),
            ..Diagnostics::default()
        });
        core.follower_frame(FOLLOWER, &encoded(&diagnostics), 0);
        assert_eq!(core.diagnostics().per_end[1].imu_bus_errors, 11);
        assert_eq!(core.diagnostics().sync.unwrap().residual_us, 120);
        core.follower_frame(FOLLOWER, &[0; 8], 0);
        core.follower_frame(FOLLOWER, &encoded(&Message::Battery(Battery::default())), 0);
        assert_eq!(core.diagnostics().bad_frames, 1);
    }

    #[test]
    fn follower_motion_keeps_the_stick_awake() {
        let mut core = core();
        core.follower_frame(FOLLOWER, &follower_imu(0, 1, 7, [900; 6]), 50 * S);
        assert!(!core.tick(100 * S));
        assert!(core.tick(110 * S));
    }

    #[test]
    fn beacons_carry_time_sleep_and_batch_sizes() {
        let mut core = streaming();
        let mut buf = [0; MAX_FRAME_LEN];
        for counter in 0..2 {
            let len = core.beacon_frame(123, counter == 1, &mut buf);
            let Message::SyncBeacon(beacon) = decode(&buf[..len]).unwrap().1 else {
                panic!("beacon");
            };
            assert_eq!((beacon.counter, beacon.t_us), (counter, 123));
            assert_eq!((beacon.imu_batch, beacon.packet_ms), (10, 100));
            assert_eq!(beacon.sleep, counter == 1);
        }
    }
}
