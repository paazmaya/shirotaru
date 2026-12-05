//! The blue board in `paired`: synchronises to the master's beacons and
//! forwards its packets over ESP-NOW (plan.md §3.3, §3.6).

use shirotaru_fw_logic::US_PER_S;
use shirotaru_fw_logic::backoff::Backoff;
use shirotaru_fw_logic::control::BatchSizes;
use shirotaru_fw_logic::packetizer::{ImuBatch, MagBatch};
use shirotaru_fw_logic::sync::{LOST_AFTER_US, SyncEstimator};
use shirotaru_fw_logic::txqueue::{Outgoing, TxQueue};
use shirotaru_proto::{
    Diagnostics, End, EndDiagnostics, FirmwareVersion, FollowerInfo, Gap, IMU_BATCH_STANDARD,
    IMU_SAMPLES_MAX, ImuPacket, MAX_FRAME_LEN, MagInfo, MagPacket, MagPart, Message,
    PACKET_MS_STANDARD, SyncDiagnostics, decode, encode,
};

use crate::gateway::FrameBuf;
use crate::hal::RadioSend;

/// `FollowerInfo` repeat interval.
pub const INFO_INTERVAL_US: u64 = 10 * US_PER_S;
/// Follower diagnostics interval.
pub const DIAGNOSTICS_INTERVAL_US: u64 = 5 * US_PER_S;

/// Facts about the follower board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FollowerConfig {
    /// Build-time stick ID.
    pub stick_id: u8,
    /// This board's MAC address.
    pub mac: [u8; 6],
    /// Firmware version.
    pub fw_version: FirmwareVersion,
    /// INT1 is wired for motion wake.
    pub wake_pin_fitted: bool,
}

#[derive(Debug, Clone, Copy)]
enum InFlight {
    Info,
    Diagnostics,
    Data(u32),
}

/// Follower state with `N` bytes of ring buffer.
pub struct FollowerCore<const N: usize> {
    config: FollowerConfig,
    sync: SyncEstimator,
    queue: TxQueue<N>,
    master: Option<[u8; 6]>,
    imu_who: u8,
    mag: MagInfo,
    counters: EndDiagnostics,
    batch: BatchSizes,
    awake_since_us: u64,
    /// Silence allowed until the first beacon.
    first_wait_us: u64,
    heard_master: bool,
    sleep_requested: bool,
    info_due_us: u64,
    diagnostics_due_us: u64,
    backoff: Backoff,
    retry_at_us: u64,
    in_flight: Option<InFlight>,
    dropped_other: u32,
}

const STANDARD: BatchSizes = BatchSizes {
    imu: IMU_BATCH_STANDARD,
    packet_ms: PACKET_MS_STANDARD,
};

impl<const N: usize> FollowerCore<N> {
    /// An unconfigured core; call [`Self::start`].
    pub const fn new() -> Self {
        Self {
            config: FollowerConfig {
                stick_id: 0,
                mac: [0; 6],
                fw_version: FirmwareVersion {
                    major: 0,
                    minor: 0,
                    patch: 0,
                },
                wake_pin_fitted: false,
            },
            sync: SyncEstimator::new(),
            queue: TxQueue::new(),
            master: None,
            imu_who: 0,
            mag: MagInfo {
                part: MagPart::None,
                odr_hz: 0,
                range_mg: 0,
                lsb_per_gauss: 0,
            },
            counters: EndDiagnostics {
                imu_bus_errors: 0,
                mag_bus_errors: 0,
                mag_skipped: 0,
                mag_overflow: 0,
                fifo_overruns: 0,
            },
            batch: STANDARD,
            awake_since_us: 0,
            first_wait_us: LOST_AFTER_US,
            heard_master: false,
            sleep_requested: false,
            info_due_us: 0,
            diagnostics_due_us: 0,
            backoff: Backoff::new(),
            retry_at_us: 0,
            in_flight: None,
            dropped_other: 0,
        }
    }

    /// `first_wait_us` is how long to wait for the first beacon: short after a
    /// timer wake, [`LOST_AFTER_US`] otherwise.
    pub fn start(&mut self, config: FollowerConfig, first_wait_us: u64, now_us: u64) {
        self.config = config;
        self.first_wait_us = first_wait_us;
        self.awake_since_us = now_us;
        self.diagnostics_due_us = now_us + DIAGNOSTICS_INTERVAL_US;
    }

    /// MAC of the master, once a beacon with our stick ID arrived.
    pub const fn master(&self) -> Option<[u8; 6]> {
        self.master
    }

    /// Records the local sensors.
    pub fn set_sensors(&mut self, imu_who_am_i: u8, mag: MagInfo) {
        if (self.imu_who, self.mag) != (imu_who_am_i, mag) {
            self.imu_who = imu_who_am_i;
            self.mag = mag;
            // Tell the master at once.
            self.info_due_us = 0;
        }
    }

    /// Local error counters.
    pub fn set_counters(&mut self, counters: EndDiagnostics) {
        self.counters = counters;
    }

    /// Counts batches that were lost before reaching the buffer.
    pub fn count_dropped(&mut self, count: u32) {
        self.dropped_other = self.dropped_other.saturating_add(count);
    }

    /// Packet sizes requested by the master.
    pub const fn batch_sizes(&self) -> BatchSizes {
        self.batch
    }

    /// Handles an ESP-NOW frame. Returns the master's MAC when it is new, so
    /// that the radio can add it as a peer.
    pub fn receive(&mut self, source: [u8; 6], data: &[u8], rx_us: u64) -> Option<[u8; 6]> {
        let Ok((_, Message::SyncBeacon(beacon))) = decode(data) else {
            return None;
        };
        if beacon.stick_id != self.config.stick_id {
            return None;
        }
        let new_master = self.master != Some(source);
        if new_master {
            self.master = Some(source);
        }
        self.heard_master = true;
        self.sleep_requested = beacon.sleep;
        self.batch = BatchSizes {
            imu: beacon.imu_batch.clamp(1, IMU_SAMPLES_MAX as u8),
            packet_ms: beacon.packet_ms.clamp(20, PACKET_MS_STANDARD * 2),
        };
        let was_locked = self.sync.is_locked();
        self.sync.beacon(beacon.counter, beacon.t_us, rx_us);
        if !was_locked && self.sync.is_locked() {
            self.info_due_us = 0;
        }
        new_master.then_some(source)
    }

    fn store(&mut self, message: &Message) {
        let mut buf = [0u8; MAX_FRAME_LEN];
        let stored =
            encode(message, &mut buf).is_ok_and(|len| self.queue.push(&buf[..len]).is_ok());
        if !stored {
            self.dropped_other = self.dropped_other.saturating_add(1);
        }
    }

    /// Buffers an IMU batch. Nothing is forwarded before synchronisation.
    pub fn imu(&mut self, batch: &ImuBatch, now_us: u64) {
        let Some(t_us) = self.sync.to_master(batch.t_us) else {
            return;
        };
        let message = Message::ImuPacket(ImuPacket {
            end: End::Blue,
            stick_id: self.config.stick_id,
            seq: self.queue.next_seq(),
            t_us,
            odr_hz_x100: batch.odr_hz_x100,
            sync: self.sync.quality(now_us),
            clipping: batch.clipping,
            samples: batch.samples.clone(),
        });
        self.store(&message);
    }

    /// Buffers a magnetometer batch.
    pub fn mag(&mut self, batch: &MagBatch) {
        let Some(t_us) = self.sync.to_master(batch.t_us) else {
            return;
        };
        let message = Message::MagPacket(MagPacket {
            end: End::Blue,
            stick_id: self.config.stick_id,
            seq: self.queue.next_seq(),
            t_us,
            odr_hz_x100: batch.odr_hz_x100,
            status: batch.status,
            samples: batch.samples.clone(),
        });
        self.store(&message);
    }

    fn diagnostics(&self) -> Diagnostics {
        let mut per_end = [EndDiagnostics::default(); 2];
        per_end[End::Blue.index()] = self.counters;
        Diagnostics {
            per_end,
            dropped_packets: self.queue.dropped().saturating_add(self.dropped_other),
            ring_high_water_pct: self.queue.high_water_pct(),
            bad_frames: 0,
            sync: Some(SyncDiagnostics {
                residual_us: self.sync.residual_us(),
                missed_beacons: self.sync.missed_beacons(),
            }),
        }
    }

    /// The next frame for the master, if one may be sent now. Report the
    /// outcome with [`Self::send_result`] before asking again.
    pub fn next_frame(&mut self, now_us: u64, out: &mut FrameBuf) -> Option<([u8; 6], usize)> {
        let master = self.master?;
        if self.in_flight.is_some() || now_us < self.retry_at_us {
            return None;
        }
        let (message, kind) = if self.sync.is_locked() && now_us >= self.info_due_us {
            let info = FollowerInfo {
                stick_id: self.config.stick_id,
                mac: self.config.mac,
                fw_version: self.config.fw_version,
                imu_who_am_i: self.imu_who,
                wake_pin_fitted: self.config.wake_pin_fitted,
                mag: self.mag,
            };
            (Message::FollowerInfo(info), InFlight::Info)
        } else if self.sync.is_locked() && now_us >= self.diagnostics_due_us {
            (
                Message::Diagnostics(self.diagnostics()),
                InFlight::Diagnostics,
            )
        } else {
            match self.queue.next_outgoing(out, MAX_FRAME_LEN)? {
                item @ Outgoing::Frame { seq, len } => {
                    self.queue.mark_sent(item);
                    self.in_flight = Some(InFlight::Data(seq));
                    return Some((master, len));
                }
                item @ Outgoing::Gap(range) => {
                    self.queue.mark_sent(item);
                    let gap = Gap {
                        end: End::Blue,
                        start_seq: range.start,
                        end_seq: range.end,
                    };
                    (Message::Gap(gap), InFlight::Data(range.end))
                }
            }
        };
        self.in_flight = Some(kind);
        Some((master, encode(&message, out).unwrap_or(0)))
    }

    /// Whether the master's MAC layer acknowledged the last frame.
    pub fn send_result(&mut self, delivered: bool, now_us: u64) {
        let Some(sent) = self.in_flight.take() else {
            return;
        };
        if !delivered {
            self.queue.rewind();
            self.retry_at_us = now_us + self.backoff.next_delay_us();
            return;
        }
        self.backoff.reset();
        match sent {
            InFlight::Info => self.info_due_us = now_us + INFO_INTERVAL_US,
            InFlight::Diagnostics => {
                self.diagnostics_due_us = now_us + DIAGNOSTICS_INTERVAL_US;
            }
            InFlight::Data(seq) => {
                self.queue.ack(seq);
            }
        }
    }

    /// Sends one pending frame. Returns `true` if something was transmitted.
    pub async fn pump(&mut self, radio: &mut impl RadioSend, now_us: u64) -> bool {
        let mut buf = [0u8; MAX_FRAME_LEN];
        let Some((peer, len)) = self.next_frame(now_us, &mut buf) else {
            return false;
        };
        let delivered = radio.send(peer, &buf[..len]).await;
        self.send_result(delivered, now_us);
        true
    }

    /// `true` on the master's sleep flag or after too long without beacons.
    pub fn should_sleep(&self, now_us: u64) -> bool {
        let allowed = if self.heard_master {
            LOST_AFTER_US
        } else {
            self.first_wait_us
        };
        self.sleep_requested || self.sync.silent_for_us(self.awake_since_us, now_us) >= allowed
    }
}

impl<const N: usize> Default for FollowerCore<N> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use embassy_futures::block_on;
    use shirotaru_proto::{ImuSamples, MagSamples, SyncBeacon, SyncQuality};

    use super::*;
    use crate::mag::info_for;

    const S: u64 = US_PER_S;
    const MASTER: [u8; 6] = [5; 6];
    /// Master time minus follower time in these tests.
    const OFFSET: u64 = 1_000 * S;

    type Core = FollowerCore<1024>;

    fn core() -> Core {
        let mut core = Core::default();
        core.start(
            FollowerConfig {
                stick_id: 7,
                mac: [6; 6],
                fw_version: FirmwareVersion::default(),
                wake_pin_fitted: true,
            },
            LOST_AFTER_US,
            0,
        );
        core
    }

    fn beacon(core: &mut Core, counter: u32, stick_id: u8, sleep: bool) -> Option<[u8; 6]> {
        let local = u64::from(counter) * S;
        let message = Message::SyncBeacon(SyncBeacon {
            stick_id,
            t_us: local + OFFSET,
            counter,
            sleep,
            imu_batch: 50,
            packet_ms: 50,
        });
        let mut buf = [0; MAX_FRAME_LEN];
        let len = encode(&message, &mut buf).unwrap();
        core.receive(MASTER, &buf[..len], local)
    }

    fn locked() -> Core {
        let mut core = core();
        assert_eq!(beacon(&mut core, 0, 7, false), Some(MASTER));
        assert_eq!(beacon(&mut core, 1, 7, false), None);
        core
    }

    #[derive(Default)]
    struct Radio {
        fail: u32,
        sent: Vec<Message>,
    }

    impl RadioSend for Radio {
        async fn send(&mut self, peer: [u8; 6], frame: &[u8]) -> bool {
            assert_eq!(peer, MASTER);
            if self.fail > 0 {
                self.fail -= 1;
                return false;
            }
            self.sent.push(decode(frame).unwrap().1);
            true
        }
    }

    fn pump_all(core: &mut Core, radio: &mut Radio, now: u64) {
        block_on(async { while core.pump(radio, now).await {} });
    }

    fn imu(t_us: u64) -> ImuBatch {
        let mut samples = ImuSamples::new();
        samples.push([1; 6]).unwrap();
        ImuBatch {
            end: End::Blue,
            t_us,
            odr_hz_x100: 10_400,
            clipping: 0,
            samples,
        }
    }

    fn mag(t_us: u64) -> MagBatch {
        let mut samples = MagSamples::new();
        samples.push([1; 3]).unwrap();
        MagBatch {
            end: End::Blue,
            t_us,
            odr_hz_x100: 5_000,
            status: 0,
            samples,
        }
    }

    #[test]
    fn only_the_matching_stick_is_followed() {
        let mut core = core();
        assert_eq!(beacon(&mut core, 0, 8, false), None);
        assert_eq!(core.master(), None);
        assert_eq!(core.receive(MASTER, &[1, 2, 3], 0), None);
        beacon(&mut core, 0, 7, false);
        assert_eq!(core.master(), Some(MASTER));
        assert_eq!(
            (core.batch_sizes().imu, core.batch_sizes().packet_ms),
            (12, 50)
        );
    }

    #[test]
    fn forwards_nothing_before_synchronisation() {
        let mut core = core();
        beacon(&mut core, 0, 7, false);
        core.imu(&imu(100), 100);
        core.mag(&mag(100));
        let mut radio = Radio::default();
        pump_all(&mut core, &mut radio, 200);
        assert!(radio.sent.is_empty());
    }

    #[test]
    fn sends_info_then_data_in_the_master_timebase() {
        let mut core = locked();
        core.set_sensors(0x6A, info_for(MagPart::Qmc5883l));
        core.imu(&imu(2 * S), 2 * S);
        core.mag(&mag(2 * S + 10));
        let mut radio = Radio::default();
        pump_all(&mut core, &mut radio, 2 * S);
        assert!(matches!(
            &radio.sent[0],
            Message::FollowerInfo(i) if i.imu_who_am_i == 0x6A && i.wake_pin_fitted
        ));
        assert!(matches!(
            &radio.sent[1],
            Message::ImuPacket(p)
                if p.seq == 0 && p.t_us == 2 * S + OFFSET && p.sync == SyncQuality::Ok
        ));
        assert!(matches!(&radio.sent[2], Message::MagPacket(p) if p.seq == 1));
        assert_eq!(radio.sent.len(), 3);

        // Info repeats every 10 s, diagnostics every 5 s.
        core.set_counters(EndDiagnostics {
            mag_skipped: 3,
            ..EndDiagnostics::default()
        });
        radio.sent.clear();
        pump_all(&mut core, &mut radio, 13 * S);
        assert!(matches!(radio.sent[0], Message::FollowerInfo(_)));
        assert!(matches!(
            radio.sent[1],
            Message::Diagnostics(d) if d.per_end[1].mag_skipped == 3 && d.sync.is_some()
        ));
        radio.sent.clear();
        pump_all(&mut core, &mut radio, 13 * S);
        assert!(radio.sent.is_empty());
        core.set_sensors(0x6A, info_for(MagPart::Qmc5883l));
        pump_all(&mut core, &mut radio, 13 * S);
        assert!(radio.sent.is_empty(), "unchanged sensors are not re-sent");
    }

    #[test]
    fn retries_the_oldest_packet_with_backoff() {
        let mut core = locked();
        let mut radio = Radio::default();
        pump_all(&mut core, &mut radio, S);
        radio.sent.clear();
        core.imu(&imu(S), S);
        core.imu(&imu(S + 1), S);
        radio.fail = 2;
        block_on(async {
            assert!(core.pump(&mut radio, S).await);
            assert!(!core.pump(&mut radio, S + 4_999).await, "5 ms backoff");
            assert!(core.pump(&mut radio, S + 5_000).await);
            assert!(!core.pump(&mut radio, S + 19_999).await, "15 ms backoff");
        });
        pump_all(&mut core, &mut radio, S + 20_000);
        let seqs: Vec<u32> = radio
            .sent
            .iter()
            .filter_map(|m| match m {
                Message::ImuPacket(p) => Some(p.seq),
                _ => None,
            })
            .collect();
        assert_eq!(seqs, [0, 1]);
        assert!(!core.queue.has_unacked());
    }

    #[test]
    fn overflow_emits_a_gap_on_recovery() {
        let mut core = locked();
        let mut radio = Radio::default();
        pump_all(&mut core, &mut radio, S);
        radio.sent.clear();
        for i in 0..60 {
            core.imu(&imu(S + i), S);
        }
        pump_all(&mut core, &mut radio, S);
        let Message::Gap(gap) = radio.sent[0] else {
            panic!("gap first: {:?}", radio.sent[0]);
        };
        assert_eq!((gap.end, gap.start_seq), (End::Blue, 0));
        assert!(matches!(&radio.sent[1], Message::ImuPacket(p) if p.seq == gap.end_seq + 1));
        assert!(!core.queue.has_unacked());
        assert_eq!(core.diagnostics().dropped_packets, gap.end_seq + 1);
    }

    #[test]
    fn one_frame_in_flight_at_a_time() {
        let mut core = locked();
        let mut buf = [0; MAX_FRAME_LEN];
        assert!(core.next_frame(S, &mut buf).is_some());
        assert!(core.next_frame(S, &mut buf).is_none());
        core.send_result(true, S);
        core.send_result(true, S); // spurious
        assert!(core.next_frame(S, &mut buf).is_none());
    }

    #[test]
    fn sleeps_on_flag_or_silence() {
        let core = core();
        assert!(!core.should_sleep(LOST_AFTER_US - 1));
        assert!(core.should_sleep(LOST_AFTER_US));
        let mut core = locked();
        assert!(!core.should_sleep(10 * S));
        assert!(core.should_sleep(11 * S));
        beacon(&mut core, 12, 7, true);
        assert!(core.should_sleep(12 * S));

        let mut timer_wake = Core::new();
        timer_wake.start(core.config, 1_200_000, 0);
        assert!(timer_wake.should_sleep(1_200_000));
        beacon(&mut timer_wake, 1, 7, false);
        assert!(!timer_wake.should_sleep(9 * S));
    }

    #[test]
    fn a_packet_larger_than_the_ring_is_counted() {
        let mut core: FollowerCore<16> = FollowerCore::new();
        for counter in 0..2 {
            let message = Message::SyncBeacon(SyncBeacon {
                stick_id: 0,
                t_us: u64::from(counter + 1) * S,
                counter,
                sleep: false,
                imu_batch: 10,
                packet_ms: 100,
            });
            let mut buf = [0; MAX_FRAME_LEN];
            let len = encode(&message, &mut buf).unwrap();
            core.receive(MASTER, &buf[..len], u64::from(counter) * S);
        }
        core.imu(&imu(S), S);
        assert_eq!(core.diagnostics().dropped_packets, 1);
        core.count_dropped(2);
        assert_eq!(core.diagnostics().dropped_packets, 3);
    }
}
