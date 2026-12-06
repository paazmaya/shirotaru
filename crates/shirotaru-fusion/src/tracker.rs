//! Per-end orientation and long-axis elevation, for the game selector
//! (game.md §2.2).
//!
//! Each end is fused independently from its own gyroscope and accelerometer
//! (no magnetometer: elevation is gravity-referenced and needs no heading),
//! then the two elevation streams are time-aligned on the shared gateway
//! clock. The selector compares them, so a clipped, stale or disagreeing end
//! closes the input gate instead of being guessed from the other.

use shirotaru_proto::{IMU_ODR_HZ, ImuPacket, SyncQuality};

use crate::calib::Calibration;
use crate::filter::{FilterConfig, Mahony};
use crate::plane::long_axis_elevation_deg;
use crate::resample::{Aligner2, Interp};
use crate::session::ImuRow;
use crate::units::{GRID_HZ, Vec3};

/// What the aligner interpolates: one end's elevation and flags.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndElevation {
    /// Long-axis elevation above the horizontal, degrees.
    pub deg: f64,
    /// A channel was at full scale.
    pub clipped: bool,
    /// The end's clock synchronisation is degraded (`paired`).
    pub degraded: bool,
}

impl Interp for EndElevation {
    fn lerp(&self, other: &Self, a: f64) -> Self {
        EndElevation {
            deg: self.deg + (other.deg - self.deg) * a,
            clipped: self.clipped || other.clipped,
            degraded: self.degraded || other.degraded,
        }
    }
}

/// Both ends' elevation at one grid instant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElevationFrame {
    /// Grid time in microseconds (gateway timebase of the input).
    pub t_us: i64,
    /// Red and blue; `None` when an end has no data at this instant.
    pub ends: [Option<EndElevation>; 2],
}

impl ElevationFrame {
    /// Both ends present: their mean and absolute difference in degrees.
    pub fn mean_and_spread(&self) -> Option<(f64, f64)> {
        match self.ends {
            [Some(r), Some(b)] => Some(((r.deg + b.deg) / 2.0, (r.deg - b.deg).abs())),
            _ => None,
        }
    }
}

/// An independent filter for one end.
struct EndTracker {
    filter: Mahony,
    last_t: Option<f64>,
    started: bool,
}

/// Longest sample interval the filter integrates over; a longer silence
/// restarts the end from gravity.
const MAX_STEP_S: f64 = 0.25;

impl EndTracker {
    fn new(cfg: FilterConfig) -> Self {
        EndTracker {
            filter: Mahony::new(cfg),
            last_t: None,
            started: false,
        }
    }

    fn update(&mut self, t: f64, accel: &Vec3, gyro: &Vec3) -> f64 {
        let restart = self.last_t.is_none_or(|l| t - l > MAX_STEP_S);
        if !self.started || restart {
            self.filter.init_from_gravity(accel, 0.0);
            self.started = true;
        } else if let Some(l) = self.last_t {
            let dt = t - l;
            if dt > 0.0 {
                self.filter.update(dt, gyro, Some(accel), None);
            }
        }
        self.last_t = Some(t);
        long_axis_elevation_deg(&self.filter.quaternion())
    }
}

/// Fuses both ends independently and emits aligned elevation frames.
pub struct ElevationTracker {
    cal: Calibration,
    cfg: FilterConfig,
    ends: [EndTracker; 2],
    aligner: Aligner2<EndElevation>,
}

impl ElevationTracker {
    /// A tracker using the stick's calibration.
    pub fn new(cal: Calibration, cfg: FilterConfig) -> Self {
        ElevationTracker {
            cal,
            cfg,
            ends: [EndTracker::new(cfg), EndTracker::new(cfg)],
            aligner: Aligner2::new(GRID_HZ, 0.05, 0.25),
        }
    }

    /// Forgets all state (new boot, reconnect, new round).
    pub fn reset(&mut self) {
        self.ends = [EndTracker::new(self.cfg), EndTracker::new(self.cfg)];
        self.aligner = Aligner2::new(GRID_HZ, 0.05, 0.25);
    }

    fn to_frames(aligned: Vec<crate::resample::Aligned<EndElevation>>) -> Vec<ElevationFrame> {
        aligned
            .into_iter()
            .map(|a| ElevationFrame {
                t_us: (a.t * 1e6).round() as i64,
                ends: a.values,
            })
            .collect()
    }

    /// Feeds one calibrated row; returns the frames that became ready.
    pub fn push_row(&mut self, row: &ImuRow, degraded: bool) -> Vec<ElevationFrame> {
        let t = row.t_us as f64 * 1e-6;
        let deg =
            self.ends[row.end.index()].update(t, &Vec3::from(row.accel), &Vec3::from(row.gyro));
        self.aligner.push(
            row.end.index(),
            t,
            EndElevation {
                deg,
                clipped: row.clipped,
                degraded,
            },
        );
        Self::to_frames(self.aligner.drain(false))
    }

    /// Feeds one `ImuPacket` (times are gateway µs as received).
    pub fn push_packet(&mut self, p: &ImuPacket) -> Vec<ElevationFrame> {
        let period = if p.odr_hz_x100 == 0 {
            1e6 / f64::from(IMU_ODR_HZ)
        } else {
            1e8 / f64::from(p.odr_hz_x100)
        };
        let degraded = p.sync == SyncQuality::Degraded;
        let clip_packet = p.clipping != 0;
        for (i, raw) in p.samples.iter().enumerate() {
            let (accel, gyro) = self.cal.imu_to_body(p.end, *raw);
            let t = (p.t_us as f64 + i as f64 * period) * 1e-6;
            let deg = self.ends[p.end.index()].update(t, &accel, &gyro);
            let saturated = raw.iter().any(|v| *v == i16::MAX || *v == i16::MIN);
            self.aligner.push(
                p.end.index(),
                t,
                EndElevation {
                    deg,
                    clipped: clip_packet || saturated,
                    degraded,
                },
            );
        }
        Self::to_frames(self.aligner.drain(false))
    }

    /// Releases everything still waiting for the other end.
    pub fn flush(&mut self) -> Vec<ElevationFrame> {
        Self::to_frames(self.aligner.drain(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::{SimConfig, Trajectory, simulate};
    use shirotaru_proto::End;

    fn run(traj: &Trajectory, cfg: &SimConfig) -> Vec<ElevationFrame> {
        let cal = Calibration::standard();
        let data = simulate(traj, cfg).to_session(&cal);
        let mut t = ElevationTracker::new(cal, FilterConfig::default());
        let mut frames = Vec::new();
        for r in &data.imu {
            frames.extend(t.push_row(r, false));
        }
        frames.extend(t.flush());
        frames
    }

    #[test]
    fn both_ends_follow_a_slow_elevation_profile() {
        let traj = Trajectory::elevation_profile(vec![
            (0.0, 0.0),
            (2.0, 0.0),
            (3.0, 25.0),
            (6.0, 25.0),
            (7.0, -25.0),
            (10.0, -25.0),
        ]);
        let mut cfg = SimConfig::realistic(10.0, 8);
        cfg.blue_offset_s = 0.0037;
        let frames = run(&traj, &cfg);
        assert!(frames.len() > 900);
        for f in frames
            .iter()
            .filter(|f| f.t_us > 500_000 && f.t_us < 9_900_000)
        {
            let truth =
                crate::plane::long_axis_elevation_deg(&traj.orientation(f.t_us as f64 * 1e-6));
            let [Some(r), Some(b)] = f.ends else {
                panic!("both ends expected at {}", f.t_us)
            };
            // Fast moves are lagged by the gravity gating; settled values are tight.
            let t = f.t_us as f64 * 1e-6;
            if (t > 1.0 && t < 2.5) || (t > 4.0 && t < 6.5) || t > 8.5 {
                assert!(
                    (r.deg - truth).abs() < 2.0,
                    "red {} vs {truth} at {t}",
                    r.deg
                );
                assert!(
                    (b.deg - truth).abs() < 2.0,
                    "blue {} vs {truth} at {t}",
                    b.deg
                );
                assert!((r.deg - b.deg).abs() < 2.5);
            }
            assert!(!r.clipped && !b.degraded);
        }
        let f = frames.iter().find(|f| f.t_us > 5_000_000).unwrap();
        let (mean, spread) = f.mean_and_spread().unwrap();
        assert!((mean - 25.0).abs() < 2.0 && spread < 2.5);
    }

    #[test]
    fn packets_give_the_same_frames_as_rows() {
        let traj = Trajectory::elevation_profile(vec![(0.0, 0.0), (3.0, 20.0)]);
        let sim = simulate(&traj, &SimConfig::ideal(3.0));
        let mut by_packet = ElevationTracker::new(Calibration::standard(), FilterConfig::default());
        let mut frames = Vec::new();
        for m in sim.packetize(5, 1) {
            if let shirotaru_proto::Message::ImuPacket(p) = m {
                frames.extend(by_packet.push_packet(&p));
            }
        }
        frames.extend(by_packet.flush());
        assert!(frames.len() > 280);
        let last = frames.last().unwrap();
        let truth = 20.0;
        let (mean, _) = last.mean_and_spread().unwrap();
        assert!((mean - truth).abs() < 1.0, "{mean}");
    }

    #[test]
    fn flags_and_missing_ends_reach_the_frames() {
        let cal = Calibration::standard();
        let sim = simulate(
            &Trajectory::still(crate::units::Quat::identity()),
            &SimConfig::ideal(2.0),
        );
        let mut t = ElevationTracker::new(cal.clone(), FilterConfig::default());
        let mut frames = Vec::new();
        for m in sim.packetize(5, 1) {
            if let shirotaru_proto::Message::ImuPacket(mut p) = m {
                if p.end == End::Blue {
                    p.sync = SyncQuality::Degraded;
                    p.clipping = 1;
                    p.odr_hz_x100 = 0;
                    if p.t_us > 1_000_000 {
                        continue; // the blue end falls silent
                    }
                }
                frames.extend(t.push_packet(&p));
            }
        }
        let early = frames
            .iter()
            .find(|f| f.t_us > 200_000 && f.t_us < 800_000)
            .unwrap();
        let blue = early.ends[1].unwrap();
        assert!(blue.clipped && blue.degraded);
        assert!(!early.ends[0].unwrap().clipped);
        let late = frames.iter().rev().find(|f| f.t_us > 1_800_000);
        if let Some(l) = late {
            assert!(l.ends[1].is_none() && l.ends[0].is_some());
            assert!(l.mean_and_spread().is_none());
        }
        assert!(
            frames
                .iter()
                .any(|f| f.t_us > 1_500_000 && f.ends[1].is_none())
        );
        t.reset();
        assert!(t.flush().is_empty());
    }

    #[test]
    fn a_long_silence_restarts_the_end_from_gravity() {
        let mut e = EndTracker::new(FilterConfig::default());
        let up = Vec3::new(0.0, 0.0, 9.80665);
        let tilted = crate::units::Quat::from_euler_angles(0.0, -0.3, 0.0).inverse() * up;
        assert!(e.update(0.0, &up, &Vec3::zeros()).abs() < 1e-6);
        let after = e.update(5.0, &tilted, &Vec3::zeros());
        assert!(
            (after - 17.2).abs() < 0.2,
            "re-initialised at once, not converged slowly: {after}"
        );
        let step = e.update(5.0, &tilted, &Vec3::zeros());
        assert!(
            (step - after).abs() < 1e-6,
            "a repeated timestamp is ignored"
        );
    }

    #[test]
    fn interpolation_ors_flags() {
        let a = EndElevation {
            deg: 0.0,
            clipped: false,
            degraded: false,
        };
        let b = EndElevation {
            deg: 10.0,
            clipped: true,
            degraded: true,
        };
        let m = a.lerp(&b, 0.5);
        assert_eq!(m.deg, 5.0);
        assert!(m.clipped && m.degraded);
    }
}
