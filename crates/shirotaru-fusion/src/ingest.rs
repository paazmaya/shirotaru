//! From stored wire frames to calibrated session rows (plan.md §7.1): decode,
//! de-duplicate by the shared per-end sequence, rebuild per-sample times,
//! apply the calibration and mark gaps.

use shirotaru_proto::{
    ButtonKind, DeviceInfo, End, Gap, IMU_ODR_HZ, MAG_ODR_HZ_QMC, Message, decode, mag_status,
};

use crate::calib::Calibration;
use crate::link::{AckTracker, Seen};
use crate::sbo::{AppMarker, MarkerKind, Record};
use crate::session::{EventKind, EventRow, ImuRow, MagRow, SessionData};

/// Which gateway time becomes 0 in the rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZeroPoint {
    /// The first `session_zero` marker, else the first packet.
    Auto,
    /// An explicit gateway time in microseconds.
    At(u64),
}

/// Everything learned from a pass over the records.
#[derive(Debug, Clone)]
pub struct Ingested {
    /// Calibrated rows, times in µs since [`Ingested::zero_t_us`].
    pub data: SessionData,
    /// The first `DeviceInfo` seen.
    pub device_info: Option<DeviceInfo>,
    /// Gateway time used as 0.
    pub zero_t_us: u64,
    /// Time of the last sample, gateway µs.
    pub last_t_us: Option<u64>,
    /// Retransmitted packets that were ignored.
    pub duplicates: usize,
    /// Frames that failed to decode.
    pub bad_frames: usize,
    /// Frames of a message type this version does not know.
    pub unknown_messages: usize,
    /// `Gap` messages received.
    pub gaps: Vec<Gap>,
    /// Every app marker, including those that are not CSV events.
    pub markers: Vec<AppMarker>,
    /// A second `boot_id` appeared; everything after it was left out.
    pub interrupted: bool,
    /// Sequence state at the end, for resuming after a crash.
    pub link: AckTracker,
}

fn period_us(odr_x100: u16, default_hz: f64) -> f64 {
    if odr_x100 == 0 {
        1e6 / default_hz
    } else {
        1e8 / f64::from(odr_x100)
    }
}

fn marker_event(kind: MarkerKind) -> Option<EventKind> {
    match kind {
        MarkerKind::SessionZero => Some(EventKind::SessionZero),
        MarkerKind::ReZero => Some(EventKind::ReZero),
        MarkerKind::GapStart => Some(EventKind::GapStart),
        MarkerKind::GapEnd => Some(EventKind::GapEnd),
        _ => None,
    }
}

/// Frame-by-frame ingestion: the streaming form of [`ingest`], used by the
/// live view to turn each received packet into calibrated rows.
pub struct Ingestor {
    cal: Calibration,
    zero: u64,
    out: Ingested,
    boot: Option<u32>,
    /// Per end: last sequence and the time just after its last sample.
    last: [Option<(u32, f64)>; 2],
}

/// What a pushed frame turned out to be.
#[derive(Debug, Clone, PartialEq)]
pub enum FrameOutcome {
    /// Decoded; carries the message so the caller can react to it.
    Message(Box<Message>),
    /// Failed the frame checks (length, CRC, version).
    Bad(shirotaru_proto::FrameError),
    /// A valid frame of a message type this version does not know.
    Unknown,
}

impl Ingestor {
    /// An ingestor that turns gateway time into `t_us - zero_t_us`.
    pub fn new(cal: Calibration, zero_t_us: u64) -> Self {
        Ingestor {
            cal,
            zero: zero_t_us,
            boot: None,
            last: [None, None],
            out: Ingested {
                data: SessionData::default(),
                device_info: None,
                zero_t_us,
                last_t_us: None,
                duplicates: 0,
                bad_frames: 0,
                unknown_messages: 0,
                gaps: Vec::new(),
                markers: Vec::new(),
                interrupted: false,
                link: AckTracker::new(),
            },
        }
    }

    /// Replaces the calibration used for rows from now on, for example once
    /// the gateway has reported its full-scale ranges.
    pub fn set_calibration(&mut self, cal: Calibration) {
        self.cal = cal;
    }

    /// Decodes one stored or received frame.
    pub fn push_frame(&mut self, bytes: &[u8]) -> FrameOutcome {
        match decode(bytes) {
            Ok((_, msg)) => {
                self.message(msg.clone());
                FrameOutcome::Message(Box::new(msg))
            }
            Err(shirotaru_proto::FrameError::UnknownMessage) => {
                self.out.unknown_messages += 1;
                FrameOutcome::Unknown
            }
            Err(e) => {
                self.out.bad_frames += 1;
                FrameOutcome::Bad(e)
            }
        }
    }

    /// Records an app marker.
    pub fn push_marker(&mut self, m: AppMarker) {
        self.out.markers.push(m);
        if let Some(kind) = marker_event(m.kind) {
            let t = self.rel(m.t_us as f64);
            self.out.data.events.push(EventRow { t_us: t, kind });
        }
    }

    /// Everything learned so far, rows included.
    pub fn state(&self) -> &Ingested {
        &self.out
    }

    /// Takes the rows produced since the last call, leaving the counters.
    pub fn take_rows(&mut self) -> SessionData {
        std::mem::take(&mut self.out.data)
    }

    /// Ends the pass: sorts the rows and returns everything.
    pub fn finish(mut self) -> Ingested {
        let data = &mut self.out.data;
        data.imu.sort_by_key(|r| r.t_us);
        data.mag.sort_by_key(|r| r.t_us);
        data.events.sort_by_key(|r| r.t_us);
        self.out
    }

    fn rel(&self, t_us: f64) -> i64 {
        (t_us - self.zero as f64).round() as i64
    }

    fn note_time(&mut self, t_us: f64) {
        let t = t_us.max(0.0) as u64;
        self.out.last_t_us = Some(self.out.last_t_us.map_or(t, |l| l.max(t)));
    }

    /// Applies the sequence rules; returns the packet start time when new.
    fn accept(&mut self, end: End, seq: u32, t_us: u64, n: usize, period: f64) -> bool {
        if self.out.link.on_packet(end, seq) == Seen::Duplicate {
            self.out.duplicates += 1;
            return false;
        }
        let start = t_us as f64;
        if let Some((last_seq, last_end)) = self.last[end.index()]
            && seq > last_seq + 1
        {
            self.out.data.events.push(EventRow {
                t_us: self.rel(last_end),
                kind: EventKind::GapStart,
            });
            self.out.data.events.push(EventRow {
                t_us: self.rel(start),
                kind: EventKind::GapEnd,
            });
        }
        let after = start + n as f64 * period;
        // A retransmission filling an older hole must not move the frontier back.
        if self.last[end.index()].is_none_or(|(s, _)| seq > s) {
            self.last[end.index()] = Some((seq, after));
        }
        self.note_time(after - period);
        true
    }

    fn message(&mut self, msg: Message) {
        match msg {
            Message::DeviceInfo(info) => {
                self.out.device_info.get_or_insert(info);
                if let Some(first) = self.boot {
                    if first != info.boot_id {
                        self.out.interrupted = true;
                    }
                } else {
                    self.boot = Some(info.boot_id);
                    self.out.link.on_boot(info.boot_id);
                }
            }
            Message::ImuPacket(p) => {
                let period = period_us(p.odr_hz_x100, f64::from(IMU_ODR_HZ));
                if !self.accept(p.end, p.seq, p.t_us, p.samples.len(), period) {
                    return;
                }
                let clipped_packet = p.clipping != 0;
                for (i, raw) in p.samples.iter().enumerate() {
                    let (a, g) = self.cal.imu_to_body(p.end, *raw);
                    let saturated = raw.iter().any(|v| *v == i16::MAX || *v == i16::MIN);
                    self.out.data.imu.push(ImuRow {
                        t_us: self.rel(p.t_us as f64 + i as f64 * period),
                        end: p.end,
                        raw: Some(*raw),
                        accel: a.into(),
                        gyro: g.into(),
                        clipped: clipped_packet || saturated,
                    });
                }
            }
            Message::MagPacket(p) => {
                let period = period_us(p.odr_hz_x100, f64::from(MAG_ODR_HZ_QMC));
                if !self.accept(p.end, p.seq, p.t_us, p.samples.len(), period) {
                    return;
                }
                for (i, raw) in p.samples.iter().enumerate() {
                    self.out.data.mag.push(MagRow {
                        t_us: self.rel(p.t_us as f64 + i as f64 * period),
                        end: p.end,
                        raw: Some(*raw),
                        field_ut: self.cal.mag_to_body(p.end, *raw).into(),
                        overflow: p.status & mag_status::OVERFLOW != 0,
                    });
                }
            }
            Message::ButtonEvent(b) => {
                let kind = match b.kind {
                    ButtonKind::PressStart => EventKind::PressStart,
                    ButtonKind::PressEnd => EventKind::PressEnd,
                };
                self.out.data.events.push(EventRow {
                    t_us: self.rel(b.t_us as f64),
                    kind,
                });
                self.note_time(b.t_us as f64);
            }
            Message::Gap(g) => {
                self.out.link.on_gap(&g);
                self.out.gaps.push(g);
            }
            _ => {}
        }
    }
}

/// Reads the records of an `.sbo` file into calibrated rows.
pub fn ingest(records: &[Record], cal: &Calibration, zero: ZeroPoint) -> Ingested {
    let zero_t_us = match zero {
        ZeroPoint::At(t) => t,
        ZeroPoint::Auto => {
            let marker = records.iter().find_map(|r| match r {
                Record::Marker(m) if m.kind == MarkerKind::SessionZero => Some(m.t_us),
                _ => None,
            });
            marker
                .or_else(|| {
                    records.iter().find_map(|r| match r {
                        Record::WireFrame(b) => match decode(b) {
                            Ok((_, Message::ImuPacket(p))) => Some(p.t_us),
                            Ok((_, Message::MagPacket(p))) => Some(p.t_us),
                            _ => None,
                        },
                        _ => None,
                    })
                })
                .unwrap_or(0)
        }
    };
    let mut pass = Ingestor::new(cal.clone(), zero_t_us);
    for record in records {
        if pass.out.interrupted {
            break;
        }
        match record {
            Record::WireFrame(bytes) => {
                pass.push_frame(bytes);
            }
            Record::Marker(m) => pass.push_marker(*m),
        }
    }
    pass.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sbo::{SboHeader, SboWriter, scan};
    use crate::synth::{SimConfig, Trajectory, simulate};
    use shirotaru_proto::{ButtonEvent, FirmwareVersion, FittedPins, MagInfo, Topology, encode};

    fn frame(msg: &Message) -> Vec<u8> {
        let mut buf = [0u8; 200];
        let n = encode(msg, &mut buf).unwrap();
        buf[..n].to_vec()
    }

    fn records(msgs: &[Message]) -> Vec<Record> {
        msgs.iter().map(|m| Record::WireFrame(frame(m))).collect()
    }

    fn info(boot_id: u32) -> Message {
        Message::DeviceInfo(DeviceInfo {
            proto_major: 1,
            proto_minor: 0,
            fw_version: FirmwareVersion::default(),
            boot_id,
            topology: Topology::Single,
            pins: FittedPins::default(),
            stick_id: 1,
            gateway_mac: [0; 6],
            follower: None,
            imu_who_am_i: [0x6A; 2],
            mag: [MagInfo::default(); 2],
            imu_odr_hz: 104,
            accel_range_g: 16,
            gyro_range_dps: 2000,
            i2c_switch: false,
            ring_capacity_bytes: 0,
            pairing_open: false,
        })
    }

    fn sim_messages(seconds: f64) -> Vec<Message> {
        let out = simulate(&Trajectory::tumble(), &SimConfig::ideal(seconds));
        let mut msgs = vec![info(5)];
        msgs.extend(out.packetize(5, 1));
        msgs
    }

    #[test]
    fn frames_become_calibrated_rows_with_rebuilt_sample_times() {
        let cal = Calibration::standard();
        let msgs = sim_messages(2.0);
        let ing = ingest(&records(&msgs), &cal, ZeroPoint::Auto);
        assert_eq!(ing.data.imu.len(), 2 * 208);
        assert_eq!(ing.data.mag.len(), 2 * 100);
        assert!(ing.data.check_monotonic().is_ok());
        assert_eq!(ing.zero_t_us, 0);
        assert_eq!(
            (ing.duplicates, ing.bad_frames, ing.unknown_messages),
            (0, 0, 0)
        );
        assert!(ing.device_info.is_some() && !ing.interrupted);
        // Times follow the estimated ODR (104 Hz) within a microsecond or so.
        let red: Vec<&ImuRow> = ing.data.imu_of(End::Red).collect();
        let step = (red[1].t_us - red[0].t_us) as f64;
        assert!((step - 9615.0).abs() < 2.0, "{step}");
        // The same session straight from the simulator gives the same values.
        let direct = simulate(&Trajectory::tumble(), &SimConfig::ideal(2.0)).to_session(&cal);
        assert_eq!(ing.data.imu[100].raw, direct.imu[100].raw);
        assert!(ing.link.contiguous(End::Red).is_some());
        assert!(ing.last_t_us.unwrap() > 1_900_000);
        assert!(ing.data.gap_intervals().is_empty());
    }

    #[test]
    fn duplicates_are_dropped_and_missing_packets_become_gaps() {
        let cal = Calibration::standard();
        let msgs = sim_messages(2.0);
        let mut with_dups = msgs.clone();
        with_dups.insert(10, msgs[9].clone());
        with_dups.insert(11, msgs[9].clone());
        let ing = ingest(&records(&with_dups), &cal, ZeroPoint::Auto);
        assert_eq!(ing.duplicates, 2);
        let clean = ingest(&records(&msgs), &cal, ZeroPoint::Auto);
        assert_eq!(ing.data, clean.data);

        // Drop three consecutive red packets (the counter is shared by IMU
        // and magnetometer packets) in the middle.
        let seq_of = |m: &Message| match m {
            Message::ImuPacket(p) => Some((p.end, p.seq, true)),
            Message::MagPacket(p) => Some((p.end, p.seq, false)),
            _ => None,
        };
        let lost =
            |m: &Message| seq_of(m).is_some_and(|(e, s, _)| e == End::Red && (10..13).contains(&s));
        let lossy: Vec<Message> = msgs.iter().filter(|m| !lost(m)).cloned().collect();
        let dropped_imu = msgs
            .iter()
            .filter(|m| lost(m) && seq_of(m).unwrap().2)
            .count();
        assert_eq!(msgs.len() - lossy.len(), 3);
        let ing = ingest(&records(&lossy), &cal, ZeroPoint::Auto);
        let gaps = ing.data.gap_intervals();
        assert_eq!(gaps.len(), 1, "{:?}", ing.data.events);
        let (a, b) = gaps[0];
        assert!(b > a, "the gap has a length: {}", b - a);
        assert_eq!(ing.data.imu.len(), clean.data.imu.len() - 5 * dropped_imu);

        // A retransmission arriving late fills the hole without moving the frontier.
        let mut late = lossy.clone();
        late.extend(
            msgs.iter()
                .filter(|m| seq_of(m).is_some_and(|(e, s, _)| e == End::Red && s == 11))
                .cloned(),
        );
        let ing = ingest(&records(&late), &cal, ZeroPoint::Auto);
        let refilled_imu =
            usize::from(msgs.iter().any(|m| seq_of(m) == Some((End::Red, 11, true))));
        assert_eq!(
            ing.data.imu.len(),
            clean.data.imu.len() - 5 * (dropped_imu - refilled_imu)
        );
        assert!(
            ing.data.imu.windows(2).all(|w| w[0].t_us <= w[1].t_us),
            "rows are re-sorted"
        );
    }

    #[test]
    fn explicit_gaps_buttons_and_markers_become_events() {
        let cal = Calibration::standard();
        let mut msgs = sim_messages(1.0);
        msgs.push(Message::ButtonEvent(ButtonEvent {
            kind: ButtonKind::PressStart,
            t_us: 500_000,
            seq: 0,
        }));
        msgs.push(Message::ButtonEvent(ButtonEvent {
            kind: ButtonKind::PressEnd,
            t_us: 650_000,
            seq: 1,
        }));
        msgs.push(Message::Gap(Gap {
            end: End::Blue,
            start_seq: 1000,
            end_seq: 1005,
        }));
        let mut recs = records(&msgs);
        recs.push(Record::Marker(AppMarker::new(
            MarkerKind::SessionZero,
            100_000,
        )));
        recs.push(Record::Marker(AppMarker::new(MarkerKind::ReZero, 800_000)));
        recs.push(Record::Marker(AppMarker::new(
            MarkerKind::HeadingDegradedStart,
            810_000,
        )));
        recs.push(Record::Marker(AppMarker::new(
            MarkerKind::ReferencePauseStart,
            820_000,
        )));
        let ing = ingest(&recs, &cal, ZeroPoint::Auto);
        assert_eq!(ing.zero_t_us, 100_000, "the first session_zero marker");
        let kinds: Vec<(i64, EventKind)> =
            ing.data.events.iter().map(|e| (e.t_us, e.kind)).collect();
        assert_eq!(
            kinds,
            vec![
                (0, EventKind::SessionZero),
                (400_000, EventKind::PressStart),
                (550_000, EventKind::PressEnd),
                (700_000, EventKind::ReZero),
            ]
        );
        assert_eq!(
            ing.markers.len(),
            4,
            "non-CSV markers are kept for the metadata"
        );
        assert_eq!(ing.gaps.len(), 1);
        assert!(ing.link.contiguous(End::Blue).is_some());
        let explicit = ingest(&recs, &cal, ZeroPoint::At(0));
        assert_eq!(explicit.zero_t_us, 0);
        assert_eq!(explicit.data.imu[0].t_us, 0);
        assert!(
            ing.data.imu[0].t_us < 0,
            "samples before session-zero have negative times"
        );
    }

    #[test]
    fn garbage_unknown_messages_and_mid_session_reboots_are_handled() {
        let cal = Calibration::standard();
        let msgs = sim_messages(1.0);
        let mut recs = records(&msgs);
        recs.insert(3, Record::WireFrame(vec![1, 2, 3]));
        recs.insert(4, Record::WireFrame(vec![0xFF; 9]));
        // A frame of a future message type: valid CRC, variant index 99.
        let mut future = vec![
            shirotaru_proto::PROTO_MAJOR,
            shirotaru_proto::PROTO_MINOR,
            99,
        ];
        let crc = shirotaru_proto::crc16(&future);
        future.extend_from_slice(&crc.to_le_bytes());
        recs.insert(5, Record::WireFrame(future));
        let ing = ingest(&recs, &cal, ZeroPoint::Auto);
        assert_eq!(ing.bad_frames, 2);
        assert_eq!(ing.unknown_messages, 1);
        assert!(!ing.interrupted);

        let before = ingest(&records(&msgs), &cal, ZeroPoint::Auto)
            .data
            .imu
            .len();
        let mut rebooted = records(&msgs);
        let at = rebooted.len() / 2;
        rebooted.insert(at, Record::WireFrame(frame(&info(6))));
        let ing = ingest(&rebooted, &cal, ZeroPoint::Auto);
        assert!(ing.interrupted);
        assert!(
            ing.data.imu.len() < before,
            "frames after the reboot belong to another epoch"
        );
        // Same boot repeated is fine.
        let mut again = records(&msgs);
        again.insert(at, Record::WireFrame(frame(&info(5))));
        assert!(!ingest(&again, &cal, ZeroPoint::Auto).interrupted);
        // Nothing to ingest.
        let empty = ingest(&[], &cal, ZeroPoint::Auto);
        assert!(empty.data.is_empty() && empty.last_t_us.is_none() && empty.zero_t_us == 0);
    }

    #[test]
    fn packets_without_odr_use_nominal_rates_and_flags_carry_over() {
        let cal = Calibration::standard();
        let mut msgs = sim_messages(0.5);
        for m in &mut msgs {
            match m {
                Message::ImuPacket(p) => {
                    p.odr_hz_x100 = 0;
                    p.clipping = 1;
                }
                Message::MagPacket(p) => {
                    p.odr_hz_x100 = 0;
                    p.status = mag_status::OVERFLOW;
                }
                _ => {}
            }
        }
        let ing = ingest(&records(&msgs), &cal, ZeroPoint::Auto);
        let red: Vec<&ImuRow> = ing.data.imu_of(End::Red).collect();
        assert!((red[1].t_us - red[0].t_us) as f64 - 9615.0 < 2.0);
        assert!(ing.data.imu.iter().all(|r| r.clipped));
        assert!(ing.data.mag.iter().all(|r| r.overflow));
        let mags: Vec<&MagRow> = ing.data.mag_of(End::Blue).collect();
        assert!(((mags[1].t_us - mags[0].t_us) as f64 - 20_000.0).abs() < 2.0);
    }

    #[test]
    fn gap_markers_other_messages_and_repeated_magnetometer_packets() {
        let cal = Calibration::standard();
        let msgs = sim_messages(0.5);
        let first_mag = msgs
            .iter()
            .find(|m| matches!(m, Message::MagPacket(_)))
            .unwrap()
            .clone();
        let mut ordered = vec![
            Message::Battery(shirotaru_proto::Battery::default()),
            first_mag.clone(),
            first_mag,
        ];
        ordered.extend(
            msgs.iter()
                .filter(|m| !matches!(m, Message::DeviceInfo(_)))
                .cloned(),
        );
        let mut recs = records(&ordered);
        recs.push(Record::Marker(AppMarker::new(
            MarkerKind::GapStart,
            100_000,
        )));
        recs.push(Record::Marker(AppMarker::new(MarkerKind::GapEnd, 200_000)));
        let ing = ingest(&recs, &cal, ZeroPoint::Auto);
        // The two extra copies, and an older packet that arrives after the
        // counter was anchored at a later number.
        assert!(ing.duplicates >= 2, "{}", ing.duplicates);
        assert!(ing.device_info.is_none());
        assert!(ing.data.gap_intervals().contains(&(
            100_000 - ing.zero_t_us as i64,
            200_000 - ing.zero_t_us as i64
        )));
        assert_eq!(
            ing.zero_t_us, 0,
            "the zero comes from the first packet, past the battery frame"
        );
    }

    #[test]
    fn a_file_written_and_scanned_ingests_identically() {
        let header = SboHeader {
            session_id: "s".into(),
            started_at: "t".into(),
            device_info: None,
            calibration: Calibration::standard(),
            app_version: "0".into(),
        };
        let msgs = sim_messages(1.0);
        let mut w = SboWriter::new(Vec::new(), &header).unwrap();
        for m in &msgs {
            w.append_frame(&frame(m)).unwrap();
        }
        let bytes = w.into_inner();
        let s = scan(&bytes).unwrap();
        let a = ingest(&s.records, &header.calibration, ZeroPoint::Auto);
        let b = ingest(&records(&msgs), &header.calibration, ZeroPoint::Auto);
        assert_eq!(a.data, b.data);
    }

    #[test]
    fn the_streaming_ingestor_reports_each_frame_and_hands_out_rows_once() {
        let cal = Calibration::standard();
        let msgs = sim_messages(0.5);
        let mut ing = Ingestor::new(cal.clone(), 0);
        let mut imu_packets = 0;
        for m in &msgs {
            match ing.push_frame(&frame(m)) {
                FrameOutcome::Message(b) => {
                    assert_eq!(*b, *m);
                    imu_packets += usize::from(matches!(*b, Message::ImuPacket(_)));
                }
                other => panic!("{other:?}"),
            }
        }
        assert!(imu_packets > 0);
        assert_eq!(
            ing.push_frame(&[1, 2, 3]),
            FrameOutcome::Bad(shirotaru_proto::FrameError::TooShort)
        );
        let mut future = vec![
            shirotaru_proto::PROTO_MAJOR,
            shirotaru_proto::PROTO_MINOR,
            99,
        ];
        let crc = shirotaru_proto::crc16(&future);
        future.extend_from_slice(&crc.to_le_bytes());
        assert_eq!(ing.push_frame(&future), FrameOutcome::Unknown);
        ing.push_marker(AppMarker::new(MarkerKind::ReZero, 10_000));
        assert_eq!(
            (ing.state().bad_frames, ing.state().unknown_messages),
            (1, 1)
        );
        let rows = ing.take_rows();
        assert_eq!(rows.imu.len(), 2 * 52);
        assert!(ing.take_rows().is_empty(), "rows are handed out once");
        assert_eq!(ing.state().markers.len(), 1);
        assert!(ing.state().device_info.is_some());
        let done = ing.finish();
        assert!(done.data.is_empty());
    }
}
