//! The pace rule (game.md §2.3) and the assist level (§2.1).

use serde::{Deserialize, Serialize};

/// Starting tolerance: up to 1.5× slower or faster.
pub const DEFAULT_MIN_RATIO: f64 = 0.67;
/// Starting upper bound of the pace ratio.
pub const DEFAULT_MAX_RATIO: f64 = 1.5;
/// Widest lower bound assist may reach (matches the training app's 0.5–2×).
pub const ASSIST_MIN_RATIO: f64 = 0.5;
/// Widest upper bound assist may reach.
pub const ASSIST_MAX_RATIO: f64 = 2.0;

/// Accepted range of `player duration / reference duration`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PaceTolerance {
    /// Smallest passing ratio (faster than this withdraws).
    pub min: f64,
    /// Largest passing ratio (slower than this withdraws).
    pub max: f64,
}

impl Default for PaceTolerance {
    fn default() -> Self {
        PaceTolerance {
            min: DEFAULT_MIN_RATIO,
            max: DEFAULT_MAX_RATIO,
        }
    }
}

impl PaceTolerance {
    /// The tolerance at an assist level in `0..=1`: the starting range at 0,
    /// widening linearly to 0.5–2.0 at 1. It never leaves those bounds.
    pub fn for_assist(level: f64) -> Self {
        let l = if level.is_finite() {
            level.clamp(0.0, 1.0)
        } else {
            0.0
        };
        PaceTolerance {
            min: DEFAULT_MIN_RATIO + (ASSIST_MIN_RATIO - DEFAULT_MIN_RATIO) * l,
            max: DEFAULT_MAX_RATIO + (ASSIST_MAX_RATIO - DEFAULT_MAX_RATIO) * l,
        }
    }

    /// Judges a ratio.
    pub fn verdict(&self, ratio: f64) -> PaceVerdict {
        if !ratio.is_finite() || ratio > self.max {
            PaceVerdict::TooSlow
        } else if ratio < self.min {
            PaceVerdict::TooFast
        } else {
            PaceVerdict::Within
        }
    }
}

/// Result for one judged segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaceVerdict {
    /// Inside the tolerance.
    Within,
    /// Slower than allowed ("too slow").
    TooSlow,
    /// Faster than allowed ("too fast").
    TooFast,
}

/// `player / reference`; `None` for a non-positive reference.
pub fn pace_ratio(player_us: f64, reference_us: f64) -> Option<f64> {
    (reference_us > 0.0 && player_us.is_finite()).then(|| player_us / reference_us)
}

/// Ticks per second of the compiled pack.
pub const TICKS_PER_SECOND: u32 = 60;

/// Ticks to microseconds.
pub fn ticks_to_us(ticks: u32) -> f64 {
    f64::from(ticks) * 1e6 / f64::from(TICKS_PER_SECOND)
}

/// Seconds to the nearest tick.
pub fn seconds_to_ticks(s: f64) -> u32 {
    (s * f64::from(TICKS_PER_SECOND))
        .round()
        .clamp(0.0, f64::from(u32::MAX)) as u32
}

/// Adaptive assist (game.md §2.1): grows with recent retries and
/// withdrawals, resets on a clean clear. The step sizes are provisional until
/// the Milestone 3 assist bounds are published.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Assist {
    level: f64,
}

/// Assist added per retry or withdrawal.
pub const ASSIST_STEP: f64 = 0.25;

impl Assist {
    /// Starts with no assist.
    pub fn new() -> Self {
        Assist::default()
    }

    /// Current level in `0..=1`.
    pub fn level(&self) -> f64 {
        self.level
    }

    /// The round was retried.
    pub fn on_retry(&mut self) {
        self.level = (self.level + ASSIST_STEP).min(1.0);
    }

    /// The round ended `Withdrawn`.
    pub fn on_withdrawal(&mut self) {
        self.level = (self.level + ASSIST_STEP).min(1.0);
    }

    /// The round was cleared without a retry or withdrawal.
    pub fn on_clean_clear(&mut self) {
        self.level = 0.0;
    }

    /// The tolerance at the current level.
    pub fn tolerance(&self) -> PaceTolerance {
        PaceTolerance::for_assist(self.level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_starting_tolerance_is_067_to_15() {
        let t = PaceTolerance::default();
        assert_eq!((t.min, t.max), (0.67, 1.5));
        assert_eq!(t.verdict(1.0), PaceVerdict::Within);
        assert_eq!(t.verdict(0.67), PaceVerdict::Within);
        assert_eq!(t.verdict(1.5), PaceVerdict::Within);
        assert_eq!(t.verdict(1.51), PaceVerdict::TooSlow);
        assert_eq!(t.verdict(0.66), PaceVerdict::TooFast);
        assert_eq!(t.verdict(f64::NAN), PaceVerdict::TooSlow);
        assert_eq!(t.verdict(f64::INFINITY), PaceVerdict::TooSlow);
    }

    #[test]
    fn assist_widens_within_the_published_bounds() {
        assert_eq!(PaceTolerance::for_assist(0.0), PaceTolerance::default());
        let full = PaceTolerance::for_assist(1.0);
        assert_eq!((full.min, full.max), (0.5, 2.0));
        let half = PaceTolerance::for_assist(0.5);
        assert!(half.min < 0.67 && half.min > 0.5 && half.max > 1.5 && half.max < 2.0);
        assert_eq!(PaceTolerance::for_assist(7.0), full);
        assert_eq!(PaceTolerance::for_assist(-3.0), PaceTolerance::default());
        assert_eq!(
            PaceTolerance::for_assist(f64::NAN),
            PaceTolerance::default()
        );
        assert_eq!(full.verdict(1.9), PaceVerdict::Within);
        assert_eq!(full.verdict(2.1), PaceVerdict::TooSlow);
    }

    #[test]
    fn ratios_and_ticks() {
        assert_eq!(pace_ratio(1_500_000.0, 1_000_000.0), Some(1.5));
        assert_eq!(pace_ratio(1.0, 0.0), None);
        assert_eq!(pace_ratio(f64::NAN, 5.0), None);
        assert_eq!(seconds_to_ticks(1.0), 60);
        assert_eq!(seconds_to_ticks(0.0084), 1);
        assert_eq!(seconds_to_ticks(-2.0), 0);
        assert_eq!(seconds_to_ticks(1e12), u32::MAX);
        assert!((ticks_to_us(30) - 500_000.0).abs() < 1e-9);
    }

    #[test]
    fn assist_adapts_and_resets() {
        let mut a = Assist::new();
        assert_eq!(a.level(), 0.0);
        a.on_retry();
        a.on_withdrawal();
        assert_eq!(a.level(), 0.5);
        assert!(a.tolerance().max > 1.5);
        for _ in 0..10 {
            a.on_withdrawal();
        }
        assert_eq!(a.level(), 1.0);
        a.on_clean_clear();
        assert_eq!(a.level(), 0.0);
        assert_eq!(a.tolerance(), PaceTolerance::default());
    }
}
