//! Time alignment of the two ends onto one uniform grid (plan.md Phase 2,
//! "Combined tips" step 1): the two FIFOs never sample at the same instants.

use std::collections::VecDeque;

use crate::units::Vec3;

/// A value that can be interpolated linearly.
pub trait Interp: Clone {
    /// `self` at `a = 0`, `other` at `a = 1`.
    fn lerp(&self, other: &Self, a: f64) -> Self;
}

impl Interp for Vec3 {
    fn lerp(&self, other: &Self, a: f64) -> Self {
        self + (other - self) * a
    }
}

/// A calibrated body-frame IMU reading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuReading {
    /// Specific force, m/s².
    pub accel: Vec3,
    /// Angular rate, rad/s.
    pub gyro: Vec3,
    /// A channel was at full scale.
    pub clipped: bool,
}

impl Interp for ImuReading {
    fn lerp(&self, other: &Self, a: f64) -> Self {
        ImuReading {
            accel: self.accel.lerp(&other.accel, a),
            gyro: self.gyro.lerp(&other.gyro, a),
            clipped: self.clipped || other.clipped,
        }
    }
}

/// A magnetometer reading with its overflow flag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagReading {
    /// Calibrated body-frame field, µT.
    pub field: Vec3,
    /// The chip reported overflow.
    pub overflow: bool,
}

impl Interp for MagReading {
    fn lerp(&self, other: &Self, a: f64) -> Self {
        MagReading {
            field: self.field.lerp(&other.field, a),
            overflow: self.overflow || other.overflow,
        }
    }
}

/// Both ends at one grid instant. An end is `None` when it has no usable
/// data there (missing, or a gap between its samples).
#[derive(Debug, Clone, PartialEq)]
pub struct Aligned<T> {
    /// Grid time in seconds.
    pub t: f64,
    /// Red and blue values.
    pub values: [Option<T>; 2],
}

/// Interpolates two sample streams onto a uniform grid.
#[derive(Debug, Clone)]
pub struct Aligner2<T: Interp> {
    queues: [VecDeque<(f64, T)>; 2],
    period: f64,
    max_gap: f64,
    stall: f64,
    t0: Option<f64>,
    k: u64,
}

impl<T: Interp> Aligner2<T> {
    /// A grid of `hz` samples per second. Samples further apart than
    /// `max_gap_s` are not bridged, and an end silent for more than
    /// `stall_s` while the other advances is reported missing.
    pub fn new(hz: f64, max_gap_s: f64, stall_s: f64) -> Self {
        Aligner2 {
            queues: [VecDeque::new(), VecDeque::new()],
            period: 1.0 / hz,
            max_gap: max_gap_s,
            stall: stall_s,
            t0: None,
            k: 0,
        }
    }

    /// Adds a sample of end `index` (0 red, 1 blue). Samples that do not
    /// advance time are ignored.
    pub fn push(&mut self, index: usize, t: f64, value: T) {
        let q = &mut self.queues[index];
        if q.back().is_some_and(|(last, _)| t <= *last) {
            return;
        }
        q.push_back((t, value));
    }

    fn last_t(&self, i: usize) -> Option<f64> {
        self.queues[i].back().map(|(t, _)| *t)
    }

    fn first_t(&self, i: usize) -> Option<f64> {
        self.queues[i].front().map(|(t, _)| *t)
    }

    fn start_time(&self, flush: bool) -> Option<f64> {
        match (self.first_t(0), self.first_t(1)) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) | (None, Some(a)) => {
                let i = usize::from(self.first_t(0).is_none());
                let advanced = self.last_t(i).is_some_and(|l| l - a > self.stall);
                (advanced || flush).then_some(a)
            }
            (None, None) => None,
        }
    }

    fn sample_at(&mut self, i: usize, g: f64) -> Option<T> {
        let q = &mut self.queues[i];
        while q.len() >= 2 && q[1].0 <= g {
            q.pop_front();
        }
        let (t_a, a) = q.front()?;
        if *t_a > g {
            return None;
        }
        if (g - *t_a).abs() < 1e-12 {
            return Some(a.clone());
        }
        let (t_b, b) = q.get(1)?;
        if t_b - t_a > self.max_gap {
            return None;
        }
        Some(a.lerp(b, (g - t_a) / (t_b - t_a)))
    }

    /// The next grid instant, or `None` while a stream has not yet reached
    /// it. With `flush` the grid runs until the last sample of either end.
    pub fn pop(&mut self, flush: bool) -> Option<Aligned<T>> {
        let t0 = match self.t0 {
            Some(t0) => t0,
            None => {
                let t0 = self.start_time(flush)?;
                self.t0 = Some(t0);
                t0
            }
        };
        let g = t0 + self.k as f64 * self.period;
        let reach = [self.last_t(0), self.last_t(1)];
        let ready = |r: Option<f64>| r.is_some_and(|l| l >= g - 1e-12);
        let newest = reach
            .iter()
            .flatten()
            .fold(f64::NEG_INFINITY, |m, v| m.max(*v));
        let stalled = |r: Option<f64>| !ready(r) && newest - g > self.stall;
        let release = if flush {
            newest >= g - 1e-12
        } else {
            (ready(reach[0]) || stalled(reach[0])) && (ready(reach[1]) || stalled(reach[1]))
        };
        if !release {
            return None;
        }
        self.k += 1;
        Some(Aligned {
            t: g,
            values: [self.sample_at(0, g), self.sample_at(1, g)],
        })
    }

    /// Drains every grid instant that is ready.
    pub fn drain(&mut self, flush: bool) -> Vec<Aligned<T>> {
        let mut out = Vec::new();
        while let Some(a) = self.pop(flush) {
            out.push(a);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp(a: &mut Aligner2<Vec3>, i: usize, t0: f64, hz: f64, n: usize, slope: f64) {
        for k in 0..n {
            let t = t0 + k as f64 / hz;
            a.push(i, t, Vec3::new(slope * t, 0.0, 0.0));
        }
    }

    #[test]
    fn interpolates_offset_streams_exactly_for_a_ramp() {
        let mut a = Aligner2::<Vec3>::new(104.0, 0.05, 0.25);
        ramp(&mut a, 0, 0.0, 104.0, 200, 2.0);
        ramp(&mut a, 1, 0.0037, 104.0, 200, 2.0);
        let out = a.drain(false);
        assert!(out.len() > 150);
        for s in &out {
            for v in s.values.iter() {
                let v = v.expect("both ends present");
                assert!((v.x - 2.0 * s.t).abs() < 1e-9, "t={} v={}", s.t, v.x);
            }
        }
        assert!((out[1].t - out[0].t - 1.0 / 104.0).abs() < 1e-12);
        assert!(
            (out[0].t - 0.0037).abs() < 1e-12,
            "grid starts at the later stream"
        );
    }

    #[test]
    fn waits_for_the_slower_end_and_ignores_time_going_backwards() {
        let mut a = Aligner2::<Vec3>::new(10.0, 0.5, 5.0);
        a.push(0, 0.0, Vec3::zeros());
        a.push(0, 1.0, Vec3::zeros());
        a.push(0, 0.5, Vec3::zeros()); // ignored
        assert!(a.pop(false).is_none(), "blue has not started");
        a.push(1, 0.0, Vec3::zeros());
        assert!(a.pop(false).is_some());
        assert!(a.pop(false).is_none(), "blue has not reached 0.1 s");
        a.push(1, 0.2, Vec3::zeros());
        assert_eq!(a.drain(false).len(), 2);
    }

    #[test]
    fn a_silent_end_is_reported_missing_instead_of_blocking() {
        let mut a = Aligner2::<Vec3>::new(10.0, 0.5, 0.35);
        ramp(&mut a, 0, 0.0, 10.0, 30, 1.0);
        ramp(&mut a, 1, 0.0, 10.0, 3, 1.0);
        let out = a.drain(false);
        assert!(out.iter().take(3).all(|s| s.values[1].is_some()));
        let later: Vec<_> = out.iter().filter(|s| s.t > 0.35).collect();
        assert!(!later.is_empty());
        assert!(
            later
                .iter()
                .all(|s| s.values[1].is_none() && s.values[0].is_some())
        );
    }

    #[test]
    fn a_single_end_session_starts_once_it_has_advanced() {
        let mut a = Aligner2::<Vec3>::new(10.0, 0.5, 0.35);
        a.push(1, 1.0, Vec3::zeros());
        assert!(a.pop(false).is_none());
        ramp(&mut a, 1, 1.0, 10.0, 10, 1.0);
        let out = a.drain(false);
        assert!(!out.is_empty());
        assert!(
            out.iter()
                .all(|s| s.values[0].is_none() && s.values[1].is_some())
        );
        assert!((out[0].t - 1.0).abs() < 1e-12);
    }

    #[test]
    fn flush_releases_the_tail_and_a_lone_sample() {
        let mut a = Aligner2::<Vec3>::new(10.0, 0.5, 5.0);
        a.push(0, 2.0, Vec3::zeros());
        assert!(a.pop(false).is_none());
        let out = a.drain(true);
        assert_eq!(out.len(), 1);
        assert!(a.pop(true).is_none(), "nothing newer than the last sample");
        let mut empty = Aligner2::<Vec3>::new(10.0, 0.5, 5.0);
        assert!(empty.pop(true).is_none());
    }

    #[test]
    fn gaps_are_not_bridged() {
        let mut a = Aligner2::<Vec3>::new(100.0, 0.05, 1.0);
        for (i, t) in [
            (0usize, 0.0),
            (0, 0.01),
            (0, 0.5),
            (0, 0.51),
            (1, 0.0),
            (1, 0.01),
            (1, 0.5),
            (1, 0.51),
        ] {
            a.push(i, t, Vec3::new(t, 0.0, 0.0));
        }
        let out = a.drain(false);
        let mid = out.iter().find(|s| (s.t - 0.2).abs() < 0.0051).unwrap();
        assert!(mid.values.iter().all(|v| v.is_none()));
        let before = out.iter().find(|s| (s.t - 0.005).abs() < 0.0051).unwrap();
        assert!(before.values.iter().all(|v| v.is_some()));
    }

    #[test]
    fn interpolation_ors_the_flags() {
        let a = ImuReading {
            accel: Vec3::zeros(),
            gyro: Vec3::zeros(),
            clipped: false,
        };
        let b = ImuReading {
            accel: Vec3::new(2.0, 0.0, 0.0),
            gyro: Vec3::zeros(),
            clipped: true,
        };
        let mid = a.lerp(&b, 0.5);
        assert!(mid.clipped);
        assert!((mid.accel.x - 1.0).abs() < 1e-12);
        let m = MagReading {
            field: Vec3::zeros(),
            overflow: true,
        };
        assert!(m.lerp(&m, 0.3).overflow);
        assert!(
            !MagReading {
                field: Vec3::x(),
                overflow: false
            }
            .lerp(
                &MagReading {
                    field: Vec3::zeros(),
                    overflow: false
                },
                0.5
            )
            .overflow
        );
    }

    #[test]
    fn a_grid_hit_exactly_returns_the_sample() {
        let mut a = Aligner2::<Vec3>::new(10.0, 0.5, 5.0);
        a.push(0, 0.0, Vec3::new(1.0, 0.0, 0.0));
        a.push(1, 0.0, Vec3::new(2.0, 0.0, 0.0));
        let s = a.pop(true).unwrap();
        assert_eq!(s.values[0].unwrap().x, 1.0);
        assert_eq!(s.values[1].unwrap().x, 2.0);
    }
}
