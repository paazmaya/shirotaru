//! Stored and imported sessions: fusion runs once at open, then charts, the
//! replay and the exports read from the cached arrays (plan.md Phase 2, FFI
//! bridge contract).

use flutter_rust_bridge::frb;
use shirotaru_fusion::calib::Calibration;
use shirotaru_fusion::csvfmt::{SchemaVersion, write_csv};
use shirotaru_fusion::downsample::decimate_trail;
use shirotaru_fusion::drift::DriftEvent;
use shirotaru_fusion::exchange::{
    Imported, MagSettings, SessionMeta, export_zip, file_stem, import_csv, import_zip,
};
use shirotaru_fusion::fuse::{FuseConfig, FusedSession, fuse_session};
use shirotaru_fusion::ingest::{Ingested, ZeroPoint, ingest};
use shirotaru_fusion::plane::Target;
use shirotaru_fusion::sbo::{MAGIC, MarkerKind, scan};
use shirotaru_fusion::session::{ImuRow, MagRow, SessionData};
use shirotaru_fusion::units::Vec3;
use shirotaru_proto::{DeviceInfo, End, MagPart, STICK_LENGTH_MM};

use crate::api::types::*;
use crate::convert::*;
use crate::error::BridgeError;
use crate::series::{self, Source};

const MAX_META_JSON: usize = 16 * 1024 * 1024;

/// A session that has been fused once.
#[frb(opaque)]
pub struct AnalyzedSessionHandle {
    session_id: String,
    started_at: String,
    data: SessionData,
    imu: [Vec<ImuRow>; 2],
    mag: [Vec<MagRow>; 2],
    cal: Calibration,
    meta: Option<SessionMeta>,
    device_info: Option<DeviceInfo>,
    fused: FusedSession,
    approximate: bool,
    schema_v1: bool,
    interrupted: bool,
    bad_frames: u32,
    degraded: Vec<(f64, f64)>,
    pauses: Vec<(f64, f64)>,
    target: Target,
}

fn pairs_from_markers(ing: &Ingested, start: MarkerKind, end: MarkerKind) -> Vec<(f64, f64)> {
    let zero = ing.zero_t_us as f64;
    let rel = |t: u64| (t as f64 - zero) * 1e-6;
    let mut out = Vec::new();
    let mut open: Option<f64> = None;
    for m in &ing.markers {
        if m.kind == start {
            open.get_or_insert(rel(m.t_us));
        } else if m.kind == end
            && let Some(a) = open.take()
        {
            out.push((a, rel(m.t_us)));
        }
    }
    if let (Some(a), Some(last)) = (open, ing.last_t_us) {
        out.push((a, rel(last).max(a)));
    }
    out
}

fn default_target() -> Target {
    Target {
        elevation_deg: 0.0,
        azimuth_deg: 0.0,
        roll_deg: None,
        margin_pct: 50.0,
    }
}

fn split_by_end<T: Copy>(rows: &[T], end_of: impl Fn(&T) -> End) -> [Vec<T>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    for r in rows {
        out[end_of(r).index()].push(*r);
    }
    out
}

/// What was read from a file, before fusion.
#[frb(ignore)]
struct Parts {
    session_id: String,
    started_at: String,
    data: SessionData,
    cal: Calibration,
    meta: Option<SessionMeta>,
    device_info: Option<DeviceInfo>,
    approximate: bool,
    schema_v1: bool,
    interrupted: bool,
    bad_frames: u32,
    degraded: Vec<(f64, f64)>,
    pauses: Vec<(f64, f64)>,
}

impl Parts {
    fn fuse(self) -> AnalyzedSessionHandle {
        let fused = fuse_session(&self.data, &self.cal, &FuseConfig::default());
        let mut degraded = fused.heading_degraded.clone();
        degraded.extend(self.degraded);
        degraded.sort_by(|a, b| a.0.total_cmp(&b.0));
        AnalyzedSessionHandle {
            imu: split_by_end(&self.data.imu, |r| r.end),
            mag: split_by_end(&self.data.mag, |r| r.end),
            session_id: self.session_id,
            started_at: self.started_at,
            data: self.data,
            cal: self.cal,
            meta: self.meta,
            device_info: self.device_info,
            fused,
            approximate: self.approximate,
            schema_v1: self.schema_v1,
            interrupted: self.interrupted,
            bad_frames: self.bad_frames,
            degraded,
            pauses: self.pauses,
            target: default_target(),
        }
    }
}

/// Opens a stored or imported session and runs fusion once.
///
/// `bytes` is an `.sbo` file, a ZIP or a CSV, recognised by content.
/// `meta_json`, when given for an `.sbo`, supplies the calibration instead of
/// the one in the file header (re-fusing with a newer calibration).
pub fn open_session(
    session_id: String,
    bytes: Vec<u8>,
    meta_json: Option<String>,
) -> Result<AnalyzedSessionHandle, BridgeError> {
    if bytes.starts_with(&MAGIC) {
        let file = scan(&bytes)?;
        let meta = match meta_json {
            Some(j) if j.len() <= MAX_META_JSON && !j.trim().is_empty() => {
                Some(SessionMeta::from_json(&j)?)
            }
            _ => None,
        };
        let cal = meta.as_ref().map_or_else(
            || file.header.calibration.clone(),
            |m| m.calibration.clone(),
        );
        let ing = ingest(&file.records, &cal, ZeroPoint::Auto);
        let degraded = pairs_from_markers(
            &ing,
            MarkerKind::HeadingDegradedStart,
            MarkerKind::HeadingDegradedEnd,
        );
        let pauses = pairs_from_markers(
            &ing,
            MarkerKind::ReferencePauseStart,
            MarkerKind::ReferencePauseEnd,
        );
        let device_info = ing.device_info.or(file.header.device_info);
        Ok(Parts {
            session_id: file.header.session_id,
            started_at: file.header.started_at,
            data: ing.data,
            cal,
            meta,
            device_info,
            approximate: false,
            schema_v1: false,
            interrupted: ing.interrupted,
            bad_frames: ing.bad_frames as u32,
            degraded,
            pauses,
        }
        .fuse())
    } else {
        let imported = if bytes.starts_with(b"PK\x03\x04") {
            import_zip(&bytes, &session_id)?
        } else {
            import_csv(&bytes, None, &session_id)?
        };
        let pauses = imported
            .meta
            .as_ref()
            .map(|m| {
                m.reference_pauses_us
                    .iter()
                    .map(|p| (p[0] as f64 * 1e-6, p[1] as f64 * 1e-6))
                    .collect()
            })
            .unwrap_or_default();
        let started_at = imported
            .meta
            .as_ref()
            .map(|m| m.started_at.clone())
            .unwrap_or_default();
        Ok(Parts {
            session_id: imported.session_id,
            started_at,
            data: imported.data,
            cal: imported.calibration,
            meta: imported.meta,
            device_info: None,
            approximate: imported.approximate,
            schema_v1: imported.schema == SchemaVersion::V1,
            interrupted: false,
            bad_frames: 0,
            degraded: Vec::new(),
            pauses,
        }
        .fuse())
    }
}

impl AnalyzedSessionHandle {
    /// Targets of `plane_err` and `accuracy` series and of the replay's error
    /// readout. The default is a level thrust at shomen.
    #[frb(sync)]
    pub fn set_target(&mut self, target: DrillConfig) {
        self.target = target_of(&target);
    }

    /// The overview numbers.
    #[frb(sync)]
    pub fn summary(&self) -> SessionSummary {
        let span = self.data.span_us();
        let seconds = |us: i64| us as f64 * 1e-6;
        let events = self
            .data
            .events
            .iter()
            .map(|e| EventMark {
                kind: e.kind.as_str().to_string(),
                t_s: seconds(e.t_us),
            })
            .collect();
        let gaps: Vec<(f64, f64)> = self.fused.gaps.clone();
        SessionSummary {
            session_id: self.session_id.clone(),
            started_at: self.started_at.clone(),
            duration_s: span.map_or(0.0, |(lo, hi)| seconds(hi - lo)),
            imu_samples_red: self.imu[0].len() as u64,
            imu_samples_blue: self.imu[1].len() as u64,
            mag_samples_red: self.mag[0].len() as u64,
            mag_samples_blue: self.mag[1].len() as u64,
            has_mag: !self.data.mag.is_empty(),
            schema_v1: self.schema_v1,
            approximate: self.approximate,
            gaps: flatten_pairs(&gaps),
            heading_degraded: flatten_pairs(&self.degraded),
            reference_pauses: flatten_pairs(&self.pauses),
            events,
            firmware_version: self
                .device_info
                .map(|i| device_info_dto(&i).firmware)
                .or_else(|| self.meta.as_ref().map(|m| m.firmware_version.clone()))
                .unwrap_or_default(),
            topology: self.device_info.map(|i| {
                if i.topology == shirotaru_proto::Topology::Paired {
                    "paired".to_string()
                } else {
                    "single".to_string()
                }
            }),
            calibration_json: serde_json::to_string(&self.cal).unwrap_or_default(),
            meta_json: self.meta.as_ref().map(SessionMeta::to_json),
            interrupted: self.interrupted,
            bad_frames: self.bad_frames,
            mag_disturbances: self
                .fused
                .events
                .iter()
                .filter(|(_, e)| matches!(e, DriftEvent::MagDisturbed { .. }))
                .count() as u32,
            fused_samples: self.fused.samples.len() as u64,
        }
    }

    /// Downsampled series for the visible window. Unknown keys fail the call.
    #[frb(sync)]
    pub fn query_series_window(
        &self,
        keys: Vec<String>,
        frame: FrameDto,
        from_s: f64,
        to_s: f64,
        max_points: u32,
    ) -> Result<Vec<ChartSeriesData>, BridgeError> {
        let src = Source {
            imu: &self.imu,
            mag: &self.mag,
            fused: &self.fused,
            target: &self.target,
        };
        keys.iter()
            .map(|k| series::query(&src, k, frame, from_s, to_s, max_points))
            .collect()
    }

    /// The pose and its numbers at `t_s` (seconds since session-zero).
    #[frb(sync)]
    pub fn query_pose_at(&self, t_s: f64) -> PoseSnapshot {
        let radius = f64::from(STICK_LENGTH_MM) / 2000.0;
        let in_gap = self.fused.in_gap(t_s);
        let i = self
            .fused
            .samples
            .partition_point(|s| s.t_s < t_s)
            .min(self.fused.samples.len().saturating_sub(1));
        let nearest = self.fused.samples.get(i).map(|next| {
            match i.checked_sub(1).and_then(|p| self.fused.samples.get(p)) {
                Some(prev) if (t_s - prev.t_s).abs() < (next.t_s - t_s).abs() => prev,
                _ => next,
            }
        });
        let q = if in_gap {
            None
        } else {
            self.fused.pose_at(t_s)
        };
        let (Some(q), Some(sample)) = (q, nearest) else {
            return PoseSnapshot {
                t_s,
                available: false,
                pose: None,
                red_tip: vec![0.0; 3],
                blue_tip: vec![0.0; 3],
                plane_errors: None,
                mag_trust: None,
                in_gap,
            };
        };
        let mut at = *sample;
        at.q = q;
        at.t_s = t_s;
        let red = q * (Vec3::x() * radius);
        let (_, _, errors) = errors_dto(&self.target, &q);
        PoseSnapshot {
            t_s,
            available: true,
            pose: Some(pose_dto(&at, 0.0)),
            red_tip: vec![red.x, red.y, red.z],
            blue_tip: vec![-red.x, -red.y, -red.z],
            plane_errors: Some(errors),
            mag_trust: sample.mag.map(|m| m.trust),
            in_gap,
        }
    }

    /// The tip trail, simplified to at most `max_points` points.
    #[frb(sync)]
    pub fn query_trail(&self, max_points: u32) -> TrailData {
        let red = self.fused.tip_trail(End::Red);
        let keep = decimate_trail(&red, (max_points as usize).max(2));
        TrailData {
            t_s: keep.iter().map(|&i| self.fused.samples[i].t_s).collect(),
            red: keep
                .iter()
                .flat_map(|&i| [red[i].x, red[i].y, red[i].z])
                .collect(),
            blue: keep
                .iter()
                .flat_map(|&i| [-red[i].x, -red[i].y, -red[i].z])
                .collect(),
        }
    }

    /// Builds the ZIP (default) or CSV for sharing.
    #[frb(sync)]
    pub fn export_session(
        &self,
        format: ExportFormat,
        meta: ExportMeta,
    ) -> Result<ExportedFile, BridgeError> {
        let parse = |j: &Option<String>| -> Result<Option<serde_json::Value>, BridgeError> {
            match j {
                Some(text) if !text.trim().is_empty() => Ok(Some(serde_json::from_str(text)?)),
                _ => Ok(None),
            }
        };
        let mut doc = SessionMeta::new(&meta.session_id, &meta.started_at, self.cal.clone());
        doc.name = meta.name.clone();
        doc.notes = meta.notes.clone();
        doc.reference_uuid = meta.reference_uuid.clone();
        doc.timing_snapshot = parse(&meta.timing_snapshot_json)?;
        doc.scoring_snapshot = parse(&meta.scoring_snapshot_json)?;
        doc.saved_scores = parse(&meta.saved_scores_json)?;
        doc.app_version = meta.app_version.clone();
        if meta.reference_pauses_us.len() % 2 != 0 {
            return Err(BridgeError::InvalidInput(
                "reference_pauses_us must hold start/end pairs".into(),
            ));
        }
        doc.reference_pauses_us = meta
            .reference_pauses_us
            .chunks_exact(2)
            .map(|p| [p[0], p[1]])
            .collect();
        if let Some(info) = &self.device_info {
            doc.firmware_version = device_info_dto(info).firmware;
            for end in End::ALL {
                let m = &info.mag[end.index()];
                if m.part != MagPart::None {
                    doc.magnetometers[end.index()] = Some(MagSettings {
                        odr_hz: m.odr_hz,
                        range_mg: m.range_mg,
                    });
                }
            }
        } else if let Some(old) = &self.meta {
            doc.firmware_version = old.firmware_version.clone();
            doc.magnetometers = old.magnetometers;
        }
        let stem = file_stem(&meta.started_at);
        match format {
            ExportFormat::Zip => Ok(ExportedFile {
                file_name: format!("{stem}.zip"),
                bytes: export_zip(&self.data, &doc, &stem)?,
                meta_file_name: None,
                meta_bytes: None,
            }),
            ExportFormat::Csv => {
                let mut csv = Vec::new();
                write_csv(&self.data, &mut csv).map_err(|e| BridgeError::Export(e.to_string()))?;
                Ok(ExportedFile {
                    file_name: format!("{stem}.csv"),
                    bytes: csv,
                    meta_file_name: Some(format!("{stem}_meta.json")),
                    meta_bytes: Some(doc.to_json().into_bytes()),
                })
            }
        }
    }

    /// The session UUID.
    #[frb(sync)]
    pub fn session_id(&self) -> String {
        self.session_id.clone()
    }
}

/// Reads a CSV (with its metadata file) or a ZIP and reports what it holds.
/// The caller stores `canonical_bytes` and later hands them to
/// [`open_session`].
pub fn import_session(
    bytes: Vec<u8>,
    meta_json: Option<String>,
    new_uuid: String,
) -> Result<ImportedSession, BridgeError> {
    let is_zip = bytes.starts_with(b"PK\x03\x04");
    let imported: Imported = if is_zip {
        import_zip(&bytes, &new_uuid)?
    } else {
        let meta = meta_json.filter(|j| !j.trim().is_empty() && j.len() <= MAX_META_JSON);
        import_csv(&bytes, meta.as_deref(), &new_uuid)?
    };
    let json = |v: &Option<serde_json::Value>| v.as_ref().map(ToString::to_string);
    let meta = imported.meta.as_ref();
    let (canonical_bytes, canonical_extension) = match (is_zip, meta) {
        (false, Some(m)) => (
            export_zip(&imported.data, m, &file_stem(&m.started_at))?,
            "zip".to_string(),
        ),
        (true, _) => (bytes, "zip".to_string()),
        (false, None) => (bytes, "csv".to_string()),
    };
    let span = imported.data.span_us();
    Ok(ImportedSession {
        session_id: imported.session_id.clone(),
        approximate: imported.approximate,
        schema_v1: imported.schema == SchemaVersion::V1,
        name: meta.map(|m| m.name.clone()).unwrap_or_default(),
        notes: meta.map(|m| m.notes.clone()).unwrap_or_default(),
        started_at: meta.map(|m| m.started_at.clone()),
        reference_uuid: meta.and_then(|m| m.reference_uuid.clone()),
        timing_snapshot_json: meta.and_then(|m| json(&m.timing_snapshot)),
        scoring_snapshot_json: meta.and_then(|m| json(&m.scoring_snapshot)),
        saved_scores_json: meta.and_then(|m| json(&m.saved_scores)),
        calibration_json: serde_json::to_string(&imported.calibration).unwrap_or_default(),
        firmware_version: meta.map(|m| m.firmware_version.clone()).unwrap_or_default(),
        duration_s: span.map_or(0.0, |(lo, hi)| (hi - lo) as f64 * 1e-6),
        gap_count: imported.data.gap_intervals().len() as u32,
        canonical_bytes,
        canonical_extension,
    })
}

/// Reads an `.sbo` file as far as it is valid, for crash recovery: the caller
/// truncates the file to `valid_len`.
pub fn scan_sbo(bytes: Vec<u8>) -> Result<SboScanInfo, BridgeError> {
    let file = scan(&bytes)?;
    let ing = ingest(&file.records, &file.header.calibration, ZeroPoint::At(0));
    let boot_id = ing
        .device_info
        .map(|i| i.boot_id)
        .or(file.header.device_info.map(|i| i.boot_id))
        .or_else(|| ing.link.boot_id());
    Ok(SboScanInfo {
        session_id: file.header.session_id,
        started_at: file.header.started_at,
        valid_len: file.valid_len as u64,
        truncated: file.truncated,
        records: file.records.len() as u64,
        boot_id,
        last_t_us: ing.last_t_us,
        interrupted: ing.interrupted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use shirotaru_fusion::synth::{SimConfig, Trajectory};

    const ID: &str = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";

    /// A recording of a simulated tumble, made by the live handle itself.
    fn recorded(seconds: f64) -> Vec<u8> {
        let mut h = calibrated_handle(LiveMode::Free);
        let mut file = h
            .begin_recording(
                ID.into(),
                "2026-12-06T10:00:00+02:00".into(),
                "0.1.0".into(),
            )
            .unwrap();
        let all = frames(&Trajectory::tumble(), &SimConfig::realistic(seconds, 9));
        feed(&mut h, &all[..all.len() / 4]);
        h.mark_session_zero().unwrap();
        feed(&mut h, &all[all.len() / 4..]);
        file.extend(h.end_recording().unwrap());
        file
    }

    fn export_meta() -> ExportMeta {
        ExportMeta {
            session_id: ID.into(),
            name: "Morning".into(),
            notes: "notes".into(),
            started_at: "2026-12-06T10:00:00+02:00".into(),
            reference_uuid: Some("ffffffff-0000-4000-8000-000000000001".into()),
            timing_snapshot_json: Some(r#"{"v":1}"#.into()),
            scoring_snapshot_json: Some(r#"{"azimuth":true}"#.into()),
            saved_scores_json: Some(r#"{"accuracy":71}"#.into()),
            app_version: "0.1.0".into(),
            reference_pauses_us: vec![1_000_000, 2_000_000],
        }
    }

    #[test]
    fn a_recording_opens_with_a_summary_and_every_kind_of_series() {
        let s = open_session("fallback".into(), recorded(20.0), None).unwrap();
        assert_eq!(s.session_id(), ID);
        let sum = s.summary();
        assert_eq!(sum.session_id, ID);
        assert_eq!(sum.started_at, "2026-12-06T10:00:00+02:00");
        assert!(
            sum.duration_s > 15.0 && sum.duration_s < 21.0,
            "{}",
            sum.duration_s
        );
        assert!(sum.imu_samples_red > 1500 && sum.imu_samples_blue > 1500);
        assert!(sum.mag_samples_red > 700 && sum.has_mag && !sum.schema_v1 && !sum.approximate);
        assert!(sum.fused_samples > 1500);
        assert_eq!(sum.firmware_version, "0.3.1");
        assert_eq!(sum.topology.as_deref(), Some("single"));
        assert!(sum.calibration_json.contains("floor_zero"));
        assert!(sum.gaps.is_empty() && !sum.interrupted && sum.bad_frames == 0);
        assert!(
            sum.events
                .iter()
                .any(|e| e.kind == "session_zero" && e.t_s.abs() < 1e-6)
        );

        let keys: Vec<String> = [
            "red.accel_raw.z",
            "blue.gyro_raw.mag",
            "red.mag_raw.x",
            "red.accel_si.mag",
            "blue.gyro_si.y",
            "blue.mag_si.z",
            "stick.accel_si.z",
            "stick.gyro_si.mag",
            "stick.mag_si.mag",
            "stick.lin_accel.z",
            "stick.ang_accel.x",
            "stick.tip_speed.mag",
            "stick.tip_disagreement.mag",
            "stick.mag_disagreement.mag",
            "stick.mag_dip",
            "stick.mag_trust",
            "stick.yaw_sigma",
            "stick.orientation.roll",
            "stick.orientation.pitch",
            "stick.orientation.yaw",
            "stick.plane_err.xy",
            "stick.plane_err.xz",
            "stick.plane_err.yz",
            "stick.accuracy",
        ]
        .iter()
        .map(|k| k.to_string())
        .collect();
        let all = s
            .query_series_window(keys.clone(), FrameDto::Room, 0.0, 30.0, 300)
            .unwrap();
        assert_eq!(all.len(), keys.len());
        for series in &all {
            assert!(!series.t.is_empty(), "{}", series.key);
            assert!(
                series.t.len() <= 300 && series.t.len() == series.v.len(),
                "{}",
                series.key
            );
            assert!(series.v.iter().all(|v| v.is_finite()), "{}", series.key);
            assert!(series.t.windows(2).all(|w| w[1] >= w[0]), "{}", series.key);
        }
        let by = |k: &str| all.iter().find(|s| s.key == k).unwrap();
        assert_eq!(by("red.accel_raw.z").unit, "counts");
        assert_eq!(by("stick.accuracy").unit, "%");
        assert!(
            by("stick.accuracy")
                .v
                .iter()
                .all(|v| (0.0..=100.0).contains(v))
        );
        // Uncorrected hard iron shifts the 50 µT field, but it stays plausible.
        let field = by("stick.mag_si.mag");
        assert!(
            field.v.iter().all(|v| (20.0..80.0).contains(v)),
            "{:?}",
            &field.v[..5]
        );
        assert!(
            by("stick.mag_dip")
                .v
                .iter()
                .all(|v| (0.0..=180.0).contains(v))
        );
        assert!(
            by("stick.mag_trust")
                .v
                .iter()
                .all(|v| (0.0..=1.0).contains(v))
        );
        // Gravity shows in the body-frame accelerometer sum.
        let g = by("red.accel_si.mag");
        assert!(g.v.iter().any(|v| *v > 8.0));

        // The room and body frames differ for rotated quantities, not for
        // rotation-free ones.
        let room = s
            .query_series_window(
                vec!["stick.gyro_si.x".into()],
                FrameDto::Room,
                2.0,
                8.0,
                100,
            )
            .unwrap();
        let body = s
            .query_series_window(
                vec!["stick.gyro_si.x".into()],
                FrameDto::Body,
                2.0,
                8.0,
                100,
            )
            .unwrap();
        assert_ne!(room[0].v, body[0].v);
        let lin_body = s
            .query_series_window(
                vec!["stick.lin_accel.x".into()],
                FrameDto::Body,
                2.0,
                8.0,
                100,
            )
            .unwrap();
        assert!(!lin_body[0].v.is_empty());

        // A window returns only its own span (plus one neighbour per side).
        let w = s
            .query_series_window(
                vec!["red.accel_si.x".into()],
                FrameDto::Body,
                5.0,
                6.0,
                1000,
            )
            .unwrap();
        assert!(w[0].t.first().unwrap() <= &5.0 && w[0].t.last().unwrap() >= &6.0);
        assert!(w[0].t.len() < 120);
        // Bad keys fail the call.
        assert!(matches!(
            s.query_series_window(vec!["red.nonsense.x".into()], FrameDto::Body, 0.0, 1.0, 10),
            Err(BridgeError::UnknownSeries(_))
        ));
        // Targets change plane errors.
        let before = s
            .query_series_window(
                vec!["stick.plane_err.xz".into()],
                FrameDto::Body,
                3.0,
                4.0,
                50,
            )
            .unwrap();
        let mut moved = open_session("x".into(), recorded(20.0), None).unwrap();
        moved.set_target(DrillConfig {
            elevation_deg: 45.0,
            azimuth_deg: 0.0,
            roll_deg: Some(0.0),
            margin_pct: 40.0,
            min_interval_ms: 250.0,
        });
        let after = moved
            .query_series_window(
                vec!["stick.plane_err.xz".into()],
                FrameDto::Body,
                3.0,
                4.0,
                50,
            )
            .unwrap();
        assert_ne!(before[0].v, after[0].v);
    }

    #[test]
    fn the_pose_and_trail_come_from_the_fused_data() {
        let s = open_session("x".into(), recorded(20.0), None).unwrap();
        let at = s.query_pose_at(6.0);
        assert!(at.available && !at.in_gap);
        let pose = at.pose.as_ref().unwrap();
        assert!((pose.t_s - 6.0).abs() < 1e-9);
        let q = &pose.quat_wxyz;
        assert!((q.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-6);
        let reach = at.red_tip.iter().map(|v| v * v).sum::<f64>().sqrt();
        assert!((reach - 0.91).abs() < 1e-6);
        for i in 0..3 {
            assert!((at.red_tip[i] + at.blue_tip[i]).abs() < 1e-12);
        }
        assert!(at.plane_errors.is_some() && at.mag_trust.is_some());
        let outside = s.query_pose_at(500.0);
        assert!(!outside.available && outside.pose.is_none() && outside.plane_errors.is_none());
        let before_start = s.query_pose_at(-50.0);
        assert!(!before_start.available);

        let trail = s.query_trail(100);
        assert!(trail.t_s.len() <= 100 && trail.t_s.len() > 10);
        assert_eq!(trail.red.len(), 3 * trail.t_s.len());
        assert_eq!(trail.blue.len(), trail.red.len());
        assert!(
            trail
                .red
                .iter()
                .zip(&trail.blue)
                .all(|(a, b)| (a + b).abs() < 1e-12)
        );
        assert!(s.query_trail(0).t_s.len() >= 2);
    }

    #[test]
    fn export_and_import_round_trip_through_zip_and_csv() {
        let s = open_session("x".into(), recorded(10.0), None).unwrap();
        let zip = s.export_session(ExportFormat::Zip, export_meta()).unwrap();
        assert_eq!(zip.file_name, "shirotaru_20261206T100000+0200.zip");
        assert!(zip.meta_bytes.is_none() && zip.bytes.starts_with(b"PK"));

        let imported = import_session(zip.bytes.clone(), None, "new-uuid".into()).unwrap();
        assert_eq!(
            imported.session_id, ID,
            "the metadata keeps the session's identity"
        );
        assert!(!imported.approximate && !imported.schema_v1);
        assert_eq!(imported.name, "Morning");
        assert_eq!(imported.notes, "notes");
        assert_eq!(
            imported.reference_uuid.as_deref(),
            Some("ffffffff-0000-4000-8000-000000000001")
        );
        assert_eq!(imported.timing_snapshot_json.as_deref(), Some(r#"{"v":1}"#));
        assert!(imported.saved_scores_json.unwrap().contains("71"));
        assert!(imported.scoring_snapshot_json.is_some());
        assert_eq!(imported.firmware_version, "0.3.1");
        assert_eq!(imported.canonical_extension, "zip");
        assert!(imported.duration_s > 8.0);
        assert_eq!(imported.gap_count, 0);

        let reopened = open_session("ignored".into(), imported.canonical_bytes, None).unwrap();
        let sum = reopened.summary();
        assert_eq!(sum.session_id, ID);
        assert_eq!(sum.reference_pauses, vec![1.0, 2.0]);
        assert_eq!(sum.firmware_version, "0.3.1");
        assert!(sum.meta_json.is_some() && !sum.approximate);
        assert_eq!(sum.imu_samples_red, s.summary().imu_samples_red);

        // Plain CSV plus its metadata file becomes one ZIP for storage.
        let csv = s.export_session(ExportFormat::Csv, export_meta()).unwrap();
        assert_eq!(csv.file_name, "shirotaru_20261206T100000+0200.csv");
        assert_eq!(
            csv.meta_file_name.as_deref(),
            Some("shirotaru_20261206T100000+0200_meta.json")
        );
        let meta = String::from_utf8(csv.meta_bytes.clone().unwrap()).unwrap();
        let joined = import_session(csv.bytes.clone(), Some(meta), "other".into()).unwrap();
        assert_eq!(
            (
                joined.session_id.as_str(),
                joined.canonical_extension.as_str()
            ),
            (ID, "zip")
        );
        assert!(!joined.approximate);

        // A CSV without metadata is approximate and gets the new identity.
        let bare = import_session(csv.bytes.clone(), None, "new-uuid".into()).unwrap();
        assert_eq!(bare.session_id, "new-uuid");
        assert!(bare.approximate && bare.started_at.is_none() && bare.name.is_empty());
        assert_eq!(bare.canonical_extension, "csv");
        assert_eq!(bare.canonical_bytes, csv.bytes);
        let approx = open_session("new-uuid".into(), bare.canonical_bytes, None).unwrap();
        let sum = approx.summary();
        assert!(sum.approximate && sum.session_id == "new-uuid");
        assert!(
            sum.meta_json.is_none() && sum.firmware_version.is_empty() && sum.topology.is_none()
        );
        assert!(sum.fused_samples > 500, "a CSV session still replays");
        let blank = import_session(csv.bytes, Some("  ".into()), "u".into()).unwrap();
        assert!(blank.approximate, "an empty metadata text counts as none");
    }

    #[test]
    fn bad_input_is_reported_with_a_reason() {
        let s = open_session("x".into(), recorded(5.0), None).unwrap();
        let mut odd = export_meta();
        odd.reference_pauses_us = vec![1, 2, 3];
        assert!(matches!(
            s.export_session(ExportFormat::Zip, odd),
            Err(BridgeError::InvalidInput(_))
        ));
        let mut bad_json = export_meta();
        bad_json.timing_snapshot_json = Some("{".into());
        assert!(matches!(
            s.export_session(ExportFormat::Csv, bad_json),
            Err(BridgeError::InvalidInput(_))
        ));
        let mut empty_json = export_meta();
        empty_json.saved_scores_json = Some(" ".into());
        empty_json.scoring_snapshot_json = None;
        assert!(s.export_session(ExportFormat::Zip, empty_json).is_ok());

        let csv = b"not,a,shirotaru,header\n1,2,3,4\n".to_vec();
        assert!(matches!(
            import_session(csv.clone(), None, "u".into()),
            Err(BridgeError::Import { line: None, .. })
        ));
        assert!(matches!(
            open_session("u".into(), csv, None),
            Err(BridgeError::Import { .. })
        ));
        assert!(open_session("u".into(), b"SBO1".to_vec(), None).is_err());
        assert!(open_session("u".into(), Vec::new(), None).is_err());
        let exported = s.export_session(ExportFormat::Csv, export_meta()).unwrap();
        let mut broken = String::from_utf8(exported.bytes).unwrap();
        broken.push_str("12,red,x\n");
        match import_session(broken.into_bytes(), None, "u".into()) {
            Err(BridgeError::Import {
                line: Some(line), ..
            }) => assert!(line > 1),
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            import_session(b"PK\x03\x04junk".to_vec(), None, "u".into()),
            Err(BridgeError::Import { .. })
        ));
    }

    #[test]
    fn a_newer_calibration_can_replace_the_stored_one() {
        let file = recorded(6.0);
        let stored = open_session("x".into(), file.clone(), None)
            .unwrap()
            .summary();
        assert!(stored.calibration_json.contains(r#""accel_range_g":16"#));
        let mut cal = Calibration::standard();
        cal.accel_range_g = 8;
        let meta = SessionMeta::new(ID, "2026-12-06T10:00:00+02:00", cal).to_json();
        let refused = SessionMeta::new(ID, "t", Calibration::standard())
            .to_json()
            .replace("\"schema\": 1", "\"schema\": 0");
        let refit = open_session("x".into(), file.clone(), Some(meta))
            .unwrap()
            .summary();
        assert!(refit.calibration_json.contains(r#""accel_range_g":8"#));
        assert!(refit.meta_json.is_some());
        assert!(open_session("x".into(), file.clone(), Some(refused)).is_err());
        let blank = open_session("x".into(), file, Some(" ".into())).unwrap();
        assert!(blank.summary().meta_json.is_none());
    }

    #[test]
    fn scanning_finds_the_valid_prefix_of_a_cut_file() {
        let file = recorded(6.0);
        let whole = scan_sbo(file.clone()).unwrap();
        assert!(!whole.truncated && whole.valid_len == file.len() as u64);
        assert_eq!(whole.session_id, ID);
        assert_eq!(whole.boot_id, Some(5));
        assert!(whole.records > 100 && whole.last_t_us.unwrap() > 5_000_000);
        assert!(!whole.interrupted);
        let cut = scan_sbo(file[..file.len() - 7].to_vec()).unwrap();
        assert!(cut.truncated && cut.valid_len < file.len() as u64 - 7 + 1);
        assert!(cut.records < whole.records);
        assert!(scan_sbo(vec![0; 3]).is_err());
    }
}
