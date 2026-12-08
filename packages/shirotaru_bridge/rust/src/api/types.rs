//! Plain data that crosses the bridge. Dart receives each of these as an
//! immutable class; large arrays travel as typed lists.

/// One of the two stick ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndId {
    /// The red end: points at shomen in the floor-zero pose.
    Red,
    /// The blue end: points at the user in the floor-zero pose.
    Blue,
}

/// Where the heading comes from right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadingSourceDto {
    /// A trusted magnetic field holds the heading.
    Magnetic,
    /// Gyro integration only.
    GyroOnly,
}

/// Which ends contributed to a pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndsUsedDto {
    /// Red and blue.
    Both,
    /// Only the red end.
    Red,
    /// Only the blue end.
    Blue,
}

/// Whether live scoring may use the latest pose (plan.md Phase 2: missing IMU
/// data pauses coaching, it is not a heading warning).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackingState {
    /// Fresh data from both ends.
    Ok,
    /// No pose has been computed yet.
    NoPose,
    /// One end is silent; scoring and cues are paused.
    MissingEnd(EndId),
}

/// The stick pose at one instant, room frame (X forward, Y left, Z up).
#[derive(Debug, Clone, PartialEq)]
pub struct PoseDto {
    /// Seconds since session-zero (or since the first sample before it).
    pub t_s: f64,
    /// Body-to-room rotation as four numbers `w, x, y, z`.
    pub quat_wxyz: Vec<f64>,
    /// Elevation of the thrust axis above the horizontal, degrees.
    pub elevation_deg: f64,
    /// Azimuth of the thrust axis from shomen, degrees, positive to the left.
    pub azimuth_deg: f64,
    /// Twist about the stick axis, degrees.
    pub roll_deg: f64,
    /// Heading uncertainty bound, degrees.
    pub yaw_sigma_deg: f64,
    /// Where the heading comes from.
    pub heading: HeadingSourceDto,
    /// Which ends fed this pose.
    pub ends: EndsUsedDto,
}

/// Per-plane errors against a target, degrees (plan.md §2.4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneErrorsDto {
    /// Left/right (rotation about Z).
    pub xy_deg: f64,
    /// Up/down (rotation about Y).
    pub xz_deg: f64,
    /// Twist (rotation about X).
    pub yz_deg: f64,
    /// Worst error among the planes the target uses.
    pub worst_used_deg: f64,
    /// Every used plane is within the margin.
    pub on_target: bool,
}

/// A thrust drill target (plan.md Phase 6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrillConfig {
    /// Elevation above the horizontal, degrees.
    pub elevation_deg: f64,
    /// Azimuth from shomen, degrees, positive to the left.
    pub azimuth_deg: f64,
    /// Roll; `None` ignores the YZ plane.
    pub roll_deg: Option<f64>,
    /// Margin as a percentage of 45°, 1–100.
    pub margin_pct: f64,
    /// Shortest beep interval, milliseconds.
    pub min_interval_ms: f64,
}

/// What the live session scores.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LiveMode {
    /// Record only.
    Free,
    /// A thrust drill.
    Drill(DrillConfig),
}

/// What the beep scheduler should do.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CueCommand {
    /// On target: silence.
    Silence,
    /// Beep every this many milliseconds.
    Every(f64),
}

/// A click or long press, derived from the button edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestureDto {
    /// Released before the long-press threshold.
    Click,
    /// Held past the threshold.
    LongPress,
}

/// Raw button edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonEdge {
    /// Went down.
    PressStart,
    /// Came up.
    PressEnd,
}

/// Battery state reported by the gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryDto {
    /// Estimated state of charge, percent; `None` when the pin is left out.
    pub soc_pct: Option<u8>,
    /// Cell voltage in millivolts.
    pub millivolts: Option<u16>,
    /// Charging, when the hardware knows.
    pub charging: Option<bool>,
}

/// Counters per end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndDiagnosticsDto {
    /// IMU bus errors.
    pub imu_bus_errors: u32,
    /// Magnetometer bus errors.
    pub mag_bus_errors: u32,
    /// Magnetometer samples skipped.
    pub mag_skipped: u32,
    /// Magnetometer overflows.
    pub mag_overflow: u32,
    /// IMU FIFO overruns.
    pub fifo_overruns: u32,
}

/// The gateway's periodic diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiagnosticsDto {
    /// Red end counters.
    pub red: EndDiagnosticsDto,
    /// Blue end counters.
    pub blue: EndDiagnosticsDto,
    /// Packets dropped by the gateway.
    pub dropped_packets: u32,
    /// Ring buffer high-water mark, percent.
    pub ring_high_water_pct: u8,
    /// Frames the gateway received corrupted.
    pub bad_frames: u32,
    /// Paired: sync residual in microseconds.
    pub sync_residual_us: Option<i32>,
    /// Paired: missed sync beacons.
    pub missed_beacons: Option<u32>,
}

/// One magnetometer's identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MagPartDto {
    /// `none`, `qmc5883l`, `hmc5883l` or `unsupported`.
    pub part: MagPartKind,
    /// Output data rate, Hz.
    pub odr_hz: u8,
    /// Full-scale range, milligauss.
    pub range_mg: u16,
}

/// Magnetometer chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagPartKind {
    /// None fitted or detected.
    None,
    /// QMC5883L.
    Qmc5883l,
    /// HMC5883L.
    Hmc5883l,
    /// Something the firmware cannot drive.
    Unsupported,
}

/// What the gateway says about itself.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfoDto {
    /// Protocol major.
    pub proto_major: u8,
    /// Protocol minor.
    pub proto_minor: u8,
    /// Firmware version, `major.minor.patch`.
    pub firmware: String,
    /// Increments on every boot.
    pub boot_id: u32,
    /// `true` for `paired`, `false` for `single`.
    pub paired: bool,
    /// Stick id, also in the advertised name.
    pub stick_id: u8,
    /// Battery sense pin fitted.
    pub battery_sense: bool,
    /// Magnetometer of the red end.
    pub mag_red: MagPartDto,
    /// Magnetometer of the blue end.
    pub mag_blue: MagPartDto,
    /// IMU output data rate, Hz.
    pub imu_odr_hz: u16,
    /// Accelerometer full scale, g.
    pub accel_range_g: u8,
    /// Gyroscope full scale, dps.
    pub gyro_range_dps: u16,
    /// Paired: a follower has joined.
    pub follower_present: bool,
    /// Pairing is open (bond reset).
    pub pairing_open: bool,
}

/// Who owns the stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerDto {
    /// Nobody.
    None,
    /// This app.
    Trainer,
    /// The game.
    Game,
}

/// Outcome of the last command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandResultDto {
    /// Applied.
    Ok,
    /// The nonce was not the owner's.
    NotOwner,
    /// Another app owns the stick.
    Busy,
    /// A value was out of range.
    OutOfRange,
}

/// The stick's applied configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigReportDto {
    /// Who owns the stick.
    pub owner: OwnerDto,
    /// Stillness timeout while idle, seconds.
    pub idle_timeout_s: u16,
    /// Stillness timeout while active, seconds.
    pub active_timeout_s: u16,
    /// Result of the last command.
    pub last_result: CommandResultDto,
}

/// Something that happened, delivered with a frame's result.
#[derive(Debug, Clone, PartialEq)]
pub enum LiveEvent {
    /// A button edge, and the gesture it completed or reached.
    Button {
        /// Which edge.
        edge: ButtonEdge,
        /// Gateway time, microseconds.
        t_us: u64,
        /// Click or long press, when this frame decided one.
        gesture: Option<GestureDto>,
    },
    /// A long press reached its threshold while the button is still down.
    LongPressReached,
    /// Battery report.
    Battery(BatteryDto),
    /// Periodic diagnostics.
    Diagnostics(DiagnosticsDto),
    /// The gateway lost packets of one end to buffer overflow.
    Gap {
        /// Which end.
        end: EndId,
        /// First lost sequence number.
        start_seq: u32,
        /// Last lost sequence number.
        end_seq: u32,
    },
    /// The gateway is about to sleep.
    PowerNotice,
    /// The gateway described itself.
    DeviceInfo(DeviceInfoDto),
    /// The stick's configuration changed.
    ConfigReport(ConfigReportDto),
    /// The gateway rebooted: this session ends as interrupted.
    BootChanged,
    /// The magnetic field is disturbed; heading hold is paused (clears itself).
    MagDisturbed {
        /// Seconds since session-zero when the disturbance began.
        since_s: f64,
        /// Disagreement of the two magnetometers, µT.
        d_ut: f64,
    },
    /// The field is trusted again.
    MagRecovered {
        /// Seconds since session-zero.
        at_s: f64,
    },
    /// Without a trusted field the heading may have drifted.
    DriftSuspected {
        /// The uncertainty bound, degrees.
        estimated_deg: f64,
    },
    /// The uncertainty is back under the threshold.
    DriftCleared,
}

/// How the frame itself was received.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameStatus {
    /// Valid and understood.
    Ok,
    /// Failed length, CRC or format checks; dropped and counted.
    Bad,
    /// A valid frame of a message type this version does not know.
    Unknown,
}

/// Everything one frame changed.
#[derive(Debug, Clone, PartialEq)]
pub struct LiveStepResult {
    /// How the frame was received.
    pub frame: FrameStatus,
    /// The newest pose this frame completed, if any.
    pub pose: Option<PoseDto>,
    /// Whether live scoring may use it.
    pub tracking: TrackingState,
    /// Events, in order.
    pub events: Vec<LiveEvent>,
    /// Errors against the drill target, when drilling with fresh data.
    pub plane_errors: Option<PlaneErrorsDto>,
    /// What the beep scheduler should do; `None` when cues are paused.
    pub cue: Option<CueCommand>,
    /// Seconds the stick has been still (|ω| and force near rest).
    pub still_s: f64,
    /// Trust of the combined magnetic field, 0–1, when one exists.
    pub mag_trust: Option<f64>,
    /// Disturbance meter `d`, µT, when a combined field exists.
    pub mag_d_ut: Option<f64>,
}

/// A marker to append to the `.sbo` file, returned by the zero calls.
#[derive(Debug, Clone, PartialEq)]
pub struct ZeroMarker {
    /// Gateway time, microseconds.
    pub t_us: u64,
    /// Heading before zeroing, radians.
    pub yaw_offset_rad: f64,
    /// Local field in the room frame, µT, as `x, y, z`.
    pub field_ut: Option<Vec<f64>>,
}

/// App-side events written between the wire frames (plan.md §7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMarkerKind {
    /// Data is missing from here.
    GapStart,
    /// Data is present again.
    GapEnd,
    /// The heading became unreliable.
    HeadingDegradedStart,
    /// The heading is reliable again.
    HeadingDegradedEnd,
    /// The kata reference clock paused.
    ReferencePauseStart,
    /// The kata reference clock resumed.
    ReferencePauseEnd,
}

/// Verdict of one floor-zero check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    /// Met.
    Pass,
    /// Not met: reposition the stick.
    Fail,
    /// Not met, but only worth a warning.
    Warning,
    /// Could not be evaluated.
    Skipped,
}

/// Which floor-zero check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloorZeroCheckKind {
    /// Gravity on +Z within 2°.
    Level,
    /// No motion for 500 ms.
    Still,
    /// Both IMUs agree.
    Consistent,
    /// The user confirmed red points at shomen.
    Pointing,
    /// The magnetic field is sane and consistent.
    MagneticField,
}

/// One check with its reason.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorZeroOutcome {
    /// Which check.
    pub check: FloorZeroCheckKind,
    /// Verdict.
    pub status: CheckStatus,
    /// Text for the setup view, including the fix.
    pub message: String,
    /// Measured value (degrees, or µT), when numeric.
    pub value: Option<f64>,
}

/// The field seen at floor-zero.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldReferenceDto {
    /// Mean combined field, body frame, µT, as `x, y, z`.
    pub field_body: Vec<f64>,
    /// Its magnitude, µT.
    pub magnitude_ut: f64,
    /// Dip below the horizontal, degrees.
    pub dip_deg: f64,
}

/// Result of the five §2.2 acceptance checks.
#[derive(Debug, Clone, PartialEq)]
pub struct FloorZeroCheckResult {
    /// One outcome per check, in order.
    pub outcomes: Vec<FloorZeroOutcome>,
    /// No check failed.
    pub passed: bool,
    /// Body-to-room rotation `w, x, y, z` to store.
    pub body_to_room: Option<Vec<f64>>,
    /// First gyro offsets, rad/s: red `x, y, z` then blue `x, y, z`.
    pub gyro_offsets: Vec<f64>,
    /// The field to compare the next floor-zero with.
    pub field: Option<FieldReferenceDto>,
}

/// Progress of one end during the magnetic sweep.
#[derive(Debug, Clone, PartialEq)]
pub struct EndSweep {
    /// Which end.
    pub end: EndId,
    /// Raw samples collected.
    pub samples: u32,
    /// Direction bins visited of 26.
    pub coverage_bins: u32,
    /// Unit directions of visited bins as `x, y, z` triples, for the sphere view.
    pub visited_dirs: Vec<f64>,
}

/// Live state of the magnetic calibration sweep.
#[derive(Debug, Clone, PartialEq)]
pub struct MagSweepProgress {
    /// The red end.
    pub red: EndSweep,
    /// The blue end.
    pub blue: EndSweep,
    /// Minimum bins for a pass.
    pub required_bins: u32,
}

/// Quality of a fitted magnetic calibration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagQualityDto {
    /// Direction bins visited of 26.
    pub coverage_bins: u32,
    /// Spread of `|m'|` as a percentage of its mean.
    pub spread_pct: f64,
    /// Soft-iron condition number.
    pub condition_number: f64,
    /// Mean corrected field, µT.
    pub field_ut: f64,
    /// All three thresholds met.
    pub passes: bool,
}

/// One end's fit.
#[derive(Debug, Clone, PartialEq)]
pub struct MagFitDto {
    /// Which end.
    pub end: EndId,
    /// The calibration to store, as JSON.
    pub calibration_json: Option<String>,
    /// Quality of the fit.
    pub quality: Option<MagQualityDto>,
    /// Why the fit failed, if it did.
    pub error: Option<String>,
    /// Axis check: the mounting `R_sm` as nine row-major entries.
    pub axis_mapping: Option<Vec<i8>>,
    /// Axis check: the best mapping is clearly better than the next.
    pub axis_confident: Option<bool>,
}

/// Result of fitting both ends.
#[derive(Debug, Clone, PartialEq)]
pub struct MagCalResult {
    /// The red end.
    pub red: MagFitDto,
    /// The blue end.
    pub blue: MagFitDto,
}

/// Whether a series is shown in the body or the room frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameDto {
    /// Stick axes.
    Body,
    /// Room axes (X forward, Y left, Z up).
    Room,
}

/// One chart series, already downsampled for the viewport.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSeriesData {
    /// The key it answers, e.g. `red.accel_si.x`.
    pub key: String,
    /// `counts`, `m/s2`, `rad/s`, `uT`, `rad/s2`, `m/s`, `deg`, `1` or `%`.
    pub unit: String,
    /// Sample times, seconds since session-zero.
    pub t: Vec<f64>,
    /// Values.
    pub v: Vec<f64>,
    /// Gap intervals in the window as `start, end` pairs, seconds.
    pub gaps: Vec<f64>,
    /// Clipped intervals in the window as `start, end` pairs, seconds.
    pub clipped: Vec<f64>,
}

/// The pose and the numbers that go with it at one time.
#[derive(Debug, Clone, PartialEq)]
pub struct PoseSnapshot {
    /// Time asked for, seconds since session-zero.
    pub t_s: f64,
    /// A pose exists at that time (not in a gap, not outside the data).
    pub available: bool,
    /// The pose, when available.
    pub pose: Option<PoseDto>,
    /// Red tip around the stick centre, metres, room frame, as `x, y, z`.
    pub red_tip: Vec<f64>,
    /// Blue tip around the stick centre, metres, room frame, as `x, y, z`.
    pub blue_tip: Vec<f64>,
    /// Errors against the session's target.
    pub plane_errors: Option<PlaneErrorsDto>,
    /// Trust of the combined field, when present.
    pub mag_trust: Option<f64>,
    /// `t_s` lies in a declared gap.
    pub in_gap: bool,
}

/// The tip trail, decimated.
#[derive(Debug, Clone, PartialEq)]
pub struct TrailData {
    /// Times of the kept points, seconds.
    pub t_s: Vec<f64>,
    /// Red tip positions as `x, y, z` triples, metres.
    pub red: Vec<f64>,
    /// Blue tip positions as `x, y, z` triples, metres.
    pub blue: Vec<f64>,
}

/// A labelled instant.
#[derive(Debug, Clone, PartialEq)]
pub struct EventMark {
    /// `session_zero`, `re_zero`, `press_start`, `press_end`, `gap_start`, `gap_end`.
    pub kind: String,
    /// Seconds since session-zero.
    pub t_s: f64,
}

/// What the overview tab shows.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionSummary {
    /// UUID.
    pub session_id: String,
    /// Start time, ISO 8601, when known.
    pub started_at: String,
    /// First to last sample, seconds.
    pub duration_s: f64,
    /// IMU samples of the red end.
    pub imu_samples_red: u64,
    /// IMU samples of the blue end.
    pub imu_samples_blue: u64,
    /// Magnetometer samples of the red end.
    pub mag_samples_red: u64,
    /// Magnetometer samples of the blue end.
    pub mag_samples_blue: u64,
    /// Magnetometer data exists (false for schema v1).
    pub has_mag: bool,
    /// Imported from a v1 CSV: gyro-only.
    pub schema_v1: bool,
    /// Imported without metadata: replay is approximate.
    pub approximate: bool,
    /// Gap intervals as `start, end` pairs, seconds.
    pub gaps: Vec<f64>,
    /// Intervals of degraded heading as pairs, seconds.
    pub heading_degraded: Vec<f64>,
    /// Kata reference pauses as pairs, seconds.
    pub reference_pauses: Vec<f64>,
    /// Zero markers and button presses.
    pub events: Vec<EventMark>,
    /// Gateway firmware version, when known.
    pub firmware_version: String,
    /// `single` or `paired`, when known.
    pub topology: Option<String>,
    /// The calibration used, as JSON.
    pub calibration_json: String,
    /// The metadata document, when the file carried one.
    pub meta_json: Option<String>,
    /// The recording ended because the gateway rebooted.
    pub interrupted: bool,
    /// Frames that failed their checks while reading.
    pub bad_frames: u32,
    /// Magnetic disturbance episodes.
    pub mag_disturbances: u32,
    /// Fused samples (104 Hz grid).
    pub fused_samples: u64,
}

/// Output format of an export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    /// ZIP with the CSV and its metadata (the default).
    Zip,
    /// Plain CSV; the metadata file is offered alongside.
    Csv,
}

/// What the app knows about the session and the exporter does not.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportMeta {
    /// Session UUID.
    pub session_id: String,
    /// Name.
    pub name: String,
    /// Notes.
    pub notes: String,
    /// Start time, ISO 8601 with offset.
    pub started_at: String,
    /// UUID of the reference followed, even if unresolved here.
    pub reference_uuid: Option<String>,
    /// Frozen timing, as JSON.
    pub timing_snapshot_json: Option<String>,
    /// Frozen scoring options, as JSON.
    pub scoring_snapshot_json: Option<String>,
    /// Saved scores and coverage, as JSON.
    pub saved_scores_json: Option<String>,
    /// App version.
    pub app_version: String,
    /// Kata reference pauses, microseconds, as `start, end` pairs.
    pub reference_pauses_us: Vec<i64>,
}

/// A file ready to be shared.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportedFile {
    /// `shirotaru_<ISO basic>.zip` or `.csv`.
    pub file_name: String,
    /// Content.
    pub bytes: Vec<u8>,
    /// Plain CSV only: the metadata file name.
    pub meta_file_name: Option<String>,
    /// Plain CSV only: the metadata content.
    pub meta_bytes: Option<Vec<u8>>,
}

/// What an import found.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedSession {
    /// The session's UUID: the metadata's, or the new one.
    pub session_id: String,
    /// No metadata: the replay is approximate.
    pub approximate: bool,
    /// A v1 file: gyro-only.
    pub schema_v1: bool,
    /// Name from the metadata.
    pub name: String,
    /// Notes from the metadata.
    pub notes: String,
    /// Start time, ISO 8601, from the metadata.
    pub started_at: Option<String>,
    /// UUID of the reference the session followed.
    pub reference_uuid: Option<String>,
    /// Timing snapshot as JSON.
    pub timing_snapshot_json: Option<String>,
    /// Scoring snapshot as JSON.
    pub scoring_snapshot_json: Option<String>,
    /// Saved scores and coverage as JSON.
    pub saved_scores_json: Option<String>,
    /// Calibration as JSON.
    pub calibration_json: String,
    /// Firmware version from the metadata.
    pub firmware_version: String,
    /// The first to last sample, seconds.
    pub duration_s: f64,
    /// Gap count.
    pub gap_count: u32,
    /// The bytes to store and later hand to `open_session`: a CSV with its
    /// metadata is repackaged as one ZIP.
    pub canonical_bytes: Vec<u8>,
    /// Extension of those bytes: `zip` or `csv`.
    pub canonical_extension: String,
}

/// What a scan of an `.sbo` file found (crash recovery, plan.md §7.1).
#[derive(Debug, Clone, PartialEq)]
pub struct SboScanInfo {
    /// Session UUID from the header.
    pub session_id: String,
    /// Start time from the header.
    pub started_at: String,
    /// Length of the valid prefix: truncate the file to this.
    pub valid_len: u64,
    /// Bytes after the valid prefix were damaged or partial.
    pub truncated: bool,
    /// Valid records.
    pub records: u64,
    /// `boot_id` of the gateway, when a `DeviceInfo` was recorded.
    pub boot_id: Option<u32>,
    /// Gateway time of the newest sample, microseconds.
    pub last_t_us: Option<u64>,
    /// A second `boot_id` appeared; the rest was left out.
    pub interrupted: bool,
}

/// Versions of what the core was built from, for the About page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreVersions {
    /// Version of the bridge crate.
    pub core: String,
    /// Wire protocol major.
    pub proto_major: u8,
    /// Wire protocol minor.
    pub proto_minor: u8,
}
