//! Batch fusion of a whole session: align the two ends, combine them, run the
//! attitude filter with its gates, learn the gyro biases, track the heading
//! uncertainty and derive the stick-level chart series (plan.md Phase 2,
//! decisions D24, D32, D33, D39).

use shirotaru_proto::{End, LEVER_ARM_MM, STICK_LENGTH_MM};

use crate::bias::{GyroBias, StillConfig, StillDetector};
use crate::calib::Calibration;
use crate::combine::{
    EndsUsed, MagCombined, MagReference, TrustConfig, combine_imu, combine_mag, trust,
};
use crate::drift::{DriftConfig, DriftDetector, DriftEvent, HeadingSource};
use crate::filter::{FilterConfig, HeadingZero, MagInput, Mahony};
use crate::resample::{Aligner2, ImuReading, MagReading};
use crate::session::{EventKind, SessionData};
use crate::units::{GRAVITY, GRID_HZ, Quat, Vec3, angle_between};

/// Everything tunable in the fusion pipeline.
#[derive(Debug, Clone, Copy)]
pub struct FuseConfig {
    /// Attitude filter gains and gates.
    pub filter: FilterConfig,
    /// Magnetic trust thresholds.
    pub trust: TrustConfig,
    /// Drift detector values.
    pub drift: DriftConfig,
    /// Stillness thresholds.
    pub still: StillConfig,
    /// Fusion grid rate, Hz.
    pub grid_hz: f64,
    /// Magnetometer grid rate, Hz.
    pub mag_hz: f64,
    /// IMU samples further apart than this are not bridged, seconds.
    pub imu_max_gap_s: f64,
    /// Magnetometer samples further apart than this are not bridged, seconds.
    pub mag_max_gap_s: f64,
    /// An end silent for this long is treated as missing, seconds.
    pub stall_s: f64,
    /// A combined field older than this is not used by the drift detector.
    pub mag_stale_s: f64,
    /// Cut-off of the zero-phase low-pass before differentiating, Hz.
    pub ang_accel_cutoff_hz: f64,
}

impl Default for FuseConfig {
    fn default() -> Self {
        FuseConfig {
            filter: FilterConfig::default(),
            trust: TrustConfig::default(),
            drift: DriftConfig::default(),
            still: StillConfig::default(),
            grid_hz: GRID_HZ,
            mag_hz: 50.0,
            imu_max_gap_s: 0.05,
            mag_max_gap_s: 0.1,
            stall_s: 0.25,
            mag_stale_s: 0.1,
            ang_accel_cutoff_hz: 15.0,
        }
    }
}

/// The combined magnetic reading as the filter saw it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagSummary {
    /// Combined field, body frame, µT.
    pub m_c: Vec3,
    /// Disturbance meter, µT.
    pub d: f64,
    /// Trust score in `[0, 1]`.
    pub trust: f64,
    /// Which ends contributed.
    pub mode: EndsUsed,
}

/// One fused grid sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FusedSample {
    /// Time in seconds.
    pub t_s: f64,
    /// Orientation, body to room.
    pub q: Quat,
    /// Centre angular rate, bias-corrected, body frame, rad/s.
    pub omega: Vec3,
    /// `|ω_red − ω_blue|`, rad/s.
    pub disagreement: f64,
    /// Centre specific force, body frame, m/s²; both ends only.
    pub f_centre: Option<Vec3>,
    /// Linear acceleration without gravity, room frame, m/s².
    pub movement: Option<Vec3>,
    /// Angular acceleration of the zero-phase low-passed rate, body, rad/s².
    pub ang_accel: Vec3,
    /// The combined field in use, if any.
    pub mag: Option<MagSummary>,
    /// Heading uncertainty, radians.
    pub sigma_yaw: f64,
    /// Where the heading comes from.
    pub heading: HeadingSource,
    /// A contributing channel was at full scale.
    pub clipped: bool,
    /// Which ends contributed.
    pub ends: EndsUsed,
}

/// The result of fusing a session.
#[derive(Debug, Clone)]
pub struct FusedSession {
    /// Samples on the grid, in time order. Gaps in the data leave gaps here.
    pub samples: Vec<FusedSample>,
    /// Drift and disturbance events with their times.
    pub events: Vec<(f64, DriftEvent)>,
    /// Heading zero records written at `session_zero` and `re_zero`.
    pub zeros: Vec<(f64, HeadingZero)>,
    /// Intervals in which the heading was suspected to have drifted.
    pub heading_degraded: Vec<(f64, f64)>,
    /// Final gyro bias per end, rad/s.
    pub bias: [Vec3; 2],
    /// Declared gaps, seconds.
    pub gaps: Vec<(f64, f64)>,
}

impl FusedSession {
    /// Orientation at time `t` by spherical interpolation, `None` outside the
    /// data or inside a gap longer than two grid periods.
    pub fn pose_at(&self, t: f64) -> Option<Quat> {
        let i = self.samples.partition_point(|s| s.t_s <= t);
        let a = self.samples.get(i.checked_sub(1)?)?;
        if (a.t_s - t).abs() < 1e-12 {
            return Some(a.q);
        }
        let b = self.samples.get(i)?;
        let span = b.t_s - a.t_s;
        if span > 2.5 / GRID_HZ {
            return None;
        }
        Some(a.q.slerp(&b.q, (t - a.t_s) / span))
    }

    /// Tip positions around the stick centre, metres, room frame. The trail
    /// is a visual approximation from orientation alone (plan.md §2.3).
    pub fn tip_trail(&self, end: End) -> Vec<Vec3> {
        let radius = f64::from(STICK_LENGTH_MM) / 2000.0;
        let dir = if end == End::Red {
            Vec3::x()
        } else {
            -Vec3::x()
        };
        self.samples.iter().map(|s| s.q * (dir * radius)).collect()
    }

    /// Whether `t` lies in a declared gap.
    pub fn in_gap(&self, t: f64) -> bool {
        self.gaps.iter().any(|(a, b)| t >= *a && t <= *b)
    }
}

fn zero_phase_lowpass(values: &mut [Vec3], hz: f64, cutoff: f64) {
    if values.len() < 2 {
        return;
    }
    let dt = 1.0 / hz;
    let rc = 1.0 / (std::f64::consts::TAU * cutoff);
    let a = dt / (rc + dt);
    for i in 1..values.len() {
        values[i] = values[i - 1] + (values[i] - values[i - 1]) * a;
    }
    for i in (0..values.len() - 1).rev() {
        values[i] = values[i + 1] + (values[i] - values[i + 1]) * a;
    }
}

/// Zero-phase one-pole low-pass of a uniformly sampled scalar series: the
/// filter runs forward and backward, so features do not shift in time.
pub fn lowpass_zero_phase(values: &mut [f64], hz: f64, cutoff_hz: f64) {
    if values.len() < 2 {
        return;
    }
    let dt = 1.0 / hz;
    let rc = 1.0 / (std::f64::consts::TAU * cutoff_hz);
    let a = dt / (rc + dt);
    for i in 1..values.len() {
        values[i] = values[i - 1] + (values[i] - values[i - 1]) * a;
    }
    for i in (0..values.len() - 1).rev() {
        values[i] = values[i + 1] + (values[i] - values[i + 1]) * a;
    }
}

/// Angular acceleration of each sample: the central difference of the
/// zero-phase low-passed rate, computed per contiguous run.
fn angular_acceleration(samples: &[FusedSample], cfg: &FuseConfig) -> Vec<Vec3> {
    let mut out = vec![Vec3::zeros(); samples.len()];
    let mut start = 0;
    while start < samples.len() {
        let mut end = start + 1;
        while end < samples.len() && samples[end].t_s - samples[end - 1].t_s < 2.5 / cfg.grid_hz {
            end += 1;
        }
        let mut w: Vec<Vec3> = samples[start..end].iter().map(|s| s.omega).collect();
        zero_phase_lowpass(&mut w, cfg.grid_hz, cfg.ang_accel_cutoff_hz);
        let n = w.len();
        for i in 0..n {
            let (lo, hi) = (i.saturating_sub(1), (i + 1).min(n - 1));
            if hi > lo {
                let dt = samples[start + hi].t_s - samples[start + lo].t_s;
                out[start + i] = (w[hi] - w[lo]) / dt;
            }
        }
        start = end;
    }
    out
}

struct Run {
    cfg: FuseConfig,
    filter: Mahony,
    drift: DriftDetector,
    still: StillDetector,
    bias: [GyroBias; 2],
    reference: Option<MagReference>,
    initialised: bool,
    last_t: Option<f64>,
    mags: Vec<MagCombined>,
    mag_next: usize,
    last_mag: Option<(MagCombined, f64)>,
    zero_times: Vec<(f64, EventKind)>,
    zero_next: usize,
    auto_zero_done: bool,
    events: Vec<(f64, DriftEvent)>,
    zeros: Vec<(f64, HeadingZero)>,
    degraded: Vec<(f64, f64)>,
    degraded_since: Option<f64>,
    samples: Vec<FusedSample>,
}

impl Run {
    /// A run with the filter seeded from the stored field reference, if any.
    fn new(cfg: &FuseConfig, cal: &Calibration) -> Run {
        let mut filter = Mahony::new(cfg.filter);
        let mut reference = None;
        let mut auto_zero_done = false;
        if let Some(field) = cal.field_ref_ut {
            let field = Vec3::from(field);
            filter.set_field_ref(Some(field));
            reference = Some(MagReference {
                magnitude_ut: field.norm(),
                inclination_rad: angle_between(&field, &Vec3::z()),
                field_room: field,
            });
            auto_zero_done = true;
        }
        let mut bias = [GyroBias::default(), GyroBias::default()];
        for b in &mut bias {
            b.seed(Vec3::zeros());
        }
        Run {
            cfg: *cfg,
            filter,
            drift: DriftDetector::new(cfg.drift),
            still: StillDetector::new(cfg.still),
            bias,
            reference,
            initialised: false,
            last_t: None,
            mags: Vec::new(),
            mag_next: 0,
            last_mag: None,
            zero_times: Vec::new(),
            zero_next: 0,
            auto_zero_done,
            events: Vec::new(),
            zeros: Vec::new(),
            degraded: Vec::new(),
            degraded_since: None,
            samples: Vec::new(),
        }
    }

    fn latest_mag_before(&self, t: f64) -> Option<&MagCombined> {
        let upto = self.mags.partition_point(|m| m.t <= t);
        upto.checked_sub(1)
            .map(|i| &self.mags[i])
            .filter(|m| t - m.t <= 0.2)
    }

    fn zero(&mut self, t: f64) {
        let m = self.latest_mag_before(t).map(|m| m.m_c);
        let record = self.filter.zero_heading(m.as_ref());
        self.reference = m.map(|m| MagReference::capture(&m, &self.filter.quaternion()));
        self.drift.re_zero();
        self.zeros.push((t, record));
        self.auto_zero_done = true;
        self.close_degraded(t);
    }

    fn close_degraded(&mut self, t: f64) {
        if let Some(since) = self.degraded_since.take() {
            self.degraded.push((since, t));
        }
    }

    fn step(&mut self, t: f64, red: Option<&ImuReading>, blue: Option<&ImuReading>) {
        let bias = [self.bias[0].estimate(), self.bias[1].estimate()];
        let Some(centre) = combine_imu(red, blue, &bias) else {
            self.last_t = None;
            return;
        };
        if !self.initialised {
            let Some(f) = centre.f_centre else {
                return;
            };
            self.filter.init_from_gravity(&f, 0.0);
            self.initialised = true;
        }
        let dt = self
            .last_t
            .map_or(0.0, |l| (t - l).min(self.cfg.imu_max_gap_s));
        self.last_t = Some(t);

        while self.zero_next < self.zero_times.len() && self.zero_times[self.zero_next].0 <= t {
            let at = self.zero_times[self.zero_next].0;
            self.zero_next += 1;
            self.zero(at.max(0.0).min(t));
        }

        // Magnetometer: the newest combined reading not yet used.
        let mut mag_input = None;
        let mut summary = None;
        while self.mag_next < self.mags.len() && self.mags[self.mag_next].t <= t {
            let m = self.mags[self.mag_next];
            self.mag_next += 1;
            let up_body = self.filter.quaternion().inverse() * Vec3::z();
            let score = trust(
                &self.cfg.trust,
                &m,
                self.reference.as_ref(),
                &up_body,
                centre.omega.norm(),
            );
            self.last_mag = Some((m, score));
            mag_input = Some(MagInput {
                field_body: m.m_c,
                trust: score,
            });
            summary = Some(MagSummary {
                m_c: m.m_c,
                d: m.d,
                trust: score,
                mode: m.mode,
            });
            if !self.auto_zero_done && self.filter.field_ref().is_none() {
                self.zero(t);
                mag_input = None;
            }
        }
        if summary.is_none()
            && let Some((m, score)) = self.last_mag
            && t - m.t <= self.cfg.mag_stale_s
        {
            summary = Some(MagSummary {
                m_c: m.m_c,
                d: m.d,
                trust: score,
                mode: m.mode,
            });
        }

        let accel = centre.f_centre.filter(|_| !centre.clipped);
        if dt > 0.0 {
            self.filter
                .update(dt, &centre.omega, accel.as_ref(), mag_input.as_ref());
        }

        let f_norm = centre.f_centre.map(|f| f.norm());
        let still = self.still.update(dt, centre.omega.norm(), f_norm);
        for (i, r) in [red, blue].into_iter().enumerate() {
            if let Some(r) = r {
                self.bias[i].update(&r.gyro, still, dt);
            }
        }

        let drift_mag = summary.map(|s| (s.trust, s.d));
        let events = self.drift.update(t, dt, drift_mag, centre.disagreement);
        for e in events {
            match e {
                DriftEvent::DriftSuspected { .. } => {
                    self.degraded_since.get_or_insert(t);
                }
                DriftEvent::DriftCleared => self.close_degraded(t),
                _ => {}
            }
            self.events.push((t, e));
        }

        let q = self.filter.quaternion();
        let movement = centre
            .f_centre
            .map(|f| q * f - Vec3::new(0.0, 0.0, GRAVITY));
        self.samples.push(FusedSample {
            t_s: t,
            q,
            omega: centre.omega,
            disagreement: centre.disagreement,
            f_centre: centre.f_centre,
            movement,
            ang_accel: Vec3::zeros(),
            mag: summary,
            sigma_yaw: self.drift.sigma_yaw(),
            heading: self.drift.heading_source(),
            clipped: centre.clipped,
            ends: centre.ends,
        });
    }
}

/// Fuses `data` using the calibration `cal`.
///
/// Ends without a magnetic calibration do not take part in heading hold
/// (decision D41); with neither calibrated the heading is gyro-only.
pub fn fuse_session(data: &SessionData, cal: &Calibration, cfg: &FuseConfig) -> FusedSession {
    let t_of = |us: i64| us as f64 * 1e-6;

    let mut imu = Aligner2::<ImuReading>::new(cfg.grid_hz, cfg.imu_max_gap_s, cfg.stall_s);
    for r in &data.imu {
        imu.push(
            r.end.index(),
            t_of(r.t_us),
            ImuReading {
                accel: r.accel.into(),
                gyro: r.gyro.into(),
                clipped: r.clipped,
            },
        );
    }
    let aligned = imu.drain(true);

    let mut mag = Aligner2::<MagReading>::new(cfg.mag_hz, cfg.mag_max_gap_s, cfg.stall_s);
    for r in &data.mag {
        if cal.mag_calibrated(r.end) {
            mag.push(
                r.end.index(),
                t_of(r.t_us),
                MagReading {
                    field: r.field_ut.into(),
                    overflow: r.overflow,
                },
            );
        }
    }
    let mags: Vec<MagCombined> = mag
        .drain(true)
        .iter()
        .filter_map(|a| combine_mag(a.t, a.values[0].as_ref(), a.values[1].as_ref()))
        .collect();

    let mut zero_times: Vec<(f64, EventKind)> = data
        .events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::SessionZero | EventKind::ReZero))
        .map(|e| (t_of(e.t_us), e.kind))
        .collect();
    zero_times.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut run = Run::new(cfg, cal);
    run.mags = mags;
    run.zero_times = zero_times;
    run.samples.reserve(aligned.len());
    for a in &aligned {
        run.step(a.t, a.values[0].as_ref(), a.values[1].as_ref());
    }
    if let Some(last) = run.samples.last().map(|s| s.t_s) {
        run.close_degraded(last);
    }

    let accel = angular_acceleration(&run.samples, cfg);
    for (s, a) in run.samples.iter_mut().zip(accel) {
        s.ang_accel = a;
    }
    let gaps = data
        .gap_intervals()
        .into_iter()
        .map(|(a, b)| (t_of(a), t_of(b)))
        .collect();
    FusedSession {
        samples: run.samples,
        events: run.events,
        zeros: run.zeros,
        heading_degraded: run.degraded,
        bias: [run.bias[0].estimate(), run.bias[1].estimate()],
        gaps,
    }
}

/// What one [`LiveFuser::push`] produced.
#[derive(Debug, Clone, Default)]
pub struct LiveOutput {
    /// New grid samples, in time order.
    pub samples: Vec<FusedSample>,
    /// Drift and disturbance events raised by them, with their times.
    pub events: Vec<(f64, DriftEvent)>,
}

/// Incremental fusion for the live view: the same pipeline as
/// [`fuse_session`], fed row by row as packets arrive.
///
/// Times are seconds in whatever timebase the rows use. Nothing is kept
/// beyond what the next step needs, so a long session uses constant memory.
pub struct LiveFuser {
    cal: Calibration,
    imu: Aligner2<ImuReading>,
    mag: Aligner2<MagReading>,
    run: Run,
}

impl LiveFuser {
    /// A fuser for `cal`. Ends without a magnetic calibration do not take
    /// part in heading hold (D41).
    pub fn new(cal: &Calibration, cfg: &FuseConfig) -> Self {
        LiveFuser {
            cal: cal.clone(),
            imu: Aligner2::new(cfg.grid_hz, cfg.imu_max_gap_s, cfg.stall_s),
            mag: Aligner2::new(cfg.mag_hz, cfg.mag_max_gap_s, cfg.stall_s),
            run: Run::new(cfg, cal),
        }
    }

    /// Feeds calibrated rows and returns the samples they completed.
    pub fn push(&mut self, rows: &SessionData) -> LiveOutput {
        let t_of = |us: i64| us as f64 * 1e-6;
        for r in &rows.imu {
            self.imu.push(
                r.end.index(),
                t_of(r.t_us),
                ImuReading {
                    accel: r.accel.into(),
                    gyro: r.gyro.into(),
                    clipped: r.clipped,
                },
            );
        }
        for r in &rows.mag {
            if self.cal.mag_calibrated(r.end) {
                self.mag.push(
                    r.end.index(),
                    t_of(r.t_us),
                    MagReading {
                        field: r.field_ut.into(),
                        overflow: r.overflow,
                    },
                );
            }
        }
        let run = &mut self.run;
        run.mags.extend(
            self.mag
                .drain(false)
                .iter()
                .filter_map(|a| combine_mag(a.t, a.values[0].as_ref(), a.values[1].as_ref())),
        );
        for a in self.imu.drain(false) {
            run.step(a.t, a.values[0].as_ref(), a.values[1].as_ref());
        }
        // Forget magnetometer readings that were used, keeping a short tail for
        // the field capture of a later zero.
        let keep_from = run.mag_next.saturating_sub(16);
        run.mags.drain(..keep_from);
        run.mag_next -= keep_from;
        LiveOutput {
            samples: std::mem::take(&mut run.samples),
            events: std::mem::take(&mut run.events),
        }
    }

    /// Sets the heading to zero at the newest sample (session-zero or
    /// re-zero) and returns what to store; `None` before the first pose.
    pub fn zero_now(&mut self) -> Option<HeadingZero> {
        let t = self.run.last_t?;
        self.run.zero(t);
        self.run.zeros.pop().map(|(_, z)| z)
    }

    /// Time of the newest fused sample, seconds.
    pub fn last_time(&self) -> Option<f64> {
        self.run.last_t
    }

    /// Current gyro bias estimate per end, rad/s.
    pub fn bias(&self) -> [Vec3; 2] {
        [self.run.bias[0].estimate(), self.run.bias[1].estimate()]
    }

    /// Current heading uncertainty bound, radians.
    pub fn sigma_yaw(&self) -> f64 {
        self.run.drift.sigma_yaw()
    }

    /// The field reference stored at the last zero, room frame, µT.
    pub fn field_reference(&self) -> Option<Vec3> {
        self.run.filter.field_ref()
    }
}

/// Lever arm of the IMUs in metres.
pub fn lever_arm_m() -> f64 {
    f64::from(LEVER_ARM_MM) / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calib::MagCalibration;
    use crate::filter::{tilt_error, yaw_error};
    use crate::magnetics::fit_mag_calibration;
    use crate::session::EventRow;
    use crate::synth::{SimConfig, Trajectory, simulate, with_session_zero};
    use crate::units::STANDARD_MAG_UT_PER_LSB;

    fn identity_cal() -> Calibration {
        let mut cal = Calibration::standard();
        for end in End::ALL {
            cal.mag[end.index()] = Some(MagCalibration::uncalibrated(end, STANDARD_MAG_UT_PER_LSB));
        }
        cal
    }

    fn fitted_cal(cfg: &SimConfig) -> Calibration {
        let sweep = simulate(
            &Trajectory::tumble(),
            &SimConfig {
                duration_s: 60.0,
                disturbance: None,
                ..cfg.clone()
            },
        );
        let mut cal = Calibration::standard();
        for end in End::ALL {
            let raw: Vec<[i16; 3]> = sweep
                .mag
                .iter()
                .filter(|r| r.end == end)
                .map(|r| r.raw)
                .collect();
            let fit = fit_mag_calibration(end, &raw, STANDARD_MAG_UT_PER_LSB).unwrap();
            cal.mag[end.index()] = Some(fit.calibration);
        }
        cal
    }

    /// Worst errors against the truth after `skip_s`, with the filter's
    /// heading offset removed.
    fn errors(f: &FusedSession, traj: &Trajectory, skip_s: f64, yaw0: f64) -> (f64, f64) {
        let offset = Quat::from_axis_angle(&Vec3::z_axis(), -yaw0);
        let (mut tilt, mut yaw) = (0.0f64, 0.0f64);
        for s in f.samples.iter().filter(|s| s.t_s > skip_s) {
            let truth = offset * traj.orientation(s.t_s);
            tilt = tilt.max(tilt_error(&s.q, &truth).to_degrees());
            yaw = yaw.max(yaw_error(&s.q, &truth).to_degrees().abs());
        }
        (tilt, yaw)
    }

    #[test]
    fn tracks_a_known_rotation_within_one_and_two_degrees() {
        let traj = Trajectory::tumble();
        let cfg = SimConfig::ideal(75.0);
        let data = simulate(&traj, &cfg).to_session(&identity_cal());
        let fused = fuse_session(&data, &identity_cal(), &FuseConfig::default());
        let yaw0 = crate::filter::yaw_of(&traj.orientation(fused.samples[0].t_s));
        let (tilt, yaw) = errors(&fused, &traj, 60.0, yaw0);
        assert!(tilt <= 1.0, "pitch/roll error {tilt}°");
        assert!(yaw <= 2.0, "yaw error {yaw}°");
        assert_eq!(
            fused.zeros.len(),
            1,
            "the first field reading zeroes the heading"
        );
        assert!(fused.samples.iter().all(|s| s.ends == EndsUsed::Both));
        assert!(fused.heading_degraded.is_empty());
    }

    #[test]
    fn realistic_sensors_hold_yaw_for_ten_minutes_through_a_disturbance() {
        let traj = Trajectory::tumble();
        let mut cfg = SimConfig::realistic(600.0, 17);
        cfg.disturbance = Some((
            (300.0, 320.0),
            [Vec3::new(0.0, 25.0, 0.0), Vec3::new(-15.0, 0.0, 6.0)],
        ));
        let cal = fitted_cal(&cfg);
        let data = simulate(&traj, &cfg).to_session(&cal);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        let yaw0 = crate::filter::yaw_of(&traj.orientation(fused.samples[0].t_s));
        let offset = Quat::from_axis_angle(&Vec3::z_axis(), -yaw0);
        let yaw_err = |s: &FusedSample| {
            yaw_error(&s.q, &(offset * traj.orientation(s.t_s)))
                .to_degrees()
                .abs()
        };

        let clean_before = fused
            .samples
            .iter()
            .filter(|s| s.t_s > 30.0 && s.t_s < 300.0)
            .map(yaw_err)
            .fold(0.0, f64::max);
        let during = fused
            .samples
            .iter()
            .filter(|s| s.t_s >= 300.0 && s.t_s < 320.0)
            .map(yaw_err)
            .fold(0.0, f64::max);
        let recovered = fused
            .samples
            .iter()
            .filter(|s| s.t_s >= 330.0)
            .map(yaw_err)
            .fold(0.0, f64::max);
        let end = fused
            .samples
            .iter()
            .filter(|s| s.t_s > 570.0)
            .map(yaw_err)
            .fold(0.0, f64::max);
        let tilt = fused
            .samples
            .iter()
            .filter(|s| s.t_s > 30.0)
            .map(|s| tilt_error(&s.q, &traj.orientation(s.t_s)).to_degrees())
            .fold(0.0, f64::max);
        assert!(clean_before <= 2.5, "before: {clean_before}°");
        assert!(during <= 5.0, "disturbance excursion {during}°");
        assert!(recovered <= 2.5, "recovery within 10 s: {recovered}°");
        assert!(end <= 2.0, "yaw error after 10 min: {end}°");
        assert!(tilt <= 1.5, "tilt {tilt}°");

        // The disturbance is reported, once, and clears itself.
        let disturbed: Vec<_> = fused
            .events
            .iter()
            .filter(|(_, e)| matches!(e, DriftEvent::MagDisturbed { .. }))
            .collect();
        let recovered_events: Vec<_> = fused
            .events
            .iter()
            .filter(|(_, e)| matches!(e, DriftEvent::MagRecovered { .. }))
            .collect();
        assert!(
            !disturbed.is_empty() && disturbed[0].0 >= 299.0 && disturbed[0].0 < 305.0,
            "{disturbed:?}"
        );
        assert!(!recovered_events.is_empty());
        assert!(
            fused
                .events
                .iter()
                .all(|(_, e)| !matches!(e, DriftEvent::DriftSuspected { .. })),
            "20 s is too short to suspect drift"
        );
        // The learned gyro bias stays small: the motion never lets the stick rest.
        assert!(fused.bias[0].norm() < 1e-9);
    }

    #[test]
    fn without_a_magnetometer_the_heading_is_gyro_only_and_drift_is_flagged() {
        let traj = Trajectory::tumble();
        let cfg = SimConfig::ideal(90.0);
        let cal = Calibration::standard();
        let data = simulate(&traj, &cfg).to_session(&cal);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        assert!(
            fused
                .samples
                .iter()
                .all(|s| s.heading == HeadingSource::GyroOnly && s.mag.is_none())
        );
        assert!(fused.zeros.is_empty());
        assert!(
            fused
                .events
                .iter()
                .any(|(_, e)| matches!(e, DriftEvent::DriftSuspected { .. }))
        );
        assert_eq!(fused.heading_degraded.len(), 1);
        let (from, to) = fused.heading_degraded[0];
        assert!(from > 40.0 && from < 50.0 && to > 85.0, "{from} {to}");
        // Tilt does not depend on the heading source.
        let (tilt, _) = errors(&fused, &traj, 5.0, 0.0);
        assert!(tilt <= 1.0, "{tilt}");
        let last = fused.samples.last().unwrap();
        assert!(last.sigma_yaw.to_degrees() > 5.0);
    }

    #[test]
    fn session_zero_and_re_zero_events_write_heading_records() {
        let traj = Trajectory::euler(|t| (0.0, 0.0, 0.3 * t));
        let cfg = SimConfig::ideal(20.0);
        let cal = identity_cal();
        let mut data = with_session_zero(simulate(&traj, &cfg).to_session(&cal));
        data.events.push(EventRow {
            t_us: 10_000_000,
            kind: EventKind::ReZero,
        });
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        assert_eq!(fused.zeros.len(), 2);
        assert!(fused.zeros[0].0.abs() < 0.02);
        assert!((fused.zeros[1].0 - 10.0).abs() < 0.02);
        assert!(fused.zeros[0].1.field_room.is_some());
        // After the re-zero the heading restarts from 0.
        let at = fused.samples.iter().find(|s| s.t_s >= 10.0).unwrap();
        assert!(
            crate::filter::yaw_of(&at.q).abs() < 0.02,
            "{}",
            crate::filter::yaw_of(&at.q)
        );
        let spin = fused.samples.last().unwrap();
        assert!((crate::filter::yaw_of(&spin.q) - 0.3 * 10.0).abs() < 0.02);
    }

    #[test]
    fn a_stored_field_reference_is_used_without_zero_events() {
        let traj = Trajectory::still(Quat::identity());
        let cfg = SimConfig::ideal(5.0);
        let mut cal = identity_cal();
        cal.field_ref_ut = Some(crate::synth::earth_field(50.0, 73.0).into());
        let data = simulate(&traj, &cfg).to_session(&cal);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        assert!(fused.zeros.is_empty());
        let last = fused.samples.last().unwrap();
        assert!(last.mag.unwrap().trust > 0.99);
        assert_eq!(last.heading, HeadingSource::Magnetic);
    }

    #[test]
    fn still_periods_teach_the_gyro_bias() {
        let traj = Trajectory::still(Quat::identity());
        let mut cfg = SimConfig::ideal(10.0);
        cfg.gyro_bias_dps = [Vec3::new(0.5, -0.4, 0.3), Vec3::new(-0.2, 0.6, 0.1)];
        let cal = identity_cal();
        let data = simulate(&traj, &cfg).to_session(&cal);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        for i in 0..2 {
            let truth = cfg.gyro_bias_dps[i] * std::f64::consts::PI / 180.0;
            // One gyro count is 0.07 °/s ≈ 1.2e-3 rad/s.
            assert!(
                (fused.bias[i] - truth).norm() < 1.5e-3,
                "end {i}: {:?}",
                fused.bias[i]
            );
        }
        let last = fused.samples.last().unwrap();
        assert!(
            last.omega.norm().to_degrees() < 0.1,
            "the bias is removed from the rate"
        );
    }

    #[test]
    fn missing_ends_are_flagged_and_do_not_use_force() {
        let traj = Trajectory::euler(|t| (0.0, 0.2 * (t).sin(), 0.0));
        let cfg = SimConfig::ideal(10.0);
        let cal = identity_cal();
        let mut data = simulate(&traj, &cfg).to_session(&cal);
        // The blue end disappears after 5 s.
        data.imu.retain(|r| r.end == End::Red || r.t_us < 5_000_000);
        data.mag.retain(|r| r.end == End::Red || r.t_us < 5_000_000);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        let late: Vec<_> = fused.samples.iter().filter(|s| s.t_s > 6.0).collect();
        assert!(!late.is_empty());
        assert!(
            late.iter()
                .all(|s| s.ends == EndsUsed::Red && s.f_centre.is_none() && s.movement.is_none())
        );
        let early = fused.samples.iter().find(|s| s.t_s > 1.0).unwrap();
        assert_eq!(early.ends, EndsUsed::Both);
        assert!(early.movement.is_some());
        // The gyros keep the heading going: tilt drifts only slowly.
        let (tilt, _) = errors(&fused, &traj, 2.0, 0.0);
        assert!(tilt < 3.0, "{tilt}");
    }

    #[test]
    fn gaps_leave_holes_and_are_reported() {
        let traj = Trajectory::tumble();
        let cfg = SimConfig::ideal(10.0);
        let cal = identity_cal();
        let mut data = simulate(&traj, &cfg).to_session(&cal);
        data.imu
            .retain(|r| !(4_000_000..5_000_000).contains(&r.t_us));
        data.events.push(EventRow {
            t_us: 4_000_000,
            kind: EventKind::GapStart,
        });
        data.events.push(EventRow {
            t_us: 5_000_000,
            kind: EventKind::GapEnd,
        });
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        assert!(fused.samples.iter().all(|s| !(4.05..4.95).contains(&s.t_s)));
        assert_eq!(fused.gaps, vec![(4.0, 5.0)]);
        assert!(fused.in_gap(4.5) && !fused.in_gap(6.0));
        assert!(fused.pose_at(4.5).is_none());
        assert!(fused.pose_at(2.0).is_some());
        assert!(fused.pose_at(-1.0).is_none());
        assert!(fused.pose_at(100.0).is_none());
        let t0 = fused.samples[10].t_s;
        let mid = fused.pose_at(t0 + 0.004).unwrap();
        assert!(mid.angle_to(&fused.samples[10].q) < 0.05);
        assert_eq!(fused.pose_at(t0).unwrap(), fused.samples[10].q);
    }

    #[test]
    fn clipped_samples_do_not_correct_tilt() {
        let traj = Trajectory::still(Quat::identity());
        let cfg = SimConfig::ideal(3.0);
        let cal = identity_cal();
        let mut data = simulate(&traj, &cfg).to_session(&cal);
        for r in data.imu.iter_mut().filter(|r| r.t_us > 1_000_000) {
            r.clipped = true;
            r.accel = [30.0, 0.0, 0.0];
        }
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        let last = fused.samples.last().unwrap();
        assert!(last.clipped);
        assert!(
            tilt_error(&last.q, &Quat::identity()).to_degrees() < 0.5,
            "the bad force was ignored"
        );
    }

    #[test]
    fn pure_translation_gives_the_linear_acceleration_in_movement() {
        // A gentle shove: a complementary filter cannot tell a sustained
        // sideways force from tilt, so the amplitude stays small.
        let traj = Trajectory::still(Quat::identity())
            .with_linear_accel(|t| Vec3::new(0.3 * (t * 3.0).sin(), 0.0, 0.0));
        let cfg = SimConfig::ideal(10.0);
        let cal = identity_cal();
        let data = simulate(&traj, &cfg).to_session(&cal);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        for s in fused.samples.iter().filter(|s| s.t_s > 3.0).step_by(17) {
            let truth = Vec3::new(0.3 * (s.t_s * 3.0).sin(), 0.0, 0.0);
            let m = s.movement.unwrap();
            assert!(
                (m - truth).norm() < 0.35,
                "t={} movement={m:?} truth={truth:?}",
                s.t_s
            );
        }
    }

    #[test]
    fn angular_acceleration_matches_the_derivative_of_a_smooth_rate() {
        let traj = Trajectory::euler(|t| (0.0, 0.0, (2.0 * t).sin()));
        let cfg = SimConfig::ideal(10.0);
        let cal = identity_cal();
        let data = simulate(&traj, &cfg).to_session(&cal);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        for s in fused
            .samples
            .iter()
            .filter(|s| s.t_s > 2.0 && s.t_s < 8.0)
            .step_by(23)
        {
            let truth = traj.alpha_body(s.t_s);
            assert!(
                (s.ang_accel - truth).norm() < 0.25,
                "t={} {:?} vs {:?}",
                s.t_s,
                s.ang_accel,
                truth
            );
        }
    }

    #[test]
    fn tip_trails_follow_the_orientation() {
        let traj = Trajectory::euler(|t| (0.0, 0.0, 0.5 * t));
        let cfg = SimConfig::ideal(4.0);
        let cal = identity_cal();
        let fused = fuse_session(
            &simulate(&traj, &cfg).to_session(&cal),
            &cal,
            &FuseConfig::default(),
        );
        let red = fused.tip_trail(End::Red);
        let blue = fused.tip_trail(End::Blue);
        assert_eq!(red.len(), fused.samples.len());
        for (r, b) in red.iter().zip(&blue) {
            assert!((r.norm() - 0.91).abs() < 1e-9);
            assert!((r + b).norm() < 1e-9, "the tips are opposite");
        }
        assert!((lever_arm_m() - 0.88).abs() < 1e-12);
    }

    #[test]
    fn empty_and_one_sided_sessions_do_not_panic() {
        let cal = identity_cal();
        let empty = fuse_session(&SessionData::default(), &cal, &FuseConfig::default());
        assert!(empty.samples.is_empty() && empty.pose_at(0.0).is_none());
        assert!(empty.tip_trail(End::Red).is_empty());
        let traj = Trajectory::tumble();
        let mut data = simulate(&traj, &SimConfig::ideal(3.0)).to_session(&cal);
        data.imu.retain(|r| r.end == End::Red);
        let fused = fuse_session(&data, &cal, &FuseConfig::default());
        assert!(
            fused.samples.is_empty(),
            "no centre force, no initial attitude"
        );
        let _ = zero_phase_lowpass;
    }

    #[test]
    fn the_scalar_lowpass_has_no_phase_shift() {
        let hz = 100.0;
        let mut pulse: Vec<f64> = (0..401)
            .map(|i| if (190..=210).contains(&i) { 1.0 } else { 0.0 })
            .collect();
        lowpass_zero_phase(&mut pulse, hz, 2.0);
        let peak = pulse
            .iter()
            .enumerate()
            .fold((0, 0.0), |m, (i, v)| if *v > m.1 { (i, *v) } else { m });
        assert_eq!(peak.0, 200, "the peak stays where the pulse was");
        assert!(pulse[0] < 0.01 && pulse[400] < 0.01);
        let mut short = [3.0];
        lowpass_zero_phase(&mut short, hz, 2.0);
        assert_eq!(short, [3.0]);
        let mut flat = vec![5.0; 50];
        lowpass_zero_phase(&mut flat, hz, 2.0);
        assert!(flat.iter().all(|v| (v - 5.0).abs() < 1e-12));
    }

    #[test]
    fn lowpass_and_derivative_handle_tiny_inputs() {
        let mut one = vec![Vec3::x()];
        zero_phase_lowpass(&mut one, 104.0, 15.0);
        assert_eq!(one[0], Vec3::x());
        let mut empty: Vec<Vec3> = Vec::new();
        zero_phase_lowpass(&mut empty, 104.0, 15.0);
        assert!(angular_acceleration(&[], &FuseConfig::default()).is_empty());
    }

    /// Cuts `data` into chunks of about 100 ms, like BLE packets, and feeds a
    /// live fuser with them.
    fn run_live(data: &SessionData, cal: &Calibration) -> (Vec<FusedSample>, LiveFuser) {
        let mut live = LiveFuser::new(cal, &FuseConfig::default());
        let mut out = Vec::new();
        let (lo, hi) = data.span_us().unwrap();
        let mut t = lo;
        while t <= hi {
            let end = t + 100_000;
            let chunk = SessionData {
                imu: data
                    .imu
                    .iter()
                    .filter(|r| (t..end).contains(&r.t_us))
                    .copied()
                    .collect(),
                mag: data
                    .mag
                    .iter()
                    .filter(|r| (t..end).contains(&r.t_us))
                    .copied()
                    .collect(),
                events: Vec::new(),
            };
            out.extend(live.push(&chunk).samples);
            t = end;
        }
        (out, live)
    }

    #[test]
    fn live_fusion_matches_the_batch_result_and_keeps_its_memory_bounded() {
        let cal = identity_cal();
        let sim = simulate(&Trajectory::tumble(), &SimConfig::ideal(20.0));
        let data = sim.to_session(&cal);
        let batch = fuse_session(&data, &cal, &FuseConfig::default());
        let (live, fuser) = run_live(&data, &cal);
        assert!(
            live.len() + 3 >= batch.samples.len(),
            "{} vs {}",
            live.len(),
            batch.samples.len()
        );
        // Same grid, same filter: orientations agree to well under a degree.
        for (a, b) in live.iter().zip(batch.samples.iter()) {
            assert!((a.t_s - b.t_s).abs() < 1e-9);
            assert!(a.q.angle_to(&b.q).to_degrees() < 0.5, "t={}", a.t_s);
        }
        assert!(fuser.run.samples.is_empty() && fuser.run.mags.len() <= 17 + 5);
        assert!(fuser.last_time().is_some_and(|t| t > 19.0));
        assert!(fuser.sigma_yaw() > 0.0);
        let [red, blue] = fuser.bias();
        assert!(red.norm() < 0.05 && blue.norm() < 0.05);
    }

    #[test]
    fn live_zero_needs_a_pose_and_returns_the_heading_record() {
        let cal = identity_cal();
        let mut live = LiveFuser::new(&cal, &FuseConfig::default());
        assert!(live.zero_now().is_none(), "no pose yet");
        assert!(live.field_reference().is_none());
        let sim = simulate(&Trajectory::tumble(), &SimConfig::ideal(5.0));
        let data = sim.to_session(&cal);
        let (_, mut live) = run_live(&data, &cal);
        let zero = live.zero_now().expect("a pose exists");
        assert!(zero.yaw_offset_rad.is_finite());
        assert!(zero.field_room.is_some());
        assert!(live.field_reference().is_some());
    }
}
