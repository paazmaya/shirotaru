//! Piecewise-linear time warp for Kata comparison (plan.md Phase 2).
//!
//! A reference take of `ref_duration_us` is split into contiguous segments,
//! each played at its own speed in `[0.5, 2.0]`. Evaluation in both
//! directions is `O(log K)`; the segment list serialises to versioned JSON,
//! shared by `timing_draft` and `timing_snapshot`.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Slowest allowed playback speed.
pub const SPEED_MIN: f32 = 0.5;
/// Fastest allowed playback speed.
pub const SPEED_MAX: f32 = 2.0;
/// Version written to and accepted from JSON.
pub const WARP_VERSION: u32 = 1;

/// One stretch of the reference timeline.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WarpSegment {
    /// Start in reference time, µs.
    pub t_ref_start_us: u64,
    /// End in reference time, µs.
    pub t_ref_end_us: u64,
    /// Playback speed, `0.5..=2.0`.
    pub speed: f32,
    /// Optional orientation tolerance override, percent of the reference.
    pub margin_pct: Option<u8>,
}

impl WarpSegment {
    fn duration(&self) -> u64 {
        self.t_ref_end_us - self.t_ref_start_us
    }

    fn warped_duration(&self) -> f64 {
        self.duration() as f64 / f64::from(self.speed)
    }
}

/// Why a segment list or an edit was rejected.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum WarpError {
    /// There are no segments, or the reference has no duration.
    #[error("the warp needs at least one segment of positive length")]
    Empty,
    /// The first segment does not start at 0.
    #[error("the first segment must start at 0")]
    NotStartingAtZero,
    /// A segment does not start where the previous one ends.
    #[error("segment {0} leaves a gap or overlaps the previous one")]
    Discontinuous(usize),
    /// A segment ends at or before its start.
    #[error("segment {0} has no length")]
    ZeroLength(usize),
    /// A speed outside `0.5..=2.0` or not finite.
    #[error("segment {index} speed {speed} is outside 0.5..=2.0")]
    SpeedOutOfRange {
        /// Segment index.
        index: usize,
        /// Offending speed.
        speed: f32,
    },
    /// A knot position or index is not valid for this edit.
    #[error("knot position or index is not valid")]
    BadKnot,
    /// A JSON document that cannot be read.
    #[error("invalid warp JSON: {0}")]
    Json(String),
    /// A JSON version this build does not know.
    #[error("unsupported warp version {0}")]
    UnsupportedVersion(u32),
}

/// A validated, evaluable time warp.
#[derive(Debug, Clone, PartialEq)]
pub struct TimeWarp {
    segments: Vec<WarpSegment>,
    /// Warped start time of each segment plus the total at the end.
    warped_start: Vec<f64>,
}

#[derive(Serialize, Deserialize)]
struct WarpDoc {
    version: u32,
    ref_duration_us: u64,
    segments: Vec<WarpSegment>,
}

fn validate(segments: &[WarpSegment]) -> Result<(), WarpError> {
    let first = segments.first().ok_or(WarpError::Empty)?;
    if first.t_ref_start_us != 0 {
        return Err(WarpError::NotStartingAtZero);
    }
    let mut expected = 0;
    for (i, s) in segments.iter().enumerate() {
        if s.t_ref_start_us != expected {
            return Err(WarpError::Discontinuous(i));
        }
        if s.t_ref_end_us <= s.t_ref_start_us {
            return Err(WarpError::ZeroLength(i));
        }
        if !s.speed.is_finite() || !(SPEED_MIN..=SPEED_MAX).contains(&s.speed) {
            return Err(WarpError::SpeedOutOfRange {
                index: i,
                speed: s.speed,
            });
        }
        expected = s.t_ref_end_us;
    }
    Ok(())
}

impl TimeWarp {
    /// Plays the whole reference at speed 1.
    pub fn identity(ref_duration_us: u64) -> Result<Self, WarpError> {
        TimeWarp::from_segments(vec![WarpSegment {
            t_ref_start_us: 0,
            t_ref_end_us: ref_duration_us,
            speed: 1.0,
            margin_pct: None,
        }])
    }

    /// Validates `segments`: contiguous from 0, positive lengths, speeds in
    /// range.
    pub fn from_segments(segments: Vec<WarpSegment>) -> Result<Self, WarpError> {
        validate(&segments)?;
        let mut tw = TimeWarp {
            segments,
            warped_start: Vec::new(),
        };
        tw.rebuild();
        Ok(tw)
    }

    fn rebuild(&mut self) {
        let mut acc = 0.0;
        self.warped_start.clear();
        for s in &self.segments {
            self.warped_start.push(acc);
            acc += s.warped_duration();
        }
        self.warped_start.push(acc);
    }

    /// The segments, in order.
    pub fn segments(&self) -> &[WarpSegment] {
        &self.segments
    }

    /// Length of the reference, µs.
    pub fn ref_duration_us(&self) -> u64 {
        self.segments.last().map_or(0, |s| s.t_ref_end_us)
    }

    /// Length of the warped timeline, µs.
    pub fn warped_duration_us(&self) -> f64 {
        self.warped_start.last().copied().unwrap_or(0.0)
    }

    /// Warped time to reference time, both in µs. Clamped to the ends.
    pub fn warped_to_ref(&self, t_warped_us: f64) -> f64 {
        let total = self.warped_duration_us();
        let t = t_warped_us.clamp(0.0, total);
        let i = self.warped_start[1..self.segments.len()].partition_point(|&w| w <= t);
        let s = &self.segments[i];
        (s.t_ref_start_us as f64 + (t - self.warped_start[i]) * f64::from(s.speed))
            .min(self.ref_duration_us() as f64)
    }

    /// Reference time to warped time, both in µs. Clamped to the ends.
    pub fn ref_to_warped(&self, t_ref_us: f64) -> f64 {
        let t = t_ref_us.clamp(0.0, self.ref_duration_us() as f64);
        let i = self.segments[..self.segments.len() - 1]
            .partition_point(|s| (s.t_ref_end_us as f64) <= t);
        let s = &self.segments[i];
        self.warped_start[i] + (t - s.t_ref_start_us as f64) / f64::from(s.speed)
    }

    /// Index of the segment containing a reference time.
    pub fn segment_at(&self, t_ref_us: u64) -> usize {
        self.segments[..self.segments.len() - 1].partition_point(|s| s.t_ref_end_us <= t_ref_us)
    }

    /// Splits the segment containing `t_ref_us`; both halves keep its speed
    /// and margin. Returns the new knot's index.
    pub fn insert_knot(&mut self, t_ref_us: u64) -> Result<usize, WarpError> {
        if t_ref_us == 0 || t_ref_us >= self.ref_duration_us() {
            return Err(WarpError::BadKnot);
        }
        let i = self.segment_at(t_ref_us);
        let s = self.segments[i];
        if t_ref_us == s.t_ref_start_us {
            return Err(WarpError::BadKnot);
        }
        let left = WarpSegment {
            t_ref_end_us: t_ref_us,
            ..s
        };
        let right = WarpSegment {
            t_ref_start_us: t_ref_us,
            ..s
        };
        self.segments[i] = left;
        self.segments.insert(i + 1, right);
        self.rebuild();
        Ok(i + 1)
    }

    /// Moves knot `knot` (the boundary before segment `knot`) to `t_ref_us`,
    /// which must stay strictly between its neighbours.
    pub fn move_knot(&mut self, knot: usize, t_ref_us: u64) -> Result<(), WarpError> {
        if knot == 0 || knot >= self.segments.len() {
            return Err(WarpError::BadKnot);
        }
        let lo = self.segments[knot - 1].t_ref_start_us;
        let hi = self.segments[knot].t_ref_end_us;
        if t_ref_us <= lo || t_ref_us >= hi {
            return Err(WarpError::BadKnot);
        }
        self.segments[knot - 1].t_ref_end_us = t_ref_us;
        self.segments[knot].t_ref_start_us = t_ref_us;
        self.rebuild();
        Ok(())
    }

    /// Removes knot `knot`, merging the two segments around it. The merged
    /// speed keeps the warped duration of the pair; the margin override is
    /// kept only when both agreed.
    pub fn delete_knot(&mut self, knot: usize) -> Result<(), WarpError> {
        if knot == 0 || knot >= self.segments.len() {
            return Err(WarpError::BadKnot);
        }
        let a = self.segments[knot - 1];
        let b = self.segments[knot];
        let ref_len = (a.duration() + b.duration()) as f64;
        let speed = (ref_len / (a.warped_duration() + b.warped_duration()))
            .clamp(f64::from(SPEED_MIN), f64::from(SPEED_MAX)) as f32;
        self.segments[knot - 1] = WarpSegment {
            t_ref_start_us: a.t_ref_start_us,
            t_ref_end_us: b.t_ref_end_us,
            speed,
            margin_pct: if a.margin_pct == b.margin_pct {
                a.margin_pct
            } else {
                None
            },
        };
        self.segments.remove(knot);
        self.rebuild();
        Ok(())
    }

    /// Sets the speed of one segment.
    pub fn set_speed(&mut self, index: usize, speed: f32) -> Result<(), WarpError> {
        if index >= self.segments.len() {
            return Err(WarpError::BadKnot);
        }
        if !speed.is_finite() || !(SPEED_MIN..=SPEED_MAX).contains(&speed) {
            return Err(WarpError::SpeedOutOfRange { index, speed });
        }
        self.segments[index].speed = speed;
        self.rebuild();
        Ok(())
    }

    /// Sets or clears the margin override of one segment.
    pub fn set_margin(&mut self, index: usize, margin_pct: Option<u8>) -> Result<(), WarpError> {
        self.segments
            .get_mut(index)
            .ok_or(WarpError::BadKnot)?
            .margin_pct = margin_pct;
        Ok(())
    }

    /// Back to one segment at speed 1.
    pub fn reset(&mut self) {
        let d = self.ref_duration_us();
        self.segments = vec![WarpSegment {
            t_ref_start_us: 0,
            t_ref_end_us: d,
            speed: 1.0,
            margin_pct: None,
        }];
        self.rebuild();
    }

    /// Versioned JSON.
    pub fn to_json(&self) -> String {
        let doc = WarpDoc {
            version: WARP_VERSION,
            ref_duration_us: self.ref_duration_us(),
            segments: self.segments.clone(),
        };
        serde_json::to_string(&doc).unwrap_or_default()
    }

    /// Reads the versioned JSON and validates it.
    pub fn from_json(json: &str) -> Result<Self, WarpError> {
        let doc: WarpDoc =
            serde_json::from_str(json).map_err(|e| WarpError::Json(e.to_string()))?;
        if doc.version != WARP_VERSION {
            return Err(WarpError::UnsupportedVersion(doc.version));
        }
        let tw = TimeWarp::from_segments(doc.segments)?;
        if tw.ref_duration_us() != doc.ref_duration_us {
            return Err(WarpError::Json(
                "ref_duration_us does not match the segments".into(),
            ));
        }
        Ok(tw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(a: u64, b: u64, speed: f32) -> WarpSegment {
        WarpSegment {
            t_ref_start_us: a,
            t_ref_end_us: b,
            speed,
            margin_pct: None,
        }
    }

    fn sample() -> TimeWarp {
        // 0–10 s at 2×, 10–20 s at 1×, 20–30 s at 0.5×.
        TimeWarp::from_segments(vec![
            seg(0, 10_000_000, 2.0),
            seg(10_000_000, 20_000_000, 1.0),
            seg(20_000_000, 30_000_000, 0.5),
        ])
        .unwrap()
    }

    #[test]
    fn identity_maps_time_to_itself() {
        let tw = TimeWarp::identity(5_000_000).unwrap();
        assert_eq!(tw.warped_duration_us(), 5_000_000.0);
        assert_eq!(tw.warped_to_ref(1_234_567.0), 1_234_567.0);
        assert_eq!(tw.ref_to_warped(4_000_000.0), 4_000_000.0);
        assert_eq!(TimeWarp::identity(0).unwrap_err(), WarpError::ZeroLength(0));
    }

    #[test]
    fn evaluates_both_directions_across_segments() {
        let tw = sample();
        assert_eq!(tw.ref_duration_us(), 30_000_000);
        // 5 s + 10 s + 20 s of warped time.
        assert!((tw.warped_duration_us() - 35_000_000.0).abs() < 1e-6);
        assert!((tw.ref_to_warped(10_000_000.0) - 5_000_000.0).abs() < 1e-6);
        assert!((tw.ref_to_warped(25_000_000.0) - 25_000_000.0).abs() < 1e-6);
        assert!((tw.warped_to_ref(2_500_000.0) - 5_000_000.0).abs() < 1e-6);
        assert!((tw.warped_to_ref(5_000_000.0) - 10_000_000.0).abs() < 1e-6);
        assert!((tw.warped_to_ref(30_000_000.0) - 27_500_000.0).abs() < 1e-6);
        for t in [0.0, 1.0e6, 7.3e6, 10.0e6, 12.5e6, 20.0e6, 29.9e6, 30.0e6] {
            assert!(
                (tw.warped_to_ref(tw.ref_to_warped(t)) - t).abs() < 1e-3,
                "t = {t}"
            );
        }
        assert_eq!(tw.warped_to_ref(-5.0), 0.0);
        assert_eq!(tw.warped_to_ref(1.0e12), 30_000_000.0);
        assert_eq!(tw.ref_to_warped(-1.0), 0.0);
        assert!((tw.ref_to_warped(1.0e12) - 35_000_000.0).abs() < 1e-6);
        assert_eq!(tw.segment_at(0), 0);
        assert_eq!(tw.segment_at(10_000_000), 1);
        assert_eq!(tw.segment_at(29_999_999), 2);
    }

    #[test]
    fn validation_catches_every_malformed_list() {
        assert_eq!(
            TimeWarp::from_segments(vec![]).unwrap_err(),
            WarpError::Empty
        );
        assert_eq!(
            TimeWarp::from_segments(vec![seg(5, 10, 1.0)]).unwrap_err(),
            WarpError::NotStartingAtZero
        );
        assert_eq!(
            TimeWarp::from_segments(vec![seg(0, 10, 1.0), seg(12, 20, 1.0)]).unwrap_err(),
            WarpError::Discontinuous(1)
        );
        assert_eq!(
            TimeWarp::from_segments(vec![seg(0, 10, 1.0), seg(10, 10, 1.0)]).unwrap_err(),
            WarpError::ZeroLength(1)
        );
        for bad in [0.4f32, 2.1, f32::NAN, f32::INFINITY] {
            let e = TimeWarp::from_segments(vec![seg(0, 10, bad)]).unwrap_err();
            assert!(matches!(e, WarpError::SpeedOutOfRange { index: 0, .. }));
        }
        assert!(WarpError::BadKnot.to_string().contains("knot"));
        assert!(TimeWarp::from_segments(vec![seg(0, 10, 0.5), seg(10, 20, 2.0)]).is_ok());
    }

    #[test]
    fn knots_can_be_inserted_moved_and_deleted() {
        let mut tw = TimeWarp::identity(10_000_000).unwrap();
        assert_eq!(tw.insert_knot(4_000_000).unwrap(), 1);
        assert_eq!(tw.insert_knot(7_000_000).unwrap(), 2);
        assert_eq!(tw.segments().len(), 3);
        assert_eq!(
            tw.insert_knot(4_000_000),
            Err(WarpError::BadKnot),
            "already a knot"
        );
        assert_eq!(tw.insert_knot(0), Err(WarpError::BadKnot));
        assert_eq!(tw.insert_knot(10_000_000), Err(WarpError::BadKnot));
        tw.set_speed(1, 2.0).unwrap();
        tw.set_margin(1, Some(30)).unwrap();
        assert!((tw.warped_duration_us() - (4.0e6 + 1.5e6 + 3.0e6)).abs() < 1e-6);
        tw.move_knot(1, 5_000_000).unwrap();
        assert!((tw.warped_duration_us() - (5.0e6 + 1.0e6 + 3.0e6)).abs() < 1e-6);
        assert_eq!(tw.move_knot(1, 7_000_000), Err(WarpError::BadKnot));
        assert_eq!(tw.move_knot(1, 0), Err(WarpError::BadKnot));
        assert_eq!(tw.move_knot(0, 1), Err(WarpError::BadKnot));
        assert_eq!(tw.move_knot(3, 1), Err(WarpError::BadKnot));
        let before = tw.warped_duration_us();
        tw.delete_knot(1).unwrap();
        assert_eq!(tw.segments().len(), 2);
        // The speed is stored as f32, so the merged length matches to a few µs.
        assert!(
            (tw.warped_duration_us() - before).abs() < 10.0,
            "merging keeps the warped length"
        );
        assert_eq!(
            tw.segments()[0].margin_pct,
            None,
            "differing margins are dropped"
        );
        assert_eq!(tw.delete_knot(0), Err(WarpError::BadKnot));
        assert_eq!(tw.delete_knot(5), Err(WarpError::BadKnot));
        tw.reset();
        assert_eq!(tw.segments().len(), 1);
        assert_eq!(tw.warped_duration_us(), 10_000_000.0);
    }

    #[test]
    fn edits_validate_their_arguments() {
        let mut tw = sample();
        assert!(matches!(
            tw.set_speed(0, 3.0),
            Err(WarpError::SpeedOutOfRange { .. })
        ));
        assert_eq!(tw.set_speed(9, 1.0), Err(WarpError::BadKnot));
        assert_eq!(tw.set_margin(9, None), Err(WarpError::BadKnot));
        assert_eq!(tw.segments()[0].speed, 2.0);
        // Merging a 2x and a 0.5x segment of equal length gives 0.8x.
        let mut two = TimeWarp::from_segments(vec![
            WarpSegment {
                margin_pct: Some(40),
                ..seg(0, 10, 2.0)
            },
            WarpSegment {
                margin_pct: Some(40),
                ..seg(10, 20, 0.5)
            },
        ])
        .unwrap();
        two.delete_knot(1).unwrap();
        assert!((two.segments()[0].speed - 0.8).abs() < 1e-6);
        assert_eq!(two.segments()[0].margin_pct, Some(40));
    }

    #[test]
    fn json_is_versioned_and_round_trips() {
        let mut tw = sample();
        tw.set_margin(2, Some(25)).unwrap();
        let json = tw.to_json();
        assert!(json.contains("\"version\":1"));
        assert_eq!(TimeWarp::from_json(&json).unwrap(), tw);
        assert!(matches!(
            TimeWarp::from_json("nope"),
            Err(WarpError::Json(_))
        ));
        let v2 = json.replace("\"version\":1", "\"version\":2");
        assert_eq!(
            TimeWarp::from_json(&v2).unwrap_err(),
            WarpError::UnsupportedVersion(2)
        );
        let wrong = json.replace("\"ref_duration_us\":30000000", "\"ref_duration_us\":29");
        assert!(matches!(
            TimeWarp::from_json(&wrong),
            Err(WarpError::Json(_))
        ));
        let bad = json.replace("\"speed\":2.0", "\"speed\":9.0");
        assert!(matches!(
            TimeWarp::from_json(&bad),
            Err(WarpError::SpeedOutOfRange { .. })
        ));
    }
}
