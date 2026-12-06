//! Neutral reference capture and the front-tip check (game.md §2.2, §4.4).

use std::collections::VecDeque;

use shirotaru_fusion::tracker::ElevationFrame;

/// How long the stick must rest, microseconds.
pub const REST_WINDOW_US: i64 = 500_000;
/// Largest wander of either end during the window, degrees.
pub const REST_TOLERANCE_DEG: f64 = 1.5;
/// Largest disagreement of the ends during the window, degrees.
pub const REST_AGREE_DEG: f64 = 5.0;

/// Captures the neutral elevation of each end from a still, level hold
/// ("Point the red tip at the screen, hold the stick level and still").
#[derive(Debug, Clone)]
pub struct NeutralCapture {
    window: VecDeque<(i64, [f64; 2])>,
}

impl NeutralCapture {
    /// An empty capture.
    pub fn new() -> Self {
        NeutralCapture {
            window: VecDeque::new(),
        }
    }

    /// Starts over (also used by the pause menu's Re-center).
    pub fn reset(&mut self) {
        self.window.clear();
    }

    /// Feeds one frame. Returns the neutral elevation per end (red, blue) once
    /// a full window is valid and still; frames with a missing, clipped or
    /// degraded end restart the window.
    pub fn push(&mut self, frame: &ElevationFrame) -> Option<[f64; 2]> {
        let [Some(r), Some(b)] = frame.ends else {
            self.window.clear();
            return None;
        };
        if r.clipped
            || b.clipped
            || r.degraded
            || b.degraded
            || (r.deg - b.deg).abs() > REST_AGREE_DEG
        {
            self.window.clear();
            return None;
        }
        self.window.push_back((frame.t_us, [r.deg, b.deg]));
        let newest = frame.t_us;
        while self
            .window
            .front()
            .is_some_and(|(t, _)| newest - t > REST_WINDOW_US)
        {
            self.window.pop_front();
        }
        // Drop the head while the window is not still: wandering starts a new window.
        let spans = self
            .window
            .front()
            .is_some_and(|(t, _)| newest - t >= REST_WINDOW_US - 50_000);
        let range = |i: usize| {
            let (lo, hi) = self
                .window
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (_, e)| {
                    (lo.min(e[i]), hi.max(e[i]))
                });
            hi - lo
        };
        if range(0) > REST_TOLERANCE_DEG || range(1) > REST_TOLERANCE_DEG {
            let keep = *self.window.back()?;
            self.window.clear();
            self.window.push_back(keep);
            return None;
        }
        if !spans {
            return None;
        }
        let n = self.window.len() as f64;
        let mean = |i: usize| self.window.iter().map(|(_, e)| e[i]).sum::<f64>() / n;
        Some([mean(0), mean(1)])
    }
}

impl Default for NeutralCapture {
    fn default() -> Self {
        NeutralCapture::new()
    }
}

/// Outcome of the front-tip check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrontTip {
    /// The tip has not moved far enough yet.
    Pending,
    /// Raising the red tip raised the elevation: the orientation is right.
    Confirmed,
    /// Raising the red tip lowered the elevation: the stick is reversed
    /// ("Turn the stick around: red tip forward"), and it never reaches `Ready`.
    Reversed,
}

/// After the neutral capture the player raises the red tip briefly; a
/// positive change confirms the orientation.
#[derive(Debug, Clone)]
pub struct FrontTipCheck {
    neutral: [f64; 2],
    threshold_deg: f64,
}

impl FrontTipCheck {
    /// A check against `neutral` with the usual entry threshold.
    pub fn new(neutral: [f64; 2], threshold_deg: f64) -> Self {
        FrontTipCheck {
            neutral,
            threshold_deg,
        }
    }

    /// Feeds one frame.
    pub fn push(&self, frame: &ElevationFrame) -> FrontTip {
        let [Some(r), Some(b)] = frame.ends else {
            return FrontTip::Pending;
        };
        let change = ((r.deg - self.neutral[0]) + (b.deg - self.neutral[1])) / 2.0;
        if change >= self.threshold_deg {
            FrontTip::Confirmed
        } else if change <= -self.threshold_deg {
            FrontTip::Reversed
        } else {
            FrontTip::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use shirotaru_fusion::tracker::EndElevation;

    use super::*;

    fn frame(t_ms: i64, r: f64, b: f64) -> ElevationFrame {
        let e = |deg| {
            Some(EndElevation {
                deg,
                clipped: false,
                degraded: false,
            })
        };
        ElevationFrame {
            t_us: t_ms * 1000,
            ends: [e(r), e(b)],
        }
    }

    #[test]
    fn a_still_half_second_gives_the_mean_of_each_end() {
        let mut c = NeutralCapture::new();
        let mut got = None;
        for k in 0..=12 {
            let wobble = if k % 2 == 0 { 0.2 } else { -0.2 };
            got = got.or(c.push(&frame(k * 50, 12.0 + wobble, 11.0 - wobble)));
        }
        let [r, b] = got.expect("captured");
        assert!((r - 12.0).abs() < 0.2 && (b - 11.0).abs() < 0.2, "{r} {b}");
    }

    #[test]
    fn motion_restarts_the_window() {
        let mut c = NeutralCapture::new();
        let mut captured_at = None;
        for k in 0..40 {
            let t = k * 50;
            // Moving for the first second, then still.
            let e = if t < 1000 { (t as f64) * 0.02 } else { 20.0 };
            if c.push(&frame(t, e, e)).is_some() && captured_at.is_none() {
                captured_at = Some(t);
            }
        }
        let at = captured_at.expect("captured after the stick rested");
        assert!(at >= 1450, "needs half a second of rest: {at}");
        c.reset();
        assert!(c.push(&frame(5000, 0.0, 0.0)).is_none());
    }

    #[test]
    fn bad_frames_restart_the_window() {
        let mut c = NeutralCapture::new();
        for k in 0..8 {
            assert!(c.push(&frame(k * 50, 0.0, 0.0)).is_none());
        }
        assert!(
            c.push(&ElevationFrame {
                t_us: 400_000,
                ends: [None, None]
            })
            .is_none()
        );
        let mut clipped = frame(450, 0.0, 0.0);
        clipped.ends[0] = Some(EndElevation {
            deg: 0.0,
            clipped: true,
            degraded: false,
        });
        assert!(c.push(&clipped).is_none());
        let mut degraded = frame(500, 0.0, 0.0);
        degraded.ends[1] = Some(EndElevation {
            deg: 0.0,
            clipped: false,
            degraded: true,
        });
        assert!(c.push(&degraded).is_none());
        assert!(c.push(&frame(550, 0.0, 9.0)).is_none(), "the ends disagree");
        // Still too early after the restarts.
        assert!(c.push(&frame(600, 0.0, 0.0)).is_none());
        let mut ok = None;
        for k in 13..30 {
            ok = ok.or(c.push(&frame(k * 50, 0.0, 0.0)));
        }
        assert_eq!(ok, Some([0.0, 0.0]));
    }

    #[test]
    fn raising_the_red_tip_confirms_the_orientation() {
        let check = FrontTipCheck::new([2.0, 1.0], 10.0);
        assert_eq!(check.push(&frame(0, 3.0, 2.0)), FrontTip::Pending);
        assert_eq!(check.push(&frame(0, 14.0, 13.0)), FrontTip::Confirmed);
        assert_eq!(check.push(&frame(0, -9.0, -10.0)), FrontTip::Reversed);
        assert_eq!(
            check.push(&ElevationFrame {
                t_us: 0,
                ends: [None, None]
            }),
            FrontTip::Pending
        );
        let _ = NeutralCapture::default();
    }
}
