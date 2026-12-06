//! The pack compiler (game.md §5): ingest and validate the recorded takes,
//! bake the coarse expression channel and the pace targets, package one
//! deterministic pack and report provenance.
//!
//! Defender takes are segmented by the *same* selector, hold tracker and
//! round judge that run in play, so reference takes follow exactly the rules
//! of live play.

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use shirotaru_fusion::calib::Calibration;
use shirotaru_fusion::exchange::import_csv;
use shirotaru_fusion::filter::FilterConfig;
use shirotaru_fusion::fuse::{FuseConfig, fuse_session, lowpass_zero_phase};
use shirotaru_fusion::session::{EventKind, SessionData};
use shirotaru_fusion::tracker::ElevationTracker;
use thiserror::Error;

use crate::judge::{JudgeEvent, RoundJudge};
use crate::neutral::NeutralCapture;
use crate::pace::{PaceTolerance, TICKS_PER_SECOND, seconds_to_ticks};
use crate::pack::{
    CueEvent, ExpressionKey, PaceSegment, Pack, PackIssue, PackRound, SCHEMA_VERSION, decode,
    encode, hex, sha256, validate,
};
use crate::rounds::{Mechanic, ROUNDS, Symbol, round_spec};
use crate::selector::{InputEvent, SelectorConfig, StickInput};

/// Spacing of the baked expression keys in ticks (10 Hz).
pub const EXPRESSION_STEP_TICKS: u32 = 6;
/// Cut-off of the expression low-pass, Hz.
pub const EXPRESSION_LOWPASS_HZ: f64 = 2.0;
/// Shortest take that can be baked, seconds.
pub const MIN_TAKE_SECONDS: f64 = 1.0;
/// Smallest 95th-percentile angular rate of an opponent take that counts as
/// movement, rad/s (≈3 °/s); below it the take is sensor noise.
pub const MIN_ACTIVITY_RADPS: f64 = 0.05;
/// Share of the expected IMU samples each end must deliver in the interval.
pub const MIN_COVERAGE: f64 = 0.9;

fn default_hold_ms() -> u32 {
    SelectorConfig::default().hold_ms
}

/// Review state of a round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    /// Not yet reviewed.
    Pending,
    /// Approved against the written checklist.
    Reviewed,
    /// Rejected.
    Rejected,
}

/// Review and rights record of one round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Review {
    /// Review state.
    pub status: ReviewStatus,
    /// Which of the named reviewers approved this round.
    #[serde(default)]
    pub approved_by: Vec<String>,
    /// Consent and distribution rights are confirmed.
    #[serde(default)]
    pub rights_cleared: bool,
}

/// A recorded take referenced by the manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TakeRef {
    /// Path of the sensor CSV v2, relative to the manifest base.
    pub csv: String,
    /// Path of the matching `…_meta.json`.
    pub meta: Option<String>,
    /// SHA-256 of the CSV, hex.
    pub sha256: String,
    /// Selected interval `[start, end]` in µs since session-zero.
    #[serde(default)]
    pub trim_us: Option<[i64; 2]>,
}

/// One round of the manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ManifestRound {
    /// `r01`…`r10`.
    pub id: String,
    /// Animation clip ID.
    pub clip_id: String,
    /// Palette token or style ID.
    pub style_id: String,
    /// Abstract puzzle ID.
    pub puzzle_id: String,
    /// Text keys the round uses.
    #[serde(default)]
    pub text_keys: Vec<String>,
    /// Authored cue timings.
    #[serde(default)]
    pub cue_events: Vec<CueEvent>,
    /// Round length in ticks.
    pub duration_ticks: u32,
    /// The expected symbol of a choice round, set by its puzzle.
    #[serde(default)]
    pub symbols: Option<Vec<Symbol>>,
    /// The opponent cue take.
    pub opponent: TakeRef,
    /// The defender reference take.
    pub defender: TakeRef,
    /// Review and rights.
    pub review: Review,
    /// A synthetic fixture: never shipped.
    #[serde(default)]
    pub synthetic: bool,
}

/// The reviewed manifest that drives a build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    /// Content ID of the level.
    pub content_id: String,
    /// Hold duration used when segmenting the defender takes, milliseconds.
    #[serde(default = "default_hold_ms")]
    pub hold_ms: u32,
    /// The two named reviewers (primary and backup).
    #[serde(default)]
    pub reviewers: Vec<String>,
    /// The rounds, in any order; the pack is sorted by level order.
    pub rounds: Vec<ManifestRound>,
}

/// Where take files come from.
pub trait TakeSource {
    /// The bytes of `path`, or a message.
    fn read(&self, path: &str) -> Result<Vec<u8>, String>;
}

/// Files below a base directory; paths may not escape it.
pub struct DirSource(pub PathBuf);

impl TakeSource for DirSource {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let rel = Path::new(path);
        if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
            return Err("paths must be relative and stay inside the base directory".into());
        }
        std::fs::read(self.0.join(rel)).map_err(|e| e.to_string())
    }
}

/// Files held in memory (tests and generated fixtures).
#[derive(Default)]
pub struct MemSource(pub HashMap<String, Vec<u8>>);

impl TakeSource for MemSource {
    fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        self.0
            .get(path)
            .cloned()
            .ok_or_else(|| "no such file".to_string())
    }
}

/// Options of a build.
#[derive(Debug, Clone, Default)]
pub struct BuildOptions {
    /// Accept synthetic rounds (fixtures only; never for a release).
    pub allow_synthetic: bool,
    /// Asset and text keys that exist; `None` accepts every key.
    pub known_keys: Option<HashSet<String>>,
}

/// What is wrong with a take or a round.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum BuildErrorKind {
    /// The manifest itself is wrong.
    #[error("manifest: {0}")]
    Manifest(String),
    /// A file could not be read.
    #[error("cannot read {path}: {message}")]
    Read {
        /// The path.
        path: String,
        /// Why.
        message: String,
    },
    /// The CSV does not match the hash in the manifest.
    #[error("{path}: sha256 {found} does not match the manifest ({expected})")]
    HashMismatch {
        /// The path.
        path: String,
        /// Hash in the manifest.
        expected: String,
        /// Hash of the file.
        found: String,
    },
    /// The CSV or metadata cannot be parsed or validated.
    #[error("{path}: {message}")]
    Csv {
        /// The path.
        path: String,
        /// The typed error, with its line number where applicable.
        message: String,
    },
    /// Production takes need their metadata.
    #[error(
        "{0}: matching metadata is required; the approximate metadata-free replay is not used for production"
    )]
    MetadataRequired(String),
    /// The calibration snapshot holds unusable values.
    #[error("the calibration snapshot is not valid")]
    BadCalibration,
    /// The trim interval is empty, reversed or outside the data.
    #[error("the trim interval is ambiguous: {0}")]
    BadTrim(String),
    /// An end has too little data in the interval.
    #[error("the {end} end has {found} IMU samples in the interval, expected at least {needed}")]
    Coverage {
        /// `red` or `blue`.
        end: &'static str,
        /// Samples found.
        found: usize,
        /// Samples needed.
        needed: usize,
    },
    /// A declared gap inside the interval.
    #[error("a gap lies inside the selected interval at {t_us} µs")]
    GapInside {
        /// Start of the overlap.
        t_us: i64,
    },
    /// A clipped sample inside the interval.
    #[error("a clipped sample lies inside the selected interval at {t_us} µs")]
    ClipInside {
        /// Time of the first clipped sample.
        t_us: i64,
    },
    /// A re-zero inside the interval.
    #[error("a re-zero event lies inside the selected interval at {t_us} µs")]
    ReZeroInside {
        /// Time of the event.
        t_us: i64,
    },
    /// Too short to bake.
    #[error("the take is only {seconds:.2} s long")]
    TooShort {
        /// Length in seconds.
        seconds: f64,
    },
    /// No movement to turn into an expression.
    #[error("the opponent take has no movement")]
    FlatTake,
    /// The defender take does not start level and still.
    #[error("the defender take must begin level and still for half a second")]
    NoNeutral,
    /// The input gate closed during the defender take.
    #[error("the input gate closed at {t_us} µs: {reason}")]
    GateClosed {
        /// Time of the closure.
        t_us: i64,
        /// Why.
        reason: String,
    },
    /// The take does not produce the round's symbols.
    #[error("symbol {index} should be {expected:?} but the take has {got:?} (at {t_us} µs)")]
    SequenceMismatch {
        /// Position in the sequence.
        index: usize,
        /// What the round expects.
        expected: Option<Symbol>,
        /// What the take produced.
        got: Option<Symbol>,
        /// Time of the offending symbol, or of the end of the take.
        t_us: i64,
    },
    /// A judged segment could not be measured.
    #[error("segment {0} has no measurable duration of at least one tick")]
    BadSegment(usize),
    /// The round is not approved.
    #[error("the round is not reviewed")]
    NotReviewed,
    /// Rights are not confirmed.
    #[error("consent and distribution rights are not confirmed")]
    RightsNotCleared,
    /// Approval by someone who is not a named reviewer, or by nobody.
    #[error("review approval is missing or not by a named reviewer: {0}")]
    ReviewerPolicy(String),
    /// A synthetic round in a build that does not allow them.
    #[error("synthetic fixtures are never shipped")]
    Synthetic,
    /// The assembled pack breaks the rules of the level.
    #[error("the pack is invalid: {}", .0.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("; "))]
    Pack(Vec<PackIssue>),
    /// The pack could not be encoded.
    #[error("cannot encode the pack: {0}")]
    Encode(String),
}

/// A build error, with the round it belongs to.
#[derive(Debug, Clone, PartialEq, Error)]
pub struct BuildError {
    /// The round, when specific to one.
    pub round: Option<String>,
    /// What is wrong.
    pub kind: BuildErrorKind,
}

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.round {
            Some(r) => write!(f, "round {r}: {}", self.kind),
            None => write!(f, "{}", self.kind),
        }
    }
}

fn err(round: Option<&str>, kind: BuildErrorKind) -> BuildError {
    BuildError {
        round: round.map(str::to_string),
        kind,
    }
}

/// A validated take, trimmed and rebased to start at 0.
struct Take {
    data: SessionData,
    calibration: Calibration,
    sha256: String,
    trim: [i64; 2],
}

fn calibration_valid(c: &Calibration) -> bool {
    let finite = c.floor_zero.iter().all(|v| v.is_finite())
        && c.gyro_offset_radps.iter().flatten().all(|v| v.is_finite())
        && c.mag_ut_per_lsb.iter().all(|v| v.is_finite() && *v > 0.0)
        && c.yaw_offset_rad.is_finite()
        && c.field_ref_ut
            .is_none_or(|f| f.iter().all(|v| v.is_finite()))
        && c.mag.iter().flatten().all(|m| {
            m.ut_per_lsb.is_finite()
                && m.ut_per_lsb > 0.0
                && m.hard_iron.iter().all(|v| v.is_finite())
                && m.soft_iron.iter().flatten().all(|v| v.is_finite())
        });
    let norm = c.floor_zero.iter().map(|v| v * v).sum::<f64>();
    finite && norm > 1e-9 && c.accel_range_g > 0 && c.gyro_range_dps > 0
}

fn load_take(src: &dyn TakeSource, round: &str, take: &TakeRef) -> Result<Take, BuildError> {
    let r = Some(round);
    let csv = src.read(&take.csv).map_err(|message| {
        err(
            r,
            BuildErrorKind::Read {
                path: take.csv.clone(),
                message,
            },
        )
    })?;
    let found = hex(&sha256(&csv));
    if !found.eq_ignore_ascii_case(&take.sha256) {
        return Err(err(
            r,
            BuildErrorKind::HashMismatch {
                path: take.csv.clone(),
                expected: take.sha256.clone(),
                found,
            },
        ));
    }
    let meta_path = take
        .meta
        .as_ref()
        .ok_or_else(|| err(r, BuildErrorKind::MetadataRequired(take.csv.clone())))?;
    let meta = src.read(meta_path).map_err(|message| {
        err(
            r,
            BuildErrorKind::Read {
                path: meta_path.clone(),
                message,
            },
        )
    })?;
    let meta = String::from_utf8(meta).map_err(|e| {
        err(
            r,
            BuildErrorKind::Csv {
                path: meta_path.clone(),
                message: e.to_string(),
            },
        )
    })?;
    let imported = import_csv(&csv, Some(&meta), "").map_err(|e| {
        err(
            r,
            BuildErrorKind::Csv {
                path: take.csv.clone(),
                message: e.to_string(),
            },
        )
    })?;
    if imported.approximate {
        return Err(err(r, BuildErrorKind::MetadataRequired(take.csv.clone())));
    }
    if !calibration_valid(&imported.calibration) {
        return Err(err(r, BuildErrorKind::BadCalibration));
    }
    let data = imported.data;

    // The interval: by default the stretch both ends cover.
    let firsts = End2::map(|e| data.imu_of(e).next().map(|x| x.t_us));
    let lasts = End2::map(|e| data.imu_of(e).last().map(|x| x.t_us));
    let (Some(f0), Some(f1), Some(l0), Some(l1)) = (firsts.0, firsts.1, lasts.0, lasts.1) else {
        let end = if firsts.0.is_none() { "red" } else { "blue" };
        return Err(err(
            r,
            BuildErrorKind::Coverage {
                end,
                found: 0,
                needed: 1,
            },
        ));
    };
    let (lo, hi) = (f0.max(f1), l0.min(l1));
    let [start, end] = take.trim_us.unwrap_or([lo, hi]);
    if start >= end {
        return Err(err(
            r,
            BuildErrorKind::BadTrim(format!("start {start} is not before end {end}")),
        ));
    }
    if start < lo || end > hi {
        return Err(err(
            r,
            BuildErrorKind::BadTrim(format!("[{start}, {end}] is outside the data [{lo}, {hi}]")),
        ));
    }
    if let Some((a, _)) = data
        .gap_intervals()
        .into_iter()
        .find(|(a, b)| *a <= end && *b >= start)
    {
        return Err(err(r, BuildErrorKind::GapInside { t_us: a.max(start) }));
    }
    if let Some(e) = data
        .events
        .iter()
        .find(|e| e.kind == EventKind::ReZero && e.t_us >= start && e.t_us <= end)
    {
        return Err(err(r, BuildErrorKind::ReZeroInside { t_us: e.t_us }));
    }
    if let Some(row) = data
        .imu
        .iter()
        .find(|x| x.clipped && x.t_us >= start && x.t_us <= end)
    {
        return Err(err(r, BuildErrorKind::ClipInside { t_us: row.t_us }));
    }
    let seconds = (end - start) as f64 * 1e-6;
    let needed = (seconds * shirotaru_fusion::units::GRID_HZ * MIN_COVERAGE) as usize;
    for (name, end_id) in [
        ("red", shirotaru_proto::End::Red),
        ("blue", shirotaru_proto::End::Blue),
    ] {
        let found = data
            .imu_of(end_id)
            .filter(|x| x.t_us >= start && x.t_us <= end)
            .count();
        if found < needed {
            return Err(err(
                r,
                BuildErrorKind::Coverage {
                    end: name,
                    found,
                    needed,
                },
            ));
        }
    }
    let mut trimmed = SessionData::default();
    for x in data.imu.iter().filter(|x| x.t_us >= start && x.t_us <= end) {
        let mut x = *x;
        x.t_us -= start;
        trimmed.imu.push(x);
    }
    for x in data.mag.iter().filter(|x| x.t_us >= start && x.t_us <= end) {
        let mut x = *x;
        x.t_us -= start;
        trimmed.mag.push(x);
    }
    Ok(Take {
        data: trimmed,
        calibration: imported.calibration,
        sha256: found,
        trim: [start, end],
    })
}

/// A pair keyed by end, to keep the code above flat.
struct End2<T>(T, T);

impl<T> End2<T> {
    fn map(f: impl Fn(shirotaru_proto::End) -> T) -> Self {
        End2(f(shirotaru_proto::End::Red), f(shirotaru_proto::End::Blue))
    }
}

/// Why the defender events do not describe the round.
pub(crate) fn analyse_events(
    symbols: &[Symbol],
    events: &[InputEvent],
) -> Result<Vec<f64>, BuildErrorKind> {
    if let Some(InputEvent::GateClosed { reason, t_us }) = events
        .iter()
        .find(|e| matches!(e, InputEvent::GateClosed { .. }))
    {
        return Err(BuildErrorKind::GateClosed {
            t_us: *t_us,
            reason: format!("{reason:?}"),
        });
    }
    let confirms: Vec<(Symbol, i64)> = events
        .iter()
        .filter_map(|e| match e {
            InputEvent::Confirm { symbol, t_us } => Some((*symbol, *t_us)),
            _ => None,
        })
        .collect();
    let last_t = events.iter().map(event_time).max().unwrap_or(0);
    for i in 0..symbols.len().max(confirms.len()) {
        let (expected, got) = (symbols.get(i).copied(), confirms.get(i).copied());
        if expected != got.map(|g| g.0) {
            return Err(BuildErrorKind::SequenceMismatch {
                index: i,
                expected,
                got: got.map(|g| g.0),
                t_us: got.map_or(last_t, |g| g.1),
            });
        }
    }
    let n = symbols.len() - 1;
    let wide = PaceTolerance {
        min: 0.0,
        max: f64::MAX,
    };
    let mut judge = RoundJudge::new(symbols, &vec![1e6; n], wide)
        .map_err(|e| BuildErrorKind::Manifest(e.to_string()))?;
    let mut seconds = vec![None; n];
    for e in events {
        for j in judge.on_event(e) {
            if let JudgeEvent::SegmentJudged { segment, ratio } = j {
                seconds[segment] = Some(ratio);
            }
        }
    }
    seconds
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            s.filter(|s| seconds_to_ticks(*s) > 0)
                .ok_or(BuildErrorKind::BadSegment(i))
        })
        .collect()
}

fn event_time(e: &InputEvent) -> i64 {
    match e {
        InputEvent::Select { t_us, .. }
        | InputEvent::Leave { t_us, .. }
        | InputEvent::Confirm { t_us, .. }
        | InputEvent::Depart { t_us, .. }
        | InputEvent::GateClosed { t_us, .. } => *t_us,
    }
}

/// Runs the shared elevation tracker and selector over a defender take and
/// returns the duration in seconds of each judged segment.
fn defender_segments(
    take: &Take,
    symbols: &[Symbol],
    hold_ms: u32,
) -> Result<Vec<f64>, BuildErrorKind> {
    let mut tracker = ElevationTracker::new(take.calibration.clone(), FilterConfig::default());
    let mut frames = Vec::new();
    for row in &take.data.imu {
        frames.extend(tracker.push_row(row, false));
    }
    frames.extend(tracker.flush());
    // The last instants of a take have one end only; that is the end of the
    // data, not a tracking failure.
    while frames
        .last()
        .is_some_and(|f| f.ends.iter().any(Option::is_none))
    {
        frames.pop();
    }
    let mut capture = NeutralCapture::new();
    let mut input = StickInput::new(SelectorConfig {
        hold_ms,
        ..SelectorConfig::default()
    });
    let mut events = Vec::new();
    let mut armed = false;
    for f in &frames {
        if armed {
            events.extend(input.push(f));
        } else if let Some(neutral) = capture.push(f) {
            input.set_neutral(neutral);
            input.arm();
            armed = true;
        }
    }
    if !armed {
        return Err(BuildErrorKind::NoNeutral);
    }
    analyse_events(symbols, &events)
}

/// The expression channel: the combined angular-rate magnitude from the
/// fusion crate, low-passed at 2 Hz, normalised by its 95th percentile and
/// clamped, sampled coarsely. It encodes no position, direction or timing.
fn expression_keys(take: &Take, duration_ticks: u32) -> Result<Vec<ExpressionKey>, BuildErrorKind> {
    let fused = fuse_session(&take.data, &take.calibration, &FuseConfig::default());
    let times: Vec<f64> = fused.samples.iter().map(|s| s.t_s).collect();
    let mut rate: Vec<f64> = fused.samples.iter().map(|s| s.omega.norm()).collect();
    let (Some(&t0), Some(&t1)) = (times.first(), times.last()) else {
        return Err(BuildErrorKind::TooShort { seconds: 0.0 });
    };
    if t1 - t0 < MIN_TAKE_SECONDS {
        return Err(BuildErrorKind::TooShort { seconds: t1 - t0 });
    }
    lowpass_zero_phase(
        &mut rate,
        shirotaru_fusion::units::GRID_HZ,
        EXPRESSION_LOWPASS_HZ,
    );
    let mut sorted = rate.clone();
    sorted.sort_by(f64::total_cmp);
    let p95 = sorted[((sorted.len() as f64 * 0.95).ceil() as usize).clamp(1, sorted.len()) - 1];
    if p95 < MIN_ACTIVITY_RADPS {
        return Err(BuildErrorKind::FlatTake);
    }
    let last_tick = seconds_to_ticks(t1 - t0).min(duration_ticks);
    let mut ticks: Vec<u32> = (0..=last_tick)
        .step_by(EXPRESSION_STEP_TICKS as usize)
        .collect();
    if ticks.last() != Some(&last_tick) {
        ticks.push(last_tick);
    }
    let value_at = |t: f64| {
        let i = times.partition_point(|x| *x <= t);
        let v = match (i.checked_sub(1), times.get(i)) {
            (Some(a), Some(b)) => {
                let u = (t - times[a]) / (b - times[a]);
                rate[a] + (rate[i] - rate[a]) * u
            }
            (Some(a), None) => rate[a],
            _ => rate[0],
        };
        ((v / p95).clamp(0.0, 1.0) * 1000.0).round() / 1000.0
    };
    Ok(ticks
        .into_iter()
        .map(|tick| ExpressionKey {
            tick,
            value: value_at(t0 + f64::from(tick) / f64::from(TICKS_PER_SECOND)) as f32,
        })
        .collect())
}

/// Provenance of one round, for the build report (not for the app).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundReport {
    /// Round ID.
    pub id: String,
    /// SHA-256 of the opponent CSV.
    pub opponent_sha256: String,
    /// Trim of the opponent take.
    pub opponent_trim_us: [i64; 2],
    /// SHA-256 of the defender CSV.
    pub defender_sha256: String,
    /// Trim of the defender take.
    pub defender_trim_us: [i64; 2],
    /// Reviewers that approved the round.
    pub approved_by: Vec<String>,
    /// A synthetic fixture.
    pub synthetic: bool,
    /// Pace targets in ticks.
    pub pace_targets_ticks: Vec<u32>,
    /// Number of expression keys.
    pub expression_keys: usize,
}

/// The build report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildReport {
    /// Content ID.
    pub content_id: String,
    /// SHA-256 of the pack body, hex.
    pub pack_sha256: String,
    /// Per round.
    pub rounds: Vec<RoundReport>,
    /// Any synthetic fixture went into this pack: do not ship it.
    pub contains_synthetic: bool,
}

/// A finished build.
#[derive(Debug, Clone)]
pub struct BuildOutput {
    /// The pack.
    pub pack: Pack,
    /// Its container bytes.
    pub bytes: Vec<u8>,
    /// Provenance.
    pub report: BuildReport,
}

fn check_policy(
    manifest: &Manifest,
    round: &ManifestRound,
    opts: &BuildOptions,
) -> Result<(), BuildError> {
    let id = Some(round.id.as_str());
    if round.synthetic {
        return if opts.allow_synthetic {
            Ok(())
        } else {
            Err(err(id, BuildErrorKind::Synthetic))
        };
    }
    if round.review.status != ReviewStatus::Reviewed {
        return Err(err(id, BuildErrorKind::NotReviewed));
    }
    if !round.review.rights_cleared {
        return Err(err(id, BuildErrorKind::RightsNotCleared));
    }
    if round.review.approved_by.is_empty() {
        return Err(err(
            id,
            BuildErrorKind::ReviewerPolicy("nobody approved it".into()),
        ));
    }
    if let Some(who) = round
        .review
        .approved_by
        .iter()
        .find(|a| !manifest.reviewers.contains(a))
    {
        return Err(err(
            id,
            BuildErrorKind::ReviewerPolicy(format!("{who} is not a named reviewer")),
        ));
    }
    Ok(())
}

fn build_round(
    manifest: &Manifest,
    round: &ManifestRound,
    src: &dyn TakeSource,
) -> Result<(PackRound, RoundReport), BuildError> {
    let id = Some(round.id.as_str());
    let spec = round_spec(&round.id).ok_or_else(|| {
        err(
            id,
            BuildErrorKind::Manifest(format!("unknown round {}", round.id)),
        )
    })?;
    let symbols: Vec<Symbol> = match (&round.symbols, spec.mechanic) {
        (Some(s), Mechanic::Choice) if s.len() == 1 => s.clone(),
        (Some(_), _) => {
            return Err(err(
                id,
                BuildErrorKind::Manifest(
                    "symbols may only be set, to one symbol, for a choice round".into(),
                ),
            ));
        }
        (None, _) => spec.symbols.to_vec(),
    };
    let opponent = load_take(src, &round.id, &round.opponent)?;
    let defender = load_take(src, &round.id, &round.defender)?;
    let keys = expression_keys(&opponent, round.duration_ticks).map_err(|k| err(id, k))?;
    let seconds =
        defender_segments(&defender, &symbols, manifest.hold_ms).map_err(|k| err(id, k))?;
    let targets: Vec<u32> = seconds.iter().map(|s| seconds_to_ticks(*s)).collect();
    let pace_segments = targets
        .iter()
        .enumerate()
        .map(|(i, t)| PaceSegment {
            from: i as u8,
            to: i as u8 + 1,
            target_ticks: *t,
        })
        .collect();
    let report = RoundReport {
        id: round.id.clone(),
        opponent_sha256: opponent.sha256,
        opponent_trim_us: opponent.trim,
        defender_sha256: defender.sha256,
        defender_trim_us: defender.trim,
        approved_by: round.review.approved_by.clone(),
        synthetic: round.synthetic,
        pace_targets_ticks: targets,
        expression_keys: keys.len(),
    };
    let pack_round = PackRound {
        id: round.id.clone(),
        clip_id: round.clip_id.clone(),
        style_id: round.style_id.clone(),
        puzzle_id: round.puzzle_id.clone(),
        text_keys: round.text_keys.clone(),
        symbols,
        duration_ticks: round.duration_ticks,
        cue_events: round.cue_events.clone(),
        expression_keys: keys,
        pace_segments,
    };
    Ok((pack_round, report))
}

/// Builds the pack from a manifest and its takes.
///
/// Rounds are sorted by level order, every take is validated, and the
/// assembled pack is checked against the rules of the level before it is
/// returned. Identical inputs give identical bytes.
pub fn build_pack(
    manifest: &Manifest,
    src: &dyn TakeSource,
    opts: &BuildOptions,
) -> Result<BuildOutput, BuildError> {
    if manifest.content_id.is_empty() {
        return Err(err(
            None,
            BuildErrorKind::Manifest("content_id is empty".into()),
        ));
    }
    let all_synthetic = !manifest.rounds.is_empty() && manifest.rounds.iter().all(|r| r.synthetic);
    let distinct: HashSet<&String> = manifest.reviewers.iter().collect();
    if distinct.len() < 2 && !all_synthetic {
        return Err(err(
            None,
            BuildErrorKind::Manifest(
                "two named reviewers (primary and backup) are required".into(),
            ),
        ));
    }
    let mut rounds: Vec<&ManifestRound> = manifest.rounds.iter().collect();
    rounds.sort_by_key(|r| {
        (
            ROUNDS
                .iter()
                .position(|s| s.id == r.id)
                .unwrap_or(usize::MAX),
            r.id.clone(),
        )
    });
    let mut pack_rounds = Vec::new();
    let mut reports = Vec::new();
    for round in rounds {
        check_policy(manifest, round, opts)?;
        let (p, r) = build_round(manifest, round, src)?;
        pack_rounds.push(p);
        reports.push(r);
    }
    let pack = Pack {
        schema_version: SCHEMA_VERSION,
        content_id: manifest.content_id.clone(),
        ticks_per_second: TICKS_PER_SECOND,
        rounds: pack_rounds,
    };
    let resolves = |key: &str| opts.known_keys.as_ref().is_none_or(|k| k.contains(key));
    let issues = validate(&pack, &resolves);
    if !issues.is_empty() {
        return Err(err(None, BuildErrorKind::Pack(issues)));
    }
    let bytes = encode(&pack).map_err(|e| err(None, BuildErrorKind::Encode(e.to_string())))?;
    let report = BuildReport {
        content_id: pack.content_id.clone(),
        pack_sha256: hex(&decode(&bytes)
            .map_err(|e| err(None, BuildErrorKind::Encode(e.to_string())))?
            .hash),
        contains_synthetic: reports.iter().any(|r| r.synthetic),
        rounds: reports,
    };
    Ok(BuildOutput {
        pack,
        bytes,
        report,
    })
}

#[cfg(test)]
mod tests {
    use shirotaru_fusion::tracker::{ElevationFrame, EndElevation};

    use super::*;
    use crate::synthetic::{self, fixture_manifest};

    fn exact_frame(t_ms: i64, deg: f64) -> ElevationFrame {
        let e = Some(EndElevation {
            deg,
            clipped: false,
            degraded: false,
        });
        ElevationFrame {
            t_us: t_ms * 1000,
            ends: [e, e],
        }
    }

    #[test]
    fn exact_profiles_give_exact_segments_through_the_shared_rules() {
        let symbols = [Symbol::Bar, Symbol::Circle, Symbol::Bar, Symbol::Diamond];
        let knots = synthetic::defender_knots(&symbols, &[1.0, 1.2, 0.9, 1.0]);
        let mut input = StickInput::new(SelectorConfig::default());
        input.set_neutral([0.0, 0.0]);
        input.arm();
        let total = knots.last().unwrap().0;
        let mut events = Vec::new();
        for ms in 0..(total * 1000.0) as i64 {
            events.extend(input.push(&exact_frame(
                ms,
                synthetic::profile_at(&knots, ms as f64 / 1000.0),
            )));
        }
        let secs = analyse_events(&symbols, &events).unwrap();
        assert_eq!(secs.len(), 3);
        // Bar→Circle: the stick departs 2° from rest (u≈0.13) and enters +10°
        // (u≈0.67) of a 1.2 s move.
        assert!(secs[0] > 0.5 && secs[0] < 0.75, "{secs:?}");
        assert!(secs.iter().all(|s| *s > 0.3 && *s < 0.8), "{secs:?}");
    }

    #[test]
    fn analyse_reports_wrong_missing_and_extra_symbols() {
        let sel = |s, t| InputEvent::Select { symbol: s, t_us: t };
        let con = |s, t| InputEvent::Confirm { symbol: s, t_us: t };
        let lea = |s, t| InputEvent::Leave { symbol: s, t_us: t };
        let ok = [
            sel(Symbol::Bar, 0),
            con(Symbol::Bar, 400_000),
            lea(Symbol::Bar, 600_000),
            sel(Symbol::Circle, 1_200_000),
            con(Symbol::Circle, 1_600_000),
        ];
        let secs = analyse_events(&[Symbol::Bar, Symbol::Circle], &ok).unwrap();
        assert!((secs[0] - 0.6).abs() < 1e-9);

        let wrong = [sel(Symbol::Circle, 0), con(Symbol::Circle, 400_000)];
        assert_eq!(
            analyse_events(&[Symbol::Bar, Symbol::Circle], &wrong).unwrap_err(),
            BuildErrorKind::SequenceMismatch {
                index: 0,
                expected: Some(Symbol::Bar),
                got: Some(Symbol::Circle),
                t_us: 400_000
            }
        );
        let short = &ok[..2];
        assert_eq!(
            analyse_events(&[Symbol::Bar, Symbol::Circle], short).unwrap_err(),
            BuildErrorKind::SequenceMismatch {
                index: 1,
                expected: Some(Symbol::Circle),
                got: None,
                t_us: 400_000
            }
        );
        let mut extra = ok.to_vec();
        extra.push(lea(Symbol::Circle, 1_700_000));
        extra.push(sel(Symbol::Diamond, 1_800_000));
        extra.push(con(Symbol::Diamond, 2_200_000));
        assert!(matches!(
            analyse_events(&[Symbol::Bar, Symbol::Circle], &extra).unwrap_err(),
            BuildErrorKind::SequenceMismatch {
                index: 2,
                expected: None,
                got: Some(Symbol::Diamond),
                ..
            }
        ));
        let closed = [InputEvent::GateClosed {
            reason: crate::selector::GateReason::Missing,
            t_us: 5,
        }];
        assert!(matches!(
            analyse_events(&[Symbol::Bar], &closed).unwrap_err(),
            BuildErrorKind::GateClosed { t_us: 5, .. }
        ));
        // No Leave and a zero-length segment: nothing measurable.
        let no_gap = [
            con(Symbol::Bar, 0),
            sel(Symbol::Circle, 0),
            con(Symbol::Circle, 0),
        ];
        assert_eq!(
            analyse_events(&[Symbol::Bar, Symbol::Circle], &no_gap).unwrap_err(),
            BuildErrorKind::BadSegment(0)
        );
        // A single symbol has no segments.
        assert_eq!(
            analyse_events(
                &[Symbol::Bar],
                &[sel(Symbol::Bar, 0), con(Symbol::Bar, 400_000)]
            )
            .unwrap(),
            Vec::<f64>::new()
        );
    }

    #[test]
    fn the_calibration_check_rejects_unusable_values() {
        let good = Calibration::standard();
        assert!(calibration_valid(&good));
        let mut c = good.clone();
        c.floor_zero = [0.0; 4];
        assert!(!calibration_valid(&c));
        c = good.clone();
        c.floor_zero[1] = f64::NAN;
        assert!(!calibration_valid(&c));
        c = good.clone();
        c.gyro_offset_radps[1][2] = f64::INFINITY;
        assert!(!calibration_valid(&c));
        c = good.clone();
        c.mag_ut_per_lsb[0] = 0.0;
        assert!(!calibration_valid(&c));
        c = good.clone();
        c.yaw_offset_rad = f64::NAN;
        assert!(!calibration_valid(&c));
        c = good.clone();
        c.field_ref_ut = Some([1.0, f64::NAN, 0.0]);
        assert!(!calibration_valid(&c));
        c = good.clone();
        c.accel_range_g = 0;
        assert!(!calibration_valid(&c));
        c = good.clone();
        let mut m =
            shirotaru_fusion::calib::MagCalibration::uncalibrated(shirotaru_proto::End::Red, 0.01);
        m.hard_iron[0] = f64::NAN;
        c.mag[0] = Some(m.clone());
        assert!(!calibration_valid(&c));
        m.hard_iron[0] = 0.0;
        m.ut_per_lsb = -1.0;
        c.mag[0] = Some(m.clone());
        assert!(!calibration_valid(&c));
        m.ut_per_lsb = 0.01;
        m.soft_iron[1][1] = f64::INFINITY;
        c.mag[0] = Some(m);
        assert!(!calibration_valid(&c));
    }

    #[test]
    fn a_full_synthetic_level_builds_deterministically() {
        let (manifest, files) = fixture_manifest(7);
        let src = MemSource(files);
        let opts = BuildOptions {
            allow_synthetic: true,
            known_keys: None,
        };
        let a = build_pack(&manifest, &src, &opts).unwrap();
        let b = build_pack(&manifest, &src, &opts).unwrap();
        assert_eq!(a.bytes, b.bytes, "identical inputs give identical bytes");
        assert_eq!(a.pack.rounds.len(), 10);
        assert!(a.report.contains_synthetic);
        assert_eq!(a.report.pack_sha256.len(), 64);
        let r10 = &a.pack.rounds[9];
        assert_eq!(
            r10.symbols,
            vec![Symbol::Bar, Symbol::Circle, Symbol::Bar, Symbol::Diamond]
        );
        assert_eq!(r10.pace_segments.len(), 3);
        assert_eq!(a.pack.rounds[0].pace_segments.len(), 0);
        assert!(
            r10.expression_keys
                .windows(2)
                .all(|w| w[0].tick < w[1].tick)
        );
        assert!(
            r10.expression_keys
                .iter()
                .all(|k| (0.0..=1.0).contains(&k.value))
        );
        assert!(
            r10.expression_keys.iter().any(|k| k.value > 0.9),
            "the p95 normalisation reaches the top"
        );
        // Segment durations follow the designed move times within a few ticks.
        let design = synthetic::expected_segments(&r10.symbols, &synthetic::move_times(9));
        for (seg, want) in r10.pace_segments.iter().zip(design) {
            let want_ticks = seconds_to_ticks(want) as i64;
            assert!(
                (i64::from(seg.target_ticks) - want_ticks).abs() <= 5,
                "{} vs {}",
                seg.target_ticks,
                want_ticks
            );
        }
        assert_eq!(a.report.rounds[9].pace_targets_ticks.len(), 3);
        let json = serde_json::to_string(&a.report).unwrap();
        assert!(json.contains("opponent_sha256"));
    }

    #[test]
    fn the_report_keeps_provenance_out_of_the_pack() {
        let (manifest, files) = fixture_manifest(3);
        let out = build_pack(
            &manifest,
            &MemSource(files),
            &BuildOptions {
                allow_synthetic: true,
                known_keys: None,
            },
        )
        .unwrap();
        let text = String::from_utf8_lossy(&out.bytes);
        assert!(
            !text.contains("opponent_r01.csv")
                && !text.contains(&out.report.rounds[0].defender_sha256)
        );
        let loaded = crate::pack::load(&out.bytes, &|_| true).unwrap();
        assert_eq!(loaded.pack, out.pack);
    }

    fn base() -> (Manifest, HashMap<String, Vec<u8>>) {
        fixture_manifest(5)
    }

    #[track_caller]
    fn build_err(m: &Manifest, files: HashMap<String, Vec<u8>>, opts: &BuildOptions) -> BuildError {
        build_pack(m, &MemSource(files), opts).unwrap_err()
    }

    fn allow() -> BuildOptions {
        BuildOptions {
            allow_synthetic: true,
            known_keys: None,
        }
    }

    #[test]
    fn policy_blocks_unreviewed_synthetic_and_unapproved_rounds() {
        let (mut m, files) = base();
        let e = build_err(&m, files.clone(), &BuildOptions::default());
        assert_eq!(e.kind, BuildErrorKind::Synthetic);
        assert!(e.to_string().starts_with("round r01:"));

        // Real rounds: flip the fixture to non-synthetic and walk the policy.
        for r in &mut m.rounds {
            r.synthetic = false;
        }
        assert!(
            matches!(build_err(&m, files.clone(), &allow()).kind, BuildErrorKind::Manifest(ref s) if s.contains("two named reviewers"))
        );
        m.reviewers = vec!["Primary".into(), "Backup".into()];
        assert_eq!(
            build_err(&m, files.clone(), &allow()).kind,
            BuildErrorKind::NotReviewed
        );
        m.rounds[0].review.status = ReviewStatus::Reviewed;
        assert_eq!(
            build_err(&m, files.clone(), &allow()).kind,
            BuildErrorKind::RightsNotCleared
        );
        m.rounds[0].review.rights_cleared = true;
        assert!(matches!(
            build_err(&m, files.clone(), &allow()).kind,
            BuildErrorKind::ReviewerPolicy(_)
        ));
        m.rounds[0].review.approved_by = vec!["Stranger".into()];
        let e = build_err(&m, files.clone(), &allow());
        assert!(matches!(&e.kind, BuildErrorKind::ReviewerPolicy(s) if s.contains("Stranger")));
        // Approve every round properly: now the build goes through.
        for r in &mut m.rounds {
            r.review = Review {
                status: ReviewStatus::Reviewed,
                approved_by: vec!["Primary".into(), "Backup".into()],
                rights_cleared: true,
            };
        }
        let out = build_pack(&m, &MemSource(files), &BuildOptions::default()).unwrap();
        assert!(!out.report.contains_synthetic);
        assert_eq!(out.report.rounds[0].approved_by, vec!["Primary", "Backup"]);
    }

    #[test]
    fn manifest_level_problems_are_reported() {
        let (mut m, files) = base();
        m.content_id.clear();
        assert!(matches!(
            build_err(&m, files.clone(), &allow()).kind,
            BuildErrorKind::Manifest(_)
        ));
        let (mut m, files) = base();
        m.rounds[1].id = "r99".into();
        let e = build_err(&m, files.clone(), &allow());
        assert!(e.kind.to_string().contains("unknown round"), "{e}");
        let (mut m, files) = base();
        m.rounds[0].symbols = Some(vec![Symbol::Bar]);
        assert!(
            matches!(build_err(&m, files.clone(), &allow()).kind, BuildErrorKind::Manifest(ref s) if s.contains("choice"))
        );
        let (mut m, files) = base();
        m.rounds[6].symbols = Some(vec![Symbol::Bar, Symbol::Circle]);
        assert!(matches!(
            build_err(&m, files, &allow()).kind,
            BuildErrorKind::Manifest(_)
        ));
        let empty = Manifest {
            content_id: "x".into(),
            hold_ms: 400,
            reviewers: vec![],
            rounds: vec![],
        };
        let e = build_pack(&empty, &MemSource::default(), &allow()).unwrap_err();
        assert!(matches!(e.kind, BuildErrorKind::Manifest(_)));
    }

    #[test]
    fn a_choice_round_may_name_its_symbol() {
        let (mut m, mut files) = base();
        // r07 asks for Bar in this puzzle: regenerate its defender take.
        m.rounds[6].symbols = Some(vec![Symbol::Bar]);
        let take = synthetic::defender_take(&[Symbol::Bar], &[1.0], 99);
        let name = m.rounds[6].defender.csv.clone();
        m.rounds[6].defender.sha256 = hex(&sha256(&take.csv));
        files.insert(name, take.csv);
        files.insert(
            m.rounds[6].defender.meta.clone().unwrap(),
            take.meta.into_bytes(),
        );
        let out = build_pack(&m, &MemSource(files), &allow()).unwrap();
        assert_eq!(out.pack.rounds[6].symbols, vec![Symbol::Bar]);
    }

    #[test]
    fn take_files_are_verified() {
        let (m, files) = base();
        // Missing file.
        let mut f = files.clone();
        f.remove(&m.rounds[0].opponent.csv);
        let e = build_err(&m, f, &allow());
        assert!(matches!(e.kind, BuildErrorKind::Read { .. }), "{e}");
        // Changed bytes.
        let mut f = files.clone();
        f.get_mut(&m.rounds[0].opponent.csv).unwrap().push(b'\n');
        assert!(matches!(
            build_err(&m, f, &allow()).kind,
            BuildErrorKind::HashMismatch { .. }
        ));
        // No metadata reference.
        let mut m2 = m.clone();
        m2.rounds[0].opponent.meta = None;
        assert!(matches!(
            build_err(&m2, files.clone(), &allow()).kind,
            BuildErrorKind::MetadataRequired(_)
        ));
        // Missing or garbled metadata file.
        let mut f = files.clone();
        f.remove(m.rounds[0].opponent.meta.as_ref().unwrap());
        assert!(matches!(
            build_err(&m, f, &allow()).kind,
            BuildErrorKind::Read { .. }
        ));
        let mut f = files.clone();
        f.insert(m.rounds[0].opponent.meta.clone().unwrap(), vec![0xFF, 0xFE]);
        assert!(matches!(
            build_err(&m, f, &allow()).kind,
            BuildErrorKind::Csv { .. }
        ));
        let mut f = files.clone();
        f.insert(
            m.rounds[0].opponent.meta.clone().unwrap(),
            b"{\"not\":\"meta\"}".to_vec(),
        );
        assert!(matches!(
            build_err(&m, f, &allow()).kind,
            BuildErrorKind::Csv { .. }
        ));
        // A CSV the importer rejects, with a matching hash.
        let mut f = files.clone();
        let bad = b"t_us,end\n1,red\n".to_vec();
        let mut m3 = m.clone();
        m3.rounds[0].opponent.sha256 = hex(&sha256(&bad));
        f.insert(m.rounds[0].opponent.csv.clone(), bad);
        assert!(matches!(
            build_err(&m3, f, &allow()).kind,
            BuildErrorKind::Csv { .. }
        ));
    }

    #[test]
    fn dir_source_reads_files_but_not_outside_the_base() {
        let dir = std::env::temp_dir().join(format!("shirotaru-dirsource-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.csv"), b"hi").unwrap();
        let src = DirSource(dir.clone());
        assert_eq!(src.read("a.csv").unwrap(), b"hi");
        assert!(src.read("../a.csv").is_err());
        assert!(src.read("/etc/passwd").is_err());
        assert!(src.read("missing.csv").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(MemSource::default().read("x").is_err());
    }

    /// Rewrites one take of round r04 with a modified session and rebuilds.
    #[track_caller]
    fn with_defender(f: impl FnOnce(&mut shirotaru_fusion::session::SessionData)) -> BuildError {
        let (mut m, mut files) = base();
        let round = &mut m.rounds[3];
        let csv = files[&round.defender.csv].clone();
        let (mut data, _) = shirotaru_fusion::csvfmt::read_csv(csv.as_slice()).unwrap();
        f(&mut data);
        let bytes = shirotaru_fusion::csvfmt::to_csv_string(&data)
            .unwrap()
            .into_bytes();
        round.defender.sha256 = hex(&sha256(&bytes));
        files.insert(round.defender.csv.clone(), bytes);
        build_err(&m, files, &allow())
    }

    #[test]
    fn unusable_takes_are_rejected_for_their_reason() {
        use shirotaru_fusion::session::{EventKind, EventRow};
        use shirotaru_proto::End;
        let e = with_defender(|d| {
            d.events.push(EventRow {
                t_us: 3_000_000,
                kind: EventKind::ReZero,
            })
        });
        assert!(
            matches!(e.kind, BuildErrorKind::ReZeroInside { t_us: 3_000_000 }),
            "{e}"
        );
        let e = with_defender(|d| {
            d.events.push(EventRow {
                t_us: 2_000_000,
                kind: EventKind::GapStart,
            });
            d.events.push(EventRow {
                t_us: 2_500_000,
                kind: EventKind::GapEnd,
            });
        });
        assert!(matches!(e.kind, BuildErrorKind::GapInside { .. }), "{e}");
        // CSV carries no clip flag: saturated raw counts are what marks a clipped sample.
        let e = with_defender(|d| d.imu[200].raw = Some([i16::MAX, 0, 0, 0, 0, 2048]));
        assert!(matches!(e.kind, BuildErrorKind::ClipInside { .. }), "{e}");
        let e = with_defender(|d| d.imu.retain(|r| r.end == End::Red));
        assert!(matches!(e.kind, BuildErrorKind::Coverage { .. }), "{e}");
        let e = with_defender(|d| {
            // Half of the red samples go missing.
            let mut n = 0;
            d.imu.retain(|r| {
                n += usize::from(r.end == End::Red);
                r.end == End::Blue || n % 2 == 0
            });
        });
        assert!(
            matches!(e.kind, BuildErrorKind::Coverage { end: "red", .. }),
            "{e}"
        );
    }

    #[test]
    fn trims_must_be_unambiguous_and_the_take_must_be_long_enough() {
        let (mut m, files) = base();
        m.rounds[3].defender.trim_us = Some([5_000_000, 1_000_000]);
        assert!(matches!(
            build_err(&m, files.clone(), &allow()).kind,
            BuildErrorKind::BadTrim(_)
        ));
        let (mut m, files) = base();
        m.rounds[3].defender.trim_us = Some([-1_000_000, 2_000_000]);
        assert!(matches!(
            build_err(&m, files.clone(), &allow()).kind,
            BuildErrorKind::BadTrim(_)
        ));
        let (mut m, files) = base();
        m.rounds[3].opponent.trim_us = Some([1_000_000, 1_500_000]);
        let e = build_err(&m, files.clone(), &allow());
        assert!(matches!(e.kind, BuildErrorKind::TooShort { .. }), "{e}");
        assert!(e.kind.to_string().contains("0."));
        // A valid trim is recorded in the report.
        let (mut m, files) = base();
        m.rounds[0].opponent.trim_us = Some([500_000, 5_000_000]);
        let out = build_pack(&m, &MemSource(files), &allow()).unwrap();
        assert_eq!(out.report.rounds[0].opponent_trim_us, [500_000, 5_000_000]);
    }

    #[test]
    fn a_motionless_opponent_take_cannot_be_baked() {
        let (mut m, mut files) = base();
        let still = synthetic::still_take(4.0, 3);
        let r = &mut m.rounds[0];
        r.opponent.sha256 = hex(&sha256(&still.csv));
        files.insert(r.opponent.csv.clone(), still.csv);
        files.insert(r.opponent.meta.clone().unwrap(), still.meta.into_bytes());
        assert_eq!(
            build_err(&m, files, &allow()).kind,
            BuildErrorKind::FlatTake
        );
    }

    #[test]
    fn a_defender_take_with_the_wrong_symbols_names_the_first_mismatch() {
        let (mut m, mut files) = base();
        // r04 expects Bar then Circle; record Circle then Bar instead.
        let take = synthetic::defender_take(&[Symbol::Circle, Symbol::Bar], &[1.0, 1.2], 11);
        let r = &mut m.rounds[3];
        r.defender.sha256 = hex(&sha256(&take.csv));
        files.insert(r.defender.csv.clone(), take.csv);
        files.insert(r.defender.meta.clone().unwrap(), take.meta.into_bytes());
        let e = build_err(&m, files, &allow());
        assert_eq!(e.round.as_deref(), Some("r04"));
        assert!(
            matches!(
                e.kind,
                BuildErrorKind::SequenceMismatch {
                    index: 0,
                    expected: Some(Symbol::Bar),
                    got: Some(Symbol::Circle),
                    ..
                }
            ),
            "{e}"
        );
        assert!(e.to_string().contains("round r04: symbol 0"));
    }

    #[test]
    fn unresolved_keys_fail_the_build() {
        let (m, files) = base();
        let known: HashSet<String> = ["ink".to_string()].into();
        let e = build_err(
            &m,
            files,
            &BuildOptions {
                allow_synthetic: true,
                known_keys: Some(known),
            },
        );
        assert!(
            matches!(e.kind, BuildErrorKind::Pack(ref v) if !v.is_empty()),
            "{e}"
        );
        assert!(e.to_string().contains("does not resolve"));
    }

    #[test]
    fn duplicate_and_missing_rounds_fail_pack_validation() {
        let (mut m, files) = base();
        m.rounds.pop();
        let e = build_err(&m, files.clone(), &allow());
        assert!(e.to_string().contains("r10 is missing"), "{e}");
        let (mut m, files) = base();
        let dup = m.rounds[0].clone();
        m.rounds.push(dup);
        let e = build_err(&m, files, &allow());
        assert!(e.to_string().contains("more than once"), "{e}");
    }

    #[test]
    fn manifests_round_trip_through_json() {
        let (m, _) = base();
        let json = serde_json::to_string_pretty(&m).unwrap();
        assert_eq!(serde_json::from_str::<Manifest>(&json).unwrap(), m);
        let minimal = r#"{"content_id":"x","rounds":[]}"#;
        let parsed: Manifest = serde_json::from_str(minimal).unwrap();
        assert_eq!(parsed.hold_ms, 400);
        assert!(parsed.reviewers.is_empty());
    }
}
