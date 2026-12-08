//! The live session: one handle per connection, fed frame by frame
//! (plan.md Phase 2, "FFI bridge contract").
//!
//! Everything here is synchronous so a ~100 ms packet is parsed, fused and
//! scored in one call without an async hop.

use std::collections::VecDeque;

use flutter_rust_bridge::frb;
use nalgebra::Matrix3;
use shirotaru_fusion::button::{ButtonGestures, Gesture};
use shirotaru_fusion::calib::{Calibration, MagCalibration};
use shirotaru_fusion::drift::DriftEvent;
use shirotaru_fusion::floorzero::{FieldReference, FloorZeroInput, check_floor_zero};
use shirotaru_fusion::fuse::{FuseConfig, FusedSample, LiveFuser};
use shirotaru_fusion::ingest::{FrameOutcome, Ingestor};
use shirotaru_fusion::magnetics::{
    AxisSample, MIN_COVERAGE_BINS, axis_check, bin_of, fit_mag_calibration, sphere_bins,
};
use shirotaru_fusion::plane::{CueInterval, cue_interval};
use shirotaru_fusion::sbo::{AppMarker, MarkerKind, SboHeader, SboWriter};
use shirotaru_fusion::session::{ImuRow, MagRow};
use shirotaru_fusion::units::{GRAVITY, Vec3};
use shirotaru_proto::{
    Ack, DeviceInfo, End, FrameError, MAX_FRAME_LEN, Message, PROTO_MAJOR, encode,
};

use crate::api::types::*;
use crate::convert::*;
use crate::error::BridgeError;

/// Seconds of recent rows kept for the floor-zero checks.
const RECENT_S: f64 = 4.0;
/// Window handed to the floor-zero checks, seconds.
const FLOOR_ZERO_WINDOW_S: f64 = 1.0;
/// Most magnetometer samples a sweep keeps per end.
const SWEEP_MAX: usize = 20_000;
/// Stillness thresholds of the zero views (same as the floor-zero checks).
const STILL_OMEGA_RADPS: f64 = 1.5 * std::f64::consts::PI / 180.0;
const STILL_FORCE_FRACTION: f64 = 0.05;

#[frb(ignore)]
struct Recorder {
    writer: SboWriter<Vec<u8>>,
}

#[frb(ignore)]
#[derive(Default)]
struct Sweep {
    raw: [Vec<[i16; 3]>; 2],
    up: [Vec<Vec3>; 2],
}

/// The live session of one connection.
#[frb(opaque)]
pub struct LiveSessionHandle {
    cal: Calibration,
    cfg: FuseConfig,
    ingestor: Ingestor,
    fuser: LiveFuser,
    buttons: ButtonGestures,
    mode: LiveMode,
    device_info: Option<DeviceInfo>,
    rows_seen: bool,
    boot_changed_reported: bool,
    /// Gateway time (seconds) that counts as 0 in the results.
    epoch_s: Option<f64>,
    latest_us: u64,
    last_tracking: TrackingState,
    still_s: f64,
    recorder: Option<Recorder>,
    recent_imu: VecDeque<ImuRow>,
    recent_mag: VecDeque<MagRow>,
    /// Slowly averaged specific force per end, body frame, for the axis check.
    up_ema: [Option<Vec3>; 2],
    sweep: Option<Sweep>,
}

fn parse_cal(json: Option<String>) -> Result<Calibration, BridgeError> {
    match json {
        Some(j) if !j.trim().is_empty() => Ok(serde_json::from_str(&j)?),
        _ => Ok(Calibration::standard()),
    }
}

fn marker_kind(k: AppMarkerKind) -> MarkerKind {
    match k {
        AppMarkerKind::GapStart => MarkerKind::GapStart,
        AppMarkerKind::GapEnd => MarkerKind::GapEnd,
        AppMarkerKind::HeadingDegradedStart => MarkerKind::HeadingDegradedStart,
        AppMarkerKind::HeadingDegradedEnd => MarkerKind::HeadingDegradedEnd,
        AppMarkerKind::ReferencePauseStart => MarkerKind::ReferencePauseStart,
        AppMarkerKind::ReferencePauseEnd => MarkerKind::ReferencePauseEnd,
    }
}

/// The ranges and magnetometer scales of `info` on top of a stored calibration.
fn merge_device(cal: &Calibration, info: &DeviceInfo) -> Calibration {
    let from_device = Calibration::from_device_info(info);
    let mut out = cal.clone();
    out.accel_range_g = from_device.accel_range_g;
    out.gyro_range_dps = from_device.gyro_range_dps;
    out.mag_ut_per_lsb = from_device.mag_ut_per_lsb;
    out
}

impl LiveSessionHandle {
    fn rebuild(&mut self) {
        self.ingestor.set_calibration(self.cal.clone());
        self.fuser = LiveFuser::new(&self.cal, &self.cfg);
        self.epoch_s = None;
        self.last_tracking = TrackingState::NoPose;
        self.still_s = 0.0;
    }

    fn rel(&self, t_s: f64) -> f64 {
        t_s - self.epoch_s.unwrap_or(t_s)
    }

    fn append_marker(&mut self, marker: &AppMarker) -> Result<(), BridgeError> {
        if let Some(rec) = &mut self.recorder {
            rec.writer.append_marker(marker)?;
        }
        Ok(())
    }

    fn zero(&mut self, kind: MarkerKind) -> Result<ZeroMarker, BridgeError> {
        let record = self.fuser.zero_now().ok_or(BridgeError::NoPose)?;
        let t_s = self.fuser.last_time().ok_or(BridgeError::NoPose)?;
        let t_us = (t_s * 1e6).round().max(0.0) as u64;
        let field = record.field_room.map(|f| [f.x, f.y, f.z]);
        self.cal.yaw_offset_rad = record.yaw_offset_rad;
        self.cal.field_ref_ut = field;
        if kind == MarkerKind::SessionZero {
            self.epoch_s = Some(t_s);
        }
        let marker = AppMarker {
            kind,
            t_us,
            yaw_offset: Some(record.yaw_offset_rad as f32),
            field_ut: field.map(|f| f.map(|v| v as f32)),
        };
        self.append_marker(&marker)?;
        self.still_s = 0.0;
        Ok(ZeroMarker {
            t_us,
            yaw_offset_rad: record.yaw_offset_rad,
            field_ut: field.map(|f| f.to_vec()),
        })
    }

    fn remember_rows(&mut self, imu: &[ImuRow], mag: &[MagRow]) {
        for r in imu {
            self.recent_imu.push_back(*r);
            let force = Vec3::from(r.accel);
            if (force.norm() - GRAVITY).abs() < 0.15 * GRAVITY {
                let ema = self.up_ema[r.end.index()].get_or_insert(force);
                *ema += (force - *ema) * 0.05;
            }
        }
        for r in mag {
            self.recent_mag.push_back(*r);
        }
        let newest = self
            .recent_imu
            .back()
            .map(|r| r.t_us)
            .into_iter()
            .chain(self.recent_mag.back().map(|r| r.t_us))
            .max();
        if let Some(newest) = newest {
            let cutoff = newest - (RECENT_S * 1e6) as i64;
            while self.recent_imu.front().is_some_and(|r| r.t_us < cutoff) {
                self.recent_imu.pop_front();
            }
            while self.recent_mag.front().is_some_and(|r| r.t_us < cutoff) {
                self.recent_mag.pop_front();
            }
        }
        if let Some(sweep) = &mut self.sweep {
            for r in mag {
                let (Some(raw), Some(up)) = (r.raw, self.up_ema[r.end.index()]) else {
                    continue;
                };
                let i = r.end.index();
                if sweep.raw[i].len() < SWEEP_MAX {
                    sweep.raw[i].push(raw);
                    sweep.up[i].push(up.normalize());
                }
            }
        }
    }

    fn track_stillness(&mut self, samples: &[FusedSample]) {
        let mut previous = self.fuser_time_before(samples);
        for s in samples {
            let dt = previous.map_or(0.0, |p| (s.t_s - p).clamp(0.0, 0.1));
            previous = Some(s.t_s);
            let force_ok = s
                .f_centre
                .is_none_or(|f| (f.norm() - GRAVITY).abs() / GRAVITY < STILL_FORCE_FRACTION);
            if s.omega.norm() < STILL_OMEGA_RADPS && force_ok {
                self.still_s += dt;
            } else {
                self.still_s = 0.0;
            }
        }
    }

    fn fuser_time_before(&self, samples: &[FusedSample]) -> Option<f64> {
        samples.first().map(|s| s.t_s - 1.0 / 104.0)
    }

    fn drift_event(&self, t: f64, e: DriftEvent) -> LiveEvent {
        match e {
            DriftEvent::MagDisturbed { since, d } => LiveEvent::MagDisturbed {
                since_s: self.rel(since),
                d_ut: d,
            },
            DriftEvent::MagRecovered { at } => LiveEvent::MagRecovered {
                at_s: self.rel(at.max(t)),
            },
            DriftEvent::DriftSuspected { estimated_deg } => {
                LiveEvent::DriftSuspected { estimated_deg }
            }
            DriftEvent::DriftCleared => LiveEvent::DriftCleared,
        }
    }

    fn handle_message(&mut self, msg: &Message, events: &mut Vec<LiveEvent>) {
        match msg {
            Message::DeviceInfo(info) => {
                if self.device_info.is_none() && !self.rows_seen {
                    self.cal = merge_device(&self.cal, info);
                    self.rebuild();
                }
                self.device_info = Some(*info);
                events.push(LiveEvent::DeviceInfo(device_info_dto(info)));
            }
            Message::ButtonEvent(b) => {
                let gesture = self.buttons.on_event(b).map(|g| match g {
                    Gesture::Click => GestureDto::Click,
                    Gesture::LongPress => GestureDto::LongPress,
                });
                events.push(LiveEvent::Button {
                    edge: match b.kind {
                        shirotaru_proto::ButtonKind::PressStart => ButtonEdge::PressStart,
                        shirotaru_proto::ButtonKind::PressEnd => ButtonEdge::PressEnd,
                    },
                    t_us: b.t_us,
                    gesture,
                });
            }
            Message::Battery(b) => events.push(LiveEvent::Battery(battery_dto(b))),
            Message::Diagnostics(d) => events.push(LiveEvent::Diagnostics(diagnostics_dto(d))),
            Message::Gap(g) => events.push(LiveEvent::Gap {
                end: end_id(g.end),
                start_seq: g.start_seq,
                end_seq: g.end_seq,
            }),
            Message::PowerNotice(_) => events.push(LiveEvent::PowerNotice),
            Message::ConfigReport(c) => events.push(LiveEvent::ConfigReport(config_dto(c))),
            _ => {}
        }
    }
}

impl LiveSessionHandle {
    /// Creates the handle.
    ///
    /// `calibration_json` is the stored per-stick calibration (floor-zero
    /// rotation, gyro offsets, per-end magnetic calibration); `None` starts
    /// from the standard one. The gateway's full-scale ranges replace the
    /// ranges in it as soon as its `DeviceInfo` arrives.
    #[frb(sync)]
    pub fn new(
        calibration_json: Option<String>,
        mode: LiveMode,
        long_press_ms: u32,
    ) -> Result<LiveSessionHandle, BridgeError> {
        let cal = parse_cal(calibration_json)?;
        let cfg = FuseConfig::default();
        Ok(LiveSessionHandle {
            ingestor: Ingestor::new(cal.clone(), 0),
            fuser: LiveFuser::new(&cal, &cfg),
            cal,
            cfg,
            buttons: ButtonGestures::new(long_press_ms),
            mode,
            device_info: None,
            rows_seen: false,
            boot_changed_reported: false,
            epoch_s: None,
            latest_us: 0,
            last_tracking: TrackingState::NoPose,
            still_s: 0.0,
            recorder: None,
            recent_imu: VecDeque::new(),
            recent_mag: VecDeque::new(),
            up_ema: [None, None],
            sweep: None,
        })
    }

    /// Parses, fuses and scores one frame received from the gateway.
    ///
    /// A corrupted frame is not an error: it is counted and reported as
    /// [`FrameStatus::Bad`]. A frame from another protocol major version is,
    /// so the app can ask the user to update the firmware.
    #[frb(sync)]
    pub fn push_frame(&mut self, raw_bytes: Vec<u8>) -> Result<LiveStepResult, BridgeError> {
        let outcome = self.ingestor.push_frame(&raw_bytes);
        let (status, message) = match outcome {
            FrameOutcome::Message(m) => (FrameStatus::Ok, Some(*m)),
            FrameOutcome::Unknown => (FrameStatus::Unknown, None),
            FrameOutcome::Bad(FrameError::MajorMismatch(found)) => {
                return Err(BridgeError::ProtocolMismatch {
                    found,
                    expected: PROTO_MAJOR,
                });
            }
            FrameOutcome::Bad(_) => (FrameStatus::Bad, None),
        };
        let mut events = Vec::new();
        let mut result = LiveStepResult {
            frame: status,
            pose: None,
            tracking: self.last_tracking,
            events: Vec::new(),
            plane_errors: None,
            cue: None,
            still_s: self.still_s,
            mag_trust: None,
            mag_d_ut: None,
        };
        if status == FrameStatus::Bad {
            return Ok(result);
        }
        if let Some(rec) = &mut self.recorder {
            rec.writer.append_frame(&raw_bytes)?;
        }
        if self.ingestor.state().interrupted {
            if !self.boot_changed_reported {
                self.boot_changed_reported = true;
                events.push(LiveEvent::BootChanged);
            }
            result.events = events;
            return Ok(result);
        }
        if let Some(m) = &message {
            self.handle_message(m, &mut events);
        }
        if let Some(t) = self.ingestor.state().last_t_us {
            self.latest_us = self.latest_us.max(t);
        }
        if self.buttons.poll(self.latest_us).is_some() {
            events.push(LiveEvent::LongPressReached);
        }

        let rows = self.ingestor.take_rows();
        self.rows_seen |= !rows.imu.is_empty();
        self.remember_rows(&rows.imu, &rows.mag);
        let out = self.fuser.push(&rows);
        if let Some(first) = out.samples.first() {
            self.epoch_s.get_or_insert(first.t_s);
        }
        self.track_stillness(&out.samples);
        for (t, e) in out.events {
            events.push(self.drift_event(t, e));
        }
        if let Some(last) = out.samples.last() {
            let epoch = self.epoch_s.unwrap_or(last.t_s);
            result.pose = Some(pose_dto(last, epoch));
            self.last_tracking = tracking_of(last.ends);
            result.mag_trust = last.mag.map(|m| m.trust);
            result.mag_d_ut = last.mag.map(|m| m.d);
            if let LiveMode::Drill(drill) = self.mode
                && self.last_tracking == TrackingState::Ok
            {
                let target = target_of(&drill);
                let (errors, mask, dto) = errors_dto(&target, &last.q);
                result.cue = Some(
                    match cue_interval(
                        errors.worst_used(mask),
                        drill.margin_pct,
                        drill.min_interval_ms,
                    ) {
                        CueInterval::Silence => CueCommand::Silence,
                        CueInterval::Every(ms) => CueCommand::Every(ms),
                    },
                );
                result.plane_errors = Some(dto);
            }
        }
        result.tracking = self.last_tracking;
        result.still_s = self.still_s;
        result.events = events;
        Ok(result)
    }

    /// The cumulative ACK frame to write to the gateway (roughly every
    /// 500 ms), or `None` before any packet arrived.
    #[frb(sync)]
    pub fn build_ack(&self, nonce: u32) -> Result<Option<Vec<u8>>, BridgeError> {
        let Some(ack) = self.ingestor.state().link.ack(nonce) else {
            return Ok(None);
        };
        Ok(Some(encode_message(&Message::Ack(Ack { ..ack }))?))
    }

    /// Changes what the session scores.
    #[frb(sync)]
    pub fn set_mode(&mut self, mode: LiveMode) {
        self.mode = mode;
    }

    /// Changes the long-press threshold.
    #[frb(sync)]
    pub fn set_long_press_ms(&mut self, ms: u32) {
        self.buttons.set_long_press_ms(ms);
    }

    /// Sets yaw = 0 here, stores the local field and resets the drift
    /// accumulator. Append the returned marker to the session file (done
    /// automatically while recording).
    #[frb(sync)]
    pub fn mark_session_zero(&mut self) -> Result<ZeroMarker, BridgeError> {
        self.zero(MarkerKind::SessionZero)
    }

    /// As [`Self::mark_session_zero`] during a session, without moving time 0.
    #[frb(sync)]
    pub fn mark_rezero(&mut self) -> Result<ZeroMarker, BridgeError> {
        self.zero(MarkerKind::ReZero)
    }

    /// Writes an app-side marker (gaps, degraded heading, kata pauses) at the
    /// newest gateway time.
    #[frb(sync)]
    pub fn mark(&mut self, kind: AppMarkerKind) -> Result<(), BridgeError> {
        let marker = AppMarker::new(marker_kind(kind), self.latest_us);
        self.append_marker(&marker)
    }

    /// Runs the five §2.2 acceptance checks on the last second of data.
    #[frb(sync)]
    pub fn check_floor_zero(
        &self,
        pointing_confirmed: bool,
        previous: Option<FieldReferenceDto>,
    ) -> FloorZeroCheckResult {
        let newest = self.recent_imu.back().map_or(0, |r| r.t_us);
        let cutoff = newest - (FLOOR_ZERO_WINDOW_S * 1e6) as i64;
        let imu = |end: End| -> Vec<ImuRow> {
            self.recent_imu
                .iter()
                .filter(|r| r.end == end && r.t_us >= cutoff)
                .copied()
                .collect()
        };
        let mag = |end: End| -> Vec<MagRow> {
            self.recent_mag
                .iter()
                .filter(|r| r.end == end && r.t_us >= cutoff)
                .copied()
                .collect()
        };
        let (ir, ib, mr, mb) = (imu(End::Red), imu(End::Blue), mag(End::Red), mag(End::Blue));
        let result = check_floor_zero(&FloorZeroInput {
            imu: [&ir, &ib],
            mag: [&mr, &mb],
            mag_calibrated: [
                self.cal.mag_calibrated(End::Red),
                self.cal.mag_calibrated(End::Blue),
            ],
            pointing_confirmed,
            previous: previous.map(|p| FieldReference {
                field_body: Vec3::from_column_slice(&p.field_body[..3.min(p.field_body.len())]),
                magnitude_ut: p.magnitude_ut,
                dip_deg: p.dip_deg,
            }),
        });
        FloorZeroCheckResult {
            outcomes: result
                .outcomes
                .iter()
                .map(|o| FloorZeroOutcome {
                    check: check_kind(o.check),
                    status: check_status(o.status),
                    message: o.message.clone(),
                    value: o.value,
                })
                .collect(),
            passed: result.passed,
            body_to_room: result
                .body_to_room
                .map(|q| shirotaru_fusion::calib::quat_to_array(&q).to_vec()),
            gyro_offsets: result
                .gyro_offsets
                .iter()
                .flat_map(|v| [v.x, v.y, v.z])
                .collect(),
            field: result.field.as_ref().map(field_ref_dto),
        }
    }

    /// Stores a passed floor-zero: the body-to-room rotation and the first
    /// gyro offsets per end. Resets the fusion state.
    #[frb(sync)]
    pub fn set_floor_zero(
        &mut self,
        body_to_room: Vec<f64>,
        gyro_offsets: Vec<f64>,
    ) -> Result<(), BridgeError> {
        self.require_idle()?;
        if body_to_room.len() != 4 || gyro_offsets.len() != 6 {
            return Err(BridgeError::InvalidInput(
                "expected 4 quaternion and 6 gyro offset values".into(),
            ));
        }
        self.cal.floor_zero = [
            body_to_room[0],
            body_to_room[1],
            body_to_room[2],
            body_to_room[3],
        ];
        self.cal.gyro_offset_radps = [
            [gyro_offsets[0], gyro_offsets[1], gyro_offsets[2]],
            [gyro_offsets[3], gyro_offsets[4], gyro_offsets[5]],
        ];
        self.rebuild();
        Ok(())
    }

    /// Stores (or clears) the magnetic calibration of one end. Resets the
    /// fusion state.
    #[frb(sync)]
    pub fn set_mag_calibration(
        &mut self,
        end: EndId,
        calibration_json: Option<String>,
    ) -> Result<(), BridgeError> {
        self.require_idle()?;
        self.cal.mag[wire_end(end).index()] = match calibration_json {
            Some(j) => Some(serde_json::from_str::<MagCalibration>(&j)?),
            None => None,
        };
        self.rebuild();
        Ok(())
    }

    /// The calibration in force, as JSON.
    #[frb(sync)]
    pub fn calibration_json(&self) -> String {
        serde_json::to_string(&self.cal).unwrap_or_default()
    }

    /// The gateway description, once received.
    #[frb(sync)]
    pub fn device_info(&self) -> Option<DeviceInfoDto> {
        self.device_info.as_ref().map(device_info_dto)
    }

    /// Starts the magnetic sweep: raw samples of both ends are collected.
    #[frb(sync)]
    pub fn start_mag_sweep(&mut self) {
        self.sweep = Some(Sweep::default());
    }

    /// Stops collecting and drops the samples.
    #[frb(sync)]
    pub fn cancel_mag_sweep(&mut self) {
        self.sweep = None;
    }

    /// Live coverage of both ends for the wizard.
    #[frb(sync)]
    pub fn mag_sweep_progress(&self) -> MagSweepProgress {
        let end = |end: End| {
            let samples = self
                .sweep
                .as_ref()
                .map_or(&[][..], |s| &s.raw[end.index()][..]);
            let (visited, count) = sweep_bins(samples);
            EndSweep {
                end: end_id(end),
                samples: samples.len() as u32,
                coverage_bins: count as u32,
                visited_dirs: visited,
            }
        };
        MagSweepProgress {
            red: end(End::Red),
            blue: end(End::Blue),
            required_bins: MIN_COVERAGE_BINS as u32,
        }
    }

    /// Fits both ends from the sweep and runs the axis check.
    #[frb(sync)]
    pub fn fit_mag_calibration(&self) -> Result<MagCalResult, BridgeError> {
        let sweep = self
            .sweep
            .as_ref()
            .ok_or_else(|| BridgeError::Calibration("no sweep was started".into()))?;
        let fit_end = |end: End| fit_one(end, sweep, &self.cal);
        Ok(MagCalResult {
            red: fit_end(End::Red),
            blue: fit_end(End::Blue),
        })
    }

    /// Opens a recording: returns the `.sbo` header bytes to write first.
    /// Frames and markers pushed from now on are collected for
    /// [`Self::take_recorded_bytes`].
    #[frb(sync)]
    pub fn begin_recording(
        &mut self,
        session_id: String,
        started_at: String,
        app_version: String,
    ) -> Result<Vec<u8>, BridgeError> {
        if self.recorder.is_some() {
            return Err(BridgeError::AlreadyRecording);
        }
        let header = SboHeader {
            session_id,
            started_at,
            device_info: self.device_info,
            calibration: self.cal.clone(),
            app_version,
        };
        let mut writer = SboWriter::new(Vec::new(), &header)?;
        let head = std::mem::take(writer.get_mut());
        self.recorder = Some(Recorder { writer });
        Ok(head)
    }

    /// The bytes to append to the `.sbo` file since the last call; call about
    /// once a second while recording.
    #[frb(sync)]
    pub fn take_recorded_bytes(&mut self) -> Result<Vec<u8>, BridgeError> {
        let rec = self.recorder.as_mut().ok_or(BridgeError::NotRecording)?;
        Ok(std::mem::take(rec.writer.get_mut()))
    }

    /// Closes the recording and returns the remaining bytes.
    #[frb(sync)]
    pub fn end_recording(&mut self) -> Result<Vec<u8>, BridgeError> {
        let mut rec = self.recorder.take().ok_or(BridgeError::NotRecording)?;
        Ok(std::mem::take(rec.writer.get_mut()))
    }

    /// Whether a recording is open.
    #[frb(sync)]
    pub fn is_recording(&self) -> bool {
        self.recorder.is_some()
    }

    fn require_idle(&self) -> Result<(), BridgeError> {
        if self.recorder.is_some() {
            Err(BridgeError::AlreadyRecording)
        } else {
            Ok(())
        }
    }
}

/// Encodes a message as a frame.
pub(crate) fn encode_message(msg: &Message) -> Result<Vec<u8>, BridgeError> {
    let mut buf = [0u8; MAX_FRAME_LEN];
    let n = encode(msg, &mut buf)
        .map_err(|e| BridgeError::InvalidInput(format!("cannot encode frame: {e:?}")))?;
    Ok(buf[..n].to_vec())
}

/// Visited bins of the 26 for the raw samples collected so far, using the
/// centre of the observed extent as a stand-in for the hard-iron offset.
fn sweep_bins(samples: &[[i16; 3]]) -> (Vec<f64>, usize) {
    if samples.is_empty() {
        return (Vec::new(), 0);
    }
    let mut lo = [i16::MAX; 3];
    let mut hi = [i16::MIN; 3];
    for s in samples {
        for a in 0..3 {
            lo[a] = lo[a].min(s[a]);
            hi[a] = hi[a].max(s[a]);
        }
    }
    let centre = Vec3::new(
        (f64::from(lo[0]) + f64::from(hi[0])) / 2.0,
        (f64::from(lo[1]) + f64::from(hi[1])) / 2.0,
        (f64::from(lo[2]) + f64::from(hi[2])) / 2.0,
    );
    let bins = sphere_bins();
    let mut seen = vec![false; bins.len()];
    for s in samples {
        let v = Vec3::new(f64::from(s[0]), f64::from(s[1]), f64::from(s[2])) - centre;
        if v.norm() > 1e-9 {
            seen[bin_of(&bins, &v.normalize())] = true;
        }
    }
    let visited: Vec<f64> = bins
        .iter()
        .zip(&seen)
        .filter(|(_, s)| **s)
        .flat_map(|(b, _)| [b.x, b.y, b.z])
        .collect();
    (visited, seen.iter().filter(|s| **s).count())
}

fn fit_one(end: End, sweep: &Sweep, cal: &Calibration) -> MagFitDto {
    let i = end.index();
    let raw = &sweep.raw[i];
    let k = cal.mag_ut_per_lsb[i];
    let failed = |error: String| MagFitDto {
        end: end_id(end),
        calibration_json: None,
        quality: None,
        error: Some(error),
        axis_mapping: None,
        axis_confident: None,
    };
    let fit = match fit_mag_calibration(end, raw, k) {
        Ok(f) => f,
        Err(e) => return failed(e.to_string()),
    };
    let mut calibration = fit.calibration.clone();

    // Axis check: pair each calibrated sensor-frame field with the gravity
    // direction seen at the same time, in the body frame.
    let h = Vec3::from(calibration.hard_iron);
    let s = Matrix3::from_fn(|r, c| calibration.soft_iron[r][c]);
    let pairs: Vec<AxisSample> = raw
        .iter()
        .zip(&sweep.up[i])
        .map(|(r, up)| AxisSample {
            field_sensor: s
                * (Vec3::new(f64::from(r[0]), f64::from(r[1]), f64::from(r[2])) - h)
                * k,
            up_body: *up,
        })
        .collect();
    let axis = axis_check(&pairs);
    if let Some(a) = &axis
        && a.confident
    {
        calibration.r_sm = a.best;
    }
    MagFitDto {
        end: end_id(end),
        calibration_json: serde_json::to_string(&calibration).ok(),
        quality: Some(MagQualityDto {
            coverage_bins: fit.quality.coverage_bins as u32,
            spread_pct: fit.quality.spread_pct,
            condition_number: fit.quality.condition_number,
            field_ut: fit.quality.field_ut,
            passes: fit.quality.passes,
        }),
        error: None,
        axis_mapping: axis
            .as_ref()
            .map(|a| a.best.iter().flatten().copied().collect()),
        axis_confident: axis.as_ref().map(|a| a.confident),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::analysis::open_session;
    use crate::testkit::*;
    use shirotaru_fusion::sbo::{Record, scan};
    use shirotaru_fusion::synth::{SimConfig, Trajectory};
    use shirotaru_fusion::units::Quat;
    use shirotaru_proto::{ButtonEvent, ButtonKind, Gap, decode};

    fn still() -> Trajectory {
        Trajectory::still(Quat::identity())
    }

    fn poses(results: &[LiveStepResult]) -> Vec<&PoseDto> {
        results.iter().filter_map(|r| r.pose.as_ref()).collect()
    }

    #[test]
    fn frames_become_poses_events_and_an_ack() {
        let mut h = calibrated_handle(LiveMode::Free);
        let results = feed(
            &mut h,
            &frames(&Trajectory::tumble(), &SimConfig::ideal(6.0)),
        );
        let p = poses(&results);
        assert!(
            p.len() > 50,
            "one pose per packet that completed samples: {}",
            p.len()
        );
        assert!(p.windows(2).all(|w| w[1].t_s >= w[0].t_s));
        let last = results.iter().rev().find(|r| r.pose.is_some()).unwrap();
        assert_eq!(last.tracking, TrackingState::Ok);
        assert_eq!(last.pose.as_ref().unwrap().ends, EndsUsedDto::Both);
        assert!(
            last.plane_errors.is_none() && last.cue.is_none(),
            "free mode"
        );
        let infos = results
            .iter()
            .flat_map(|r| &r.events)
            .filter(|e| matches!(e, LiveEvent::DeviceInfo(_)))
            .count();
        assert_eq!(infos, 1);
        assert_eq!(h.device_info().unwrap().firmware, "0.3.1");

        let ack = h.build_ack(77).unwrap().expect("packets arrived");
        match decode(&ack).unwrap().1 {
            Message::Ack(a) => {
                assert_eq!((a.nonce, a.boot_id), (77, 5));
                assert!(a.red.is_some() && a.blue.is_some());
            }
            other => panic!("{other:?}"),
        }
        assert!(
            handle().build_ack(1).unwrap().is_none(),
            "nothing received yet"
        );
    }

    #[test]
    fn bad_unknown_and_foreign_frames_are_told_apart() {
        let mut h = handle();
        let r = h.push_frame(vec![1, 2, 3]).unwrap();
        assert_eq!(r.frame, FrameStatus::Bad);
        assert!(r.pose.is_none() && r.events.is_empty());

        let mut corrupted = frame(&Message::Battery(Default::default()));
        let n = corrupted.len();
        corrupted[n - 1] ^= 0xFF;
        assert_eq!(h.push_frame(corrupted).unwrap().frame, FrameStatus::Bad);

        let mut future = vec![
            shirotaru_proto::PROTO_MAJOR,
            shirotaru_proto::PROTO_MINOR,
            99,
        ];
        let crc = shirotaru_proto::crc16(&future);
        future.extend_from_slice(&crc.to_le_bytes());
        assert_eq!(h.push_frame(future).unwrap().frame, FrameStatus::Unknown);

        let mut foreign = frame(&Message::Battery(Default::default()));
        foreign[0] = 9;
        let n = foreign.len();
        let crc = shirotaru_proto::crc16(&foreign[..n - 2]);
        foreign[n - 2..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(
            h.push_frame(foreign).unwrap_err(),
            BridgeError::ProtocolMismatch {
                found: 9,
                expected: 1
            }
        );
    }

    #[test]
    fn other_messages_surface_as_events() {
        let mut h = handle();
        let msgs = [
            Message::Battery(shirotaru_proto::Battery {
                reading: Some(shirotaru_proto::BatteryReading {
                    millivolts: 3900,
                    soc_pct: 61,
                }),
                charging: Some(false),
            }),
            Message::Diagnostics(shirotaru_proto::Diagnostics {
                dropped_packets: 3,
                sync: Some(shirotaru_proto::SyncDiagnostics {
                    residual_us: -12,
                    missed_beacons: 2,
                }),
                ..Default::default()
            }),
            Message::Gap(Gap {
                end: End::Blue,
                start_seq: 4,
                end_seq: 9,
            }),
            Message::PowerNotice(shirotaru_proto::PowerNotice {
                reason: shirotaru_proto::PowerReason::NoMotion,
            }),
            Message::ConfigReport(shirotaru_proto::ConfigReport {
                owner: shirotaru_proto::Owner::Trainer,
                idle_timeout_s: 300,
                active_timeout_s: 900,
                last_result: shirotaru_proto::CommandResult::Busy,
                ..Default::default()
            }),
            Message::SyncBeacon(shirotaru_proto::SyncBeacon {
                stick_id: 1,
                t_us: 1,
                counter: 1,
                sleep: false,
                imu_batch: 10,
                packet_ms: 100,
            }),
        ];
        let mut events = Vec::new();
        for m in &msgs {
            events.extend(h.push_frame(frame(m)).unwrap().events);
        }
        assert_eq!(events.len(), 5, "the beacon is not shown: {events:?}");
        assert!(matches!(
            &events[0],
            LiveEvent::Battery(b) if b.soc_pct == Some(61) && b.millivolts == Some(3900)
        ));
        assert!(matches!(
            &events[1],
            LiveEvent::Diagnostics(d) if d.dropped_packets == 3 && d.sync_residual_us == Some(-12)
        ));
        assert!(matches!(
            events[2],
            LiveEvent::Gap {
                end: EndId::Blue,
                start_seq: 4,
                end_seq: 9
            }
        ));
        assert_eq!(events[3], LiveEvent::PowerNotice);
        assert!(matches!(
            &events[4],
            LiveEvent::ConfigReport(c)
                if c.owner == OwnerDto::Trainer
                    && c.last_result == CommandResultDto::Busy
                    && c.active_timeout_s == 900
        ));
    }

    #[test]
    fn a_reboot_ends_the_session_once() {
        let mut h = handle();
        let msgs = messages(&still(), &SimConfig::ideal(1.0), 5);
        feed(&mut h, &msgs.iter().map(frame).collect::<Vec<_>>());
        let r = h
            .push_frame(frame(&Message::DeviceInfo(device_info(6))))
            .unwrap();
        assert_eq!(r.events, vec![LiveEvent::BootChanged]);
        let again = h
            .push_frame(frame(&Message::Battery(Default::default())))
            .unwrap();
        assert!(again.events.is_empty() && again.pose.is_none());
    }

    #[test]
    fn the_stick_button_gives_clicks_and_long_presses() {
        let mut h = calibrated_handle(LiveMode::Free);
        let mut msgs = messages(&still(), &SimConfig::ideal(5.0), 5);
        let at = |msgs: &[Message], t_us: u64| {
            msgs.iter()
                .position(|m| match m {
                    Message::ImuPacket(p) => p.t_us >= t_us,
                    _ => false,
                })
                .unwrap()
        };
        let button = |kind, t_us| Message::ButtonEvent(ButtonEvent { kind, t_us, seq: 0 });
        // Long press from 1.0 s to 2.4 s, click from 3.0 s to 3.1 s.
        for (t, m) in [
            (3_100_000, button(ButtonKind::PressEnd, 3_100_000)),
            (3_000_000, button(ButtonKind::PressStart, 3_000_000)),
            (2_400_000, button(ButtonKind::PressEnd, 2_400_000)),
            (1_000_000, button(ButtonKind::PressStart, 1_000_000)),
        ] {
            let i = at(&msgs, t);
            msgs.insert(i, m);
        }
        let results = feed(&mut h, &msgs.iter().map(frame).collect::<Vec<_>>());
        let events: Vec<&LiveEvent> = results.iter().flat_map(|r| &r.events).collect();
        let reached = events
            .iter()
            .filter(|e| matches!(e, LiveEvent::LongPressReached))
            .count();
        assert_eq!(reached, 1, "the long press fires once, while still held");
        let gestures: Vec<Option<GestureDto>> = events
            .iter()
            .filter_map(|e| match e {
                LiveEvent::Button {
                    edge: ButtonEdge::PressEnd,
                    gesture,
                    ..
                } => Some(*gesture),
                _ => None,
            })
            .collect();
        assert_eq!(gestures, vec![None, Some(GestureDto::Click)]);
        h.set_long_press_ms(50);
    }

    #[test]
    fn drills_cue_by_the_worst_plane_and_pause_without_both_ends() {
        let drill = |elevation_deg| DrillConfig {
            elevation_deg,
            azimuth_deg: 0.0,
            roll_deg: None,
            margin_pct: 50.0,
            min_interval_ms: 250.0,
        };
        let run = |elevation_deg| {
            let mut h = calibrated_handle(LiveMode::Drill(drill(elevation_deg)));
            let r = feed(&mut h, &frames(&still(), &SimConfig::ideal(3.0)));
            r.into_iter().rev().find(|r| r.pose.is_some()).unwrap()
        };
        let on = run(0.0);
        assert_eq!(on.cue, Some(CueCommand::Silence));
        assert!(on.plane_errors.unwrap().on_target);

        let off = run(30.0);
        let e = off.plane_errors.unwrap();
        assert!(
            !e.on_target && (e.worst_used_deg - 30.0).abs() < 1.0,
            "{e:?}"
        );
        match off.cue {
            Some(CueCommand::Every(ms)) => assert!((ms - 833.3).abs() < 100.0, "{ms}"),
            other => panic!("{other:?}"),
        }
        let far = run(80.0);
        assert_eq!(far.cue, Some(CueCommand::Every(2000.0)));

        // Without the blue end the pose stays but scoring and cues pause.
        let mut h = calibrated_handle(LiveMode::Drill(drill(0.0)));
        let kept: Vec<Vec<u8>> = messages(&still(), &SimConfig::ideal(4.0), 5)
            .into_iter()
            .filter(|m| match m {
                Message::ImuPacket(p) => p.end == End::Red || p.t_us < 1_000_000,
                Message::MagPacket(p) => p.end == End::Red || p.t_us < 1_000_000,
                _ => true,
            })
            .map(|m| frame(&m))
            .collect();
        let r = feed(&mut h, &kept);
        let last = r.iter().rev().find(|r| r.pose.is_some()).unwrap();
        assert_eq!(last.tracking, TrackingState::MissingEnd(EndId::Blue));
        assert!(last.cue.is_none() && last.plane_errors.is_none());
        assert_eq!(last.pose.as_ref().unwrap().ends, EndsUsedDto::Red);

        h.set_mode(LiveMode::Free);
    }

    #[test]
    fn recording_collects_a_valid_sbo_file_that_opens_as_a_session() {
        let mut h = calibrated_handle(LiveMode::Free);
        assert_eq!(
            h.take_recorded_bytes().unwrap_err(),
            BridgeError::NotRecording
        );
        assert_eq!(h.end_recording().unwrap_err(), BridgeError::NotRecording);
        assert!(!h.is_recording());
        let mut file = h
            .begin_recording(
                "11111111-2222-4333-8444-555555555555".into(),
                "2026-12-06T10:00:00+02:00".into(),
                "0.1.0".into(),
            )
            .unwrap();
        assert!(h.is_recording());
        assert_eq!(
            h.begin_recording("x".into(), "y".into(), "z".into())
                .unwrap_err(),
            BridgeError::AlreadyRecording
        );
        assert_eq!(
            h.set_floor_zero(vec![1.0, 0.0, 0.0, 0.0], vec![0.0; 6])
                .unwrap_err(),
            BridgeError::AlreadyRecording
        );
        let all = frames(&Trajectory::tumble(), &SimConfig::ideal(8.0));
        let (first, second) = all.split_at(all.len() / 2);
        feed(&mut h, first);
        file.extend(h.take_recorded_bytes().unwrap());
        let zero = h.mark_session_zero().unwrap();
        assert!(zero.t_us > 0 && zero.yaw_offset_rad.is_finite());
        h.mark_rezero().unwrap();
        h.mark(AppMarkerKind::ReferencePauseStart).unwrap();
        h.mark(AppMarkerKind::ReferencePauseEnd).unwrap();
        feed(&mut h, second);
        assert_eq!(
            h.push_frame(vec![0, 0]).unwrap().frame,
            FrameStatus::Bad,
            "bad frames are not recorded"
        );
        file.extend(h.end_recording().unwrap());
        assert!(!h.is_recording());

        let scanned = scan(&file).unwrap();
        assert!(!scanned.truncated);
        assert_eq!(
            scanned.header.session_id,
            "11111111-2222-4333-8444-555555555555"
        );
        assert!(
            scanned.header.device_info.is_none(),
            "the recording began before DeviceInfo"
        );
        let frames_in_file = scanned
            .records
            .iter()
            .filter(|r| matches!(r, Record::WireFrame(_)))
            .count();
        assert_eq!(
            frames_in_file,
            all.len(),
            "every valid frame, and no bad one"
        );
        let markers: Vec<_> = scanned
            .records
            .iter()
            .filter_map(|r| match r {
                Record::Marker(m) => Some(m.kind),
                _ => None,
            })
            .collect();
        assert_eq!(
            markers,
            vec![
                MarkerKind::SessionZero,
                MarkerKind::ReZero,
                MarkerKind::ReferencePauseStart,
                MarkerKind::ReferencePauseEnd
            ]
        );

        let session = open_session("fallback".into(), file, None).unwrap();
        let summary = session.summary();
        assert_eq!(summary.session_id, "11111111-2222-4333-8444-555555555555");
        assert!(summary.duration_s > 3.0);
        assert!(summary.events.iter().any(|e| e.kind == "session_zero"));
        assert!(summary.events.iter().any(|e| e.kind == "re_zero"));
        assert_eq!(summary.reference_pauses.len(), 2);
    }

    #[test]
    fn zeroing_needs_a_pose_and_stores_the_heading_and_field() {
        let mut h = calibrated_handle(LiveMode::Free);
        assert_eq!(h.mark_session_zero().unwrap_err(), BridgeError::NoPose);
        assert_eq!(h.mark_rezero().unwrap_err(), BridgeError::NoPose);
        let before = h.calibration_json();
        let all = frames(&still(), &SimConfig::ideal(5.0));
        let (first, second) = all.split_at(all.len() / 2);
        feed(&mut h, first);
        let z = h.mark_session_zero().unwrap();
        let field = z.field_ut.expect("a combined field existed");
        assert_eq!(field.len(), 3);
        assert_ne!(
            h.calibration_json(),
            before,
            "the stored heading and field changed"
        );
        let results = feed(&mut h, second);
        let last = results.iter().rev().find_map(|r| r.pose.as_ref()).unwrap();
        assert!(
            (0.0..3.0).contains(&last.t_s),
            "time restarts at session-zero: {}",
            last.t_s
        );
    }

    #[test]
    fn stillness_is_measured_in_seconds() {
        let mut h = calibrated_handle(LiveMode::Free);
        let still_results = feed(&mut h, &frames(&still(), &SimConfig::ideal(4.0)));
        let s = still_results.iter().map(|r| r.still_s).fold(0.0, f64::max);
        assert!(s > 2.5, "{s}");
        let mut moving = calibrated_handle(LiveMode::Free);
        let r = feed(
            &mut moving,
            &frames(&Trajectory::tumble(), &SimConfig::ideal(4.0)),
        );
        assert!(r.iter().all(|r| r.still_s < 0.5));
    }

    #[test]
    fn floor_zero_checks_use_the_last_second() {
        let mut h = handle();
        feed(&mut h, &frames(&still(), &SimConfig::ideal(3.0)));
        let ok = h.check_floor_zero(true, None);
        assert_eq!(ok.outcomes.len(), 5);
        assert!(ok.passed, "{:?}", ok.outcomes);
        let q = ok.body_to_room.clone().unwrap();
        assert_eq!(q.len(), 4);
        assert_eq!(ok.gyro_offsets.len(), 6);
        assert!(ok.field.is_none(), "magnetometers are not calibrated yet");
        assert_eq!(ok.outcomes[4].status, CheckStatus::Skipped);
        let unconfirmed = h.check_floor_zero(false, None);
        assert!(!unconfirmed.passed);
        assert_eq!(unconfirmed.outcomes[3].status, CheckStatus::Fail);

        let tilted = Trajectory::still(Quat::from_euler_angles(0.0, 10f64.to_radians(), 0.0));
        let mut t = handle();
        feed(&mut t, &frames(&tilted, &SimConfig::ideal(3.0)));
        let bad = t.check_floor_zero(true, None);
        assert!(!bad.passed);
        assert_eq!(bad.outcomes[0].status, CheckStatus::Fail);
        assert!(bad.outcomes[0].message.contains("tilted"));

        // With calibrated magnetometers the field is reported and compared.
        let mut m = calibrated_handle(LiveMode::Free);
        feed(&mut m, &frames(&still(), &SimConfig::ideal(3.0)));
        let with_field = m.check_floor_zero(true, None);
        let field = with_field.field.clone().expect("a field was measured");
        assert!((field.magnitude_ut - 50.0).abs() < 1.0, "{field:?}");
        let again = m.check_floor_zero(true, Some(field));
        assert!(again.passed);

        h.set_floor_zero(q, ok.gyro_offsets).unwrap();
        assert!(h.calibration_json().contains("floor_zero"));
        assert!(matches!(
            h.set_floor_zero(vec![1.0], vec![]).unwrap_err(),
            BridgeError::InvalidInput(_)
        ));
    }

    #[test]
    fn the_magnetic_sweep_reports_coverage_and_fits_both_ends() {
        let mut h = handle();
        assert!(matches!(
            h.fit_mag_calibration().unwrap_err(),
            BridgeError::Calibration(_)
        ));
        let empty = h.mag_sweep_progress();
        assert_eq!((empty.red.samples, empty.blue.coverage_bins), (0, 0));
        assert_eq!(empty.required_bins, 20);
        h.start_mag_sweep();
        let cfg = SimConfig::realistic(60.0, 3);
        let frames = frames(&Trajectory::tumble(), &cfg);
        feed(&mut h, &frames[..frames.len() / 10]);
        let early = h.mag_sweep_progress();
        feed(&mut h, &frames[frames.len() / 10..]);
        let late = h.mag_sweep_progress();
        assert!(late.red.coverage_bins >= early.red.coverage_bins);
        assert!(late.red.coverage_bins >= 20 && late.blue.coverage_bins >= 20);
        assert_eq!(
            late.red.visited_dirs.len(),
            3 * late.red.coverage_bins as usize
        );
        assert!(late.red.samples > 2000);

        let fit = h.fit_mag_calibration().unwrap();
        for end in [&fit.red, &fit.blue] {
            let q = end.quality.expect("a fit exists");
            assert!(q.passes, "{end:?}");
            assert!((q.field_ut - 50.0).abs() < 3.0, "{q:?}");
            assert_eq!(end.axis_mapping.as_ref().map(Vec::len), Some(9));
            assert!(end.error.is_none() && end.calibration_json.is_some());
        }
        h.set_mag_calibration(EndId::Red, fit.red.calibration_json.clone())
            .unwrap();
        h.set_mag_calibration(EndId::Blue, fit.blue.calibration_json.clone())
            .unwrap();
        assert!(h.calibration_json().contains("hard_iron"));
        h.set_mag_calibration(EndId::Red, None).unwrap();
        assert!(matches!(
            h.set_mag_calibration(EndId::Red, Some("{".into()))
                .unwrap_err(),
            BridgeError::InvalidInput(_)
        ));
        h.cancel_mag_sweep();
        assert_eq!(h.mag_sweep_progress().red.samples, 0);
    }

    #[test]
    fn a_fit_without_enough_samples_says_why() {
        let mut h = handle();
        h.start_mag_sweep();
        feed(&mut h, &frames(&still(), &SimConfig::ideal(0.5)));
        let fit = h.fit_mag_calibration().unwrap();
        assert!(fit.red.error.is_some() && fit.red.calibration_json.is_none());
        assert!(fit.red.quality.is_none() && fit.blue.axis_mapping.is_none());
    }

    #[test]
    fn calibration_json_is_validated_and_the_device_ranges_win() {
        assert!(matches!(
            LiveSessionHandle::new(Some("not json".into()), LiveMode::Free, 600).err(),
            Some(BridgeError::InvalidInput(_))
        ));
        let mut stored = Calibration::standard();
        stored.accel_range_g = 4;
        stored.gyro_offset_radps = [[0.01, 0.0, 0.0]; 2];
        let mut h = LiveSessionHandle::new(
            Some(serde_json::to_string(&stored).unwrap()),
            LiveMode::Free,
            600,
        )
        .unwrap();
        feed(&mut h, &frames(&still(), &SimConfig::ideal(0.5)));
        let cal: Calibration = serde_json::from_str(&h.calibration_json()).unwrap();
        assert_eq!(
            cal.accel_range_g, 16,
            "the gateway's range replaces the stored one"
        );
        assert_eq!(cal.gyro_offset_radps[0][0], 0.01, "the stored offsets stay");
        let blank = LiveSessionHandle::new(Some("  ".into()), LiveMode::Free, 600).unwrap();
        assert_eq!(
            blank.calibration_json(),
            serde_json::to_string(&Calibration::standard()).unwrap()
        );
    }

    #[test]
    fn heading_events_reach_the_app() {
        // A long uncalibrated run is gyro-only: drift is eventually suspected.
        let mut h = handle();
        let cfg = SimConfig::ideal(60.0);
        let results = feed(&mut h, &frames(&Trajectory::tumble(), &cfg));
        assert!(
            poses(&results)
                .iter()
                .all(|p| p.heading == HeadingSourceDto::GyroOnly)
        );
        // A calibrated run with a disturbance reports it and its recovery.
        let mut m = calibrated_handle(LiveMode::Free);
        let mut cfg = SimConfig::ideal(40.0);
        cfg.disturbance = Some((
            (15.0, 25.0),
            [
                shirotaru_fusion::units::Vec3::new(30.0, -20.0, 25.0),
                shirotaru_fusion::units::Vec3::new(-25.0, 30.0, -20.0),
            ],
        ));
        let r = feed(&mut m, &frames(&Trajectory::tumble(), &cfg));
        let events: Vec<&LiveEvent> = r.iter().flat_map(|r| &r.events).collect();
        assert!(
            events
                .iter()
                .any(|e| matches!(e, LiveEvent::MagDisturbed { .. }))
        );
        assert!(
            events
                .iter()
                .any(|e| matches!(e, LiveEvent::MagRecovered { .. }))
        );
        assert!(
            r.iter()
                .any(|r| r.mag_trust.is_some() && r.mag_d_ut.is_some())
        );
    }
}
