//! Judges one round from input events: symbol order, wrong symbols and the
//! pace of every segment (game.md §2.3).
//!
//! The judge sees only [`InputEvent`]s and their sample times, so identical
//! sequences give identical outcomes whatever the input source, stream
//! profile, arrival jitter or frame rate. Touch input uses the same events:
//! a tap is a `Select` and a `Confirm` at the touch time, with no `Leave`.

use thiserror::Error;

use crate::pace::{PaceTolerance, PaceVerdict, pace_ratio};
use crate::rounds::Symbol;
use crate::selector::InputEvent;

/// Why the opponent withdrew.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaceHint {
    /// The segment was slower than allowed.
    TooSlow,
    /// The segment was faster than allowed.
    TooFast,
}

/// What happened in the round.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JudgeEvent {
    /// A segment completed inside the tolerance (for the HUD pace marker).
    SegmentJudged {
        /// Segment index, 0-based.
        segment: usize,
        /// Player duration over reference duration.
        ratio: f64,
    },
    /// A symbol was confirmed in order.
    Accepted {
        /// Position in the sequence, 0-based.
        index: usize,
        /// The symbol.
        symbol: Symbol,
    },
    /// A confirmed symbol that is not the expected one: try again.
    WrongSymbol {
        /// What the round expects now.
        expected: Symbol,
        /// What was confirmed.
        got: Symbol,
    },
    /// Every symbol was confirmed in order and in time.
    Won,
    /// The first segment outside the tolerance: the opponent pulls out.
    Withdrawn {
        /// Segment index, 0-based.
        segment: usize,
        /// Too slow or too fast.
        hint: PaceHint,
        /// The measured ratio.
        ratio: f64,
    },
}

/// A round that cannot be judged.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum JudgeError {
    /// There are no symbols.
    #[error("a round needs at least one symbol")]
    NoSymbols,
    /// There must be one reference duration per segment.
    #[error("{segments} symbols need {expected} reference durations, got {got}")]
    TargetCount {
        /// Symbols of the round.
        segments: usize,
        /// Durations needed.
        expected: usize,
        /// Durations given.
        got: usize,
    },
    /// A reference duration is zero or negative.
    #[error("reference duration {0} is not positive")]
    NonPositiveTarget(usize),
}

/// Round progress and pace judging.
#[derive(Debug, Clone)]
pub struct RoundJudge {
    symbols: Vec<Symbol>,
    targets_us: Vec<f64>,
    tolerance: PaceTolerance,
    confirmed: usize,
    leave_t: Option<i64>,
    depart_t: Option<i64>,
    last_confirm_t: Option<i64>,
    segment_judged: bool,
    finished: bool,
}

impl RoundJudge {
    /// A judge for `symbols` with one reference duration (µs) per judged
    /// segment, `symbols.len() − 1` of them for a sequence and none for a
    /// single symbol.
    pub fn new(
        symbols: &[Symbol],
        targets_us: &[f64],
        tolerance: PaceTolerance,
    ) -> Result<Self, JudgeError> {
        if symbols.is_empty() {
            return Err(JudgeError::NoSymbols);
        }
        let expected = symbols.len() - 1;
        if targets_us.len() != expected && !(targets_us.is_empty() && symbols.len() == 1) {
            return Err(JudgeError::TargetCount {
                segments: symbols.len(),
                expected,
                got: targets_us.len(),
            });
        }
        if let Some(i) = targets_us.iter().position(|t| !t.is_finite() || *t <= 0.0) {
            return Err(JudgeError::NonPositiveTarget(i));
        }
        Ok(RoundJudge {
            symbols: symbols.to_vec(),
            targets_us: targets_us.to_vec(),
            tolerance,
            confirmed: 0,
            leave_t: None,
            depart_t: None,
            last_confirm_t: None,
            segment_judged: false,
            finished: false,
        })
    }

    /// Symbols confirmed so far.
    pub fn confirmed(&self) -> usize {
        self.confirmed
    }

    /// The symbol the round waits for, `None` once finished.
    pub fn expected(&self) -> Option<Symbol> {
        if self.finished {
            None
        } else {
            self.symbols.get(self.confirmed).copied()
        }
    }

    /// The round ended, won or withdrawn.
    pub fn is_finished(&self) -> bool {
        self.finished
    }

    /// Changes the pace tolerance (assist), between rounds.
    pub fn set_tolerance(&mut self, tolerance: PaceTolerance) {
        self.tolerance = tolerance;
    }

    /// Starts over, as after a pause or a retry.
    pub fn reset(&mut self) {
        self.confirmed = 0;
        self.leave_t = None;
        self.depart_t = None;
        self.last_confirm_t = None;
        self.segment_judged = false;
        self.finished = false;
    }

    /// Judges the segment that ends at `entry_t`. Returns the events caused.
    fn judge_segment(&mut self, entry_t: i64) -> Vec<JudgeEvent> {
        self.segment_judged = true;
        let segment = self.confirmed - 1;
        // The movement starts at the departure from the resting elevation or
        // at the band exit, whichever came first; a bare tap has neither.
        let start = match (self.depart_t, self.leave_t) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b).or(self.last_confirm_t),
        };
        let Some(start) = start else {
            return Vec::new();
        };
        let Some(ratio) = pace_ratio((entry_t - start) as f64, self.targets_us[segment]) else {
            return Vec::new();
        };
        match self.tolerance.verdict(ratio) {
            PaceVerdict::Within => vec![JudgeEvent::SegmentJudged { segment, ratio }],
            verdict => {
                self.finished = true;
                let hint = if verdict == PaceVerdict::TooFast {
                    PaceHint::TooFast
                } else {
                    PaceHint::TooSlow
                };
                vec![JudgeEvent::Withdrawn {
                    segment,
                    hint,
                    ratio,
                }]
            }
        }
    }

    /// Feeds one input event.
    pub fn on_event(&mut self, ev: &InputEvent) -> Vec<JudgeEvent> {
        if self.finished {
            return Vec::new();
        }
        match *ev {
            InputEvent::Leave { symbol, t_us } => {
                if self.confirmed >= 1
                    && self.leave_t.is_none()
                    && symbol == self.symbols[self.confirmed - 1]
                {
                    self.leave_t = Some(t_us);
                }
                Vec::new()
            }
            InputEvent::Depart { symbol, t_us } => {
                if self.confirmed >= 1
                    && self.depart_t.is_none()
                    && symbol == self.symbols[self.confirmed - 1]
                {
                    self.depart_t = Some(t_us);
                }
                Vec::new()
            }
            InputEvent::Select { symbol, t_us } => {
                if self.confirmed >= 1
                    && !self.segment_judged
                    && symbol == self.symbols[self.confirmed]
                {
                    return self.judge_segment(t_us);
                }
                Vec::new()
            }
            InputEvent::Confirm { symbol, t_us } => {
                let expected = self.symbols[self.confirmed];
                if symbol != expected {
                    return vec![JudgeEvent::WrongSymbol {
                        expected,
                        got: symbol,
                    }];
                }
                let mut events = Vec::new();
                if self.confirmed >= 1 && !self.segment_judged {
                    // A confirmation with no preceding entry (a bare tap).
                    events = self.judge_segment(t_us);
                    if self.finished {
                        return events;
                    }
                }
                let index = self.confirmed;
                self.confirmed += 1;
                self.last_confirm_t = Some(t_us);
                self.leave_t = None;
                self.depart_t = None;
                self.segment_judged = false;
                events.push(JudgeEvent::Accepted { index, symbol });
                if self.confirmed == self.symbols.len() {
                    self.finished = true;
                    events.push(JudgeEvent::Won);
                }
                events
            }
            InputEvent::GateClosed { .. } => {
                self.reset();
                Vec::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn select(symbol: Symbol, t_ms: i64) -> InputEvent {
        InputEvent::Select {
            symbol,
            t_us: t_ms * 1000,
        }
    }
    fn leave(symbol: Symbol, t_ms: i64) -> InputEvent {
        InputEvent::Leave {
            symbol,
            t_us: t_ms * 1000,
        }
    }
    fn confirm(symbol: Symbol, t_ms: i64) -> InputEvent {
        InputEvent::Confirm {
            symbol,
            t_us: t_ms * 1000,
        }
    }

    fn feed(j: &mut RoundJudge, evs: &[InputEvent]) -> Vec<JudgeEvent> {
        evs.iter().flat_map(|e| j.on_event(e)).collect()
    }

    /// Two symbols with a 1 s reference segment.
    fn r04() -> RoundJudge {
        RoundJudge::new(
            &[Symbol::Bar, Symbol::Circle],
            &[1_000_000.0],
            PaceTolerance::default(),
        )
        .unwrap()
    }

    #[test]
    fn a_two_symbol_round_is_won_in_time() {
        let mut j = r04();
        assert_eq!(j.expected(), Some(Symbol::Bar));
        let ev = feed(
            &mut j,
            &[
                select(Symbol::Bar, 100),
                confirm(Symbol::Bar, 500),
                leave(Symbol::Bar, 800),
                select(Symbol::Diamond, 1000),
                leave(Symbol::Diamond, 1600),
                select(Symbol::Circle, 1600),
                confirm(Symbol::Circle, 2000),
            ],
        );
        assert_eq!(
            ev,
            vec![
                JudgeEvent::Accepted {
                    index: 0,
                    symbol: Symbol::Bar
                },
                JudgeEvent::SegmentJudged {
                    segment: 0,
                    ratio: 0.8
                },
                JudgeEvent::Accepted {
                    index: 1,
                    symbol: Symbol::Circle
                },
                JudgeEvent::Won,
            ]
        );
        assert!(j.is_finished() && j.expected().is_none());
        assert!(
            j.on_event(&select(Symbol::Bar, 5000)).is_empty(),
            "nothing after the end"
        );
    }

    #[test]
    fn a_slow_segment_withdraws_the_opponent() {
        let mut j = r04();
        let ev = feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 500),
                leave(Symbol::Bar, 600),
                select(Symbol::Circle, 2600),
            ],
        );
        assert_eq!(ev.len(), 2);
        match ev[1] {
            JudgeEvent::Withdrawn {
                segment: 0,
                hint: PaceHint::TooSlow,
                ratio,
            } => assert!((ratio - 2.0).abs() < 1e-9),
            other => panic!("{other:?}"),
        }
        assert!(j.is_finished());
        assert!(j.on_event(&confirm(Symbol::Circle, 2900)).is_empty());
    }

    #[test]
    fn a_fast_segment_withdraws_too() {
        let mut j = r04();
        let ev = feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 500),
                leave(Symbol::Bar, 520),
                select(Symbol::Circle, 1050),
            ],
        );
        assert!(
            matches!(
                ev[1],
                JudgeEvent::Withdrawn {
                    hint: PaceHint::TooFast,
                    ..
                }
            ),
            "{ev:?}"
        );
        // The pace tolerance can be widened by assist.
        let mut j = r04();
        j.set_tolerance(PaceTolerance::for_assist(1.0));
        let ev = feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 500),
                leave(Symbol::Bar, 520),
                select(Symbol::Circle, 1050),
            ],
        );
        assert!(
            matches!(ev[1], JudgeEvent::SegmentJudged { .. }),
            "0.53 is within the widened 0.5: {ev:?}"
        );
    }

    #[test]
    fn identical_sample_times_give_identical_outcomes_regardless_of_confirmation_delay() {
        let run = |confirm_ms: i64| {
            let mut j = r04();
            feed(
                &mut j,
                &[
                    confirm(Symbol::Bar, 500),
                    leave(Symbol::Bar, 700),
                    select(Symbol::Circle, 1700),
                    confirm(Symbol::Circle, confirm_ms),
                ],
            )
        };
        let a = run(2100);
        let b = run(9000);
        assert_eq!(
            a[..2],
            b[..2],
            "pace depends on entry time, not on when the hold ended"
        );
        assert!(matches!(
            a[1],
            JudgeEvent::Accepted { .. } | JudgeEvent::SegmentJudged { .. }
        ));
    }

    #[test]
    fn wrong_symbols_keep_the_round_going() {
        let mut j = r04();
        let ev = feed(&mut j, &[confirm(Symbol::Circle, 300)]);
        assert_eq!(
            ev,
            vec![JudgeEvent::WrongSymbol {
                expected: Symbol::Bar,
                got: Symbol::Circle
            }]
        );
        assert_eq!(j.confirmed(), 0);
        feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 600),
                leave(Symbol::Bar, 700),
                select(Symbol::Circle, 1700),
            ],
        );
        let ev = feed(&mut j, &[confirm(Symbol::Bar, 1900)]);
        assert_eq!(
            ev,
            vec![JudgeEvent::WrongSymbol {
                expected: Symbol::Circle,
                got: Symbol::Bar
            }]
        );
        let ev = feed(&mut j, &[confirm(Symbol::Circle, 2300)]);
        assert!(ev.contains(&JudgeEvent::Won));
    }

    #[test]
    fn passing_through_a_band_is_not_a_segment_end() {
        // Bar -> Circle passes Diamond; only entering Circle ends the segment.
        let mut j = r04();
        let ev = feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 500),
                leave(Symbol::Bar, 600),
                select(Symbol::Diamond, 600),
                leave(Symbol::Diamond, 1400),
                select(Symbol::Circle, 1400),
            ],
        );
        assert_eq!(ev.len(), 2);
        assert!(
            matches!(ev[1], JudgeEvent::SegmentJudged { segment: 0, ratio } if (ratio - 0.8).abs() < 1e-9)
        );
        // Re-entering the band later does not judge the segment again.
        assert!(
            feed(
                &mut j,
                &[leave(Symbol::Circle, 1200), select(Symbol::Circle, 9000)]
            )
            .is_empty()
        );
    }

    #[test]
    fn touch_taps_use_the_previous_confirmation_as_the_start() {
        let mut j = r04();
        let ev = feed(
            &mut j,
            &[
                select(Symbol::Bar, 1000),
                confirm(Symbol::Bar, 1000),
                select(Symbol::Circle, 2200),
                confirm(Symbol::Circle, 2200),
            ],
        );
        assert_eq!(ev.len(), 4);
        assert!(
            matches!(ev[1], JudgeEvent::SegmentJudged { ratio, .. } if (ratio - 1.2).abs() < 1e-9)
        );
        assert!(ev.contains(&JudgeEvent::Won));
        // A bare confirm (no select) is judged at its own time.
        let mut j = r04();
        let ev = feed(
            &mut j,
            &[confirm(Symbol::Bar, 0), confirm(Symbol::Circle, 5000)],
        );
        assert!(
            matches!(
                ev[1],
                JudgeEvent::Withdrawn {
                    hint: PaceHint::TooSlow,
                    ..
                }
            ),
            "{ev:?}"
        );
    }

    #[test]
    fn single_symbol_rounds_have_no_pace() {
        let mut j = RoundJudge::new(&[Symbol::Diamond], &[], PaceTolerance::default()).unwrap();
        let ev = feed(
            &mut j,
            &[select(Symbol::Diamond, 100), confirm(Symbol::Diamond, 500)],
        );
        assert_eq!(
            ev,
            vec![
                JudgeEvent::Accepted {
                    index: 0,
                    symbol: Symbol::Diamond
                },
                JudgeEvent::Won
            ]
        );
    }

    #[test]
    fn a_three_symbol_round_judges_each_segment() {
        let mut j = RoundJudge::new(
            &[Symbol::Diamond, Symbol::Bar, Symbol::Circle],
            &[1_000_000.0, 2_000_000.0],
            PaceTolerance::default(),
        )
        .unwrap();
        let ev = feed(
            &mut j,
            &[
                confirm(Symbol::Diamond, 0),
                leave(Symbol::Diamond, 100),
                select(Symbol::Bar, 1100),
                confirm(Symbol::Bar, 1500),
                leave(Symbol::Bar, 1600),
                select(Symbol::Circle, 4600), // 3.0 s against 2.0 s: ratio 1.5 is still fine
                confirm(Symbol::Circle, 5000),
            ],
        );
        assert!(matches!(
            ev[1],
            JudgeEvent::SegmentJudged { segment: 0, .. }
        ));
        assert!(
            matches!(ev[3], JudgeEvent::SegmentJudged { segment: 1, ratio } if (ratio - 1.5).abs() < 1e-9)
        );
        assert!(ev.contains(&JudgeEvent::Won));
    }

    #[test]
    fn a_move_into_diamond_is_measured_from_the_departure_not_the_band_exit() {
        // Leaving Bar and entering Diamond happen at the same instant, so the
        // band exit alone would give a zero-length segment.
        let mut j = RoundJudge::new(
            &[Symbol::Bar, Symbol::Diamond],
            &[400_000.0],
            PaceTolerance::default(),
        )
        .unwrap();
        let depart = InputEvent::Depart {
            symbol: Symbol::Bar,
            t_us: 600_000,
        };
        let ev = feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 500),
                depart,
                InputEvent::Depart {
                    symbol: Symbol::Bar,
                    t_us: 650_000,
                },
                leave(Symbol::Bar, 900),
                select(Symbol::Diamond, 900),
            ],
        );
        assert!(
            matches!(ev[1], JudgeEvent::SegmentJudged { ratio, .. } if (ratio - 0.75).abs() < 1e-9),
            "{ev:?}"
        );
        // The earlier of departure and exit counts, whichever order they arrive in.
        let mut j = RoundJudge::new(
            &[Symbol::Bar, Symbol::Circle],
            &[1_000_000.0],
            PaceTolerance::default(),
        )
        .unwrap();
        let ev = feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 500),
                leave(Symbol::Bar, 700),
                depart,
                select(Symbol::Circle, 1500),
            ],
        );
        assert!(
            matches!(ev[1], JudgeEvent::SegmentJudged { ratio, .. } if (ratio - 0.9).abs() < 1e-9),
            "{ev:?}"
        );
        // A departure of a different band, or before any confirmation, is ignored.
        let mut j = r04();
        assert!(
            feed(
                &mut j,
                &[InputEvent::Depart {
                    symbol: Symbol::Bar,
                    t_us: 1
                }]
            )
            .is_empty()
        );
        feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 500),
                InputEvent::Depart {
                    symbol: Symbol::Circle,
                    t_us: 600_000,
                },
                leave(Symbol::Bar, 800),
            ],
        );
        let ev = feed(&mut j, &[select(Symbol::Circle, 1800)]);
        assert!(
            matches!(ev[0], JudgeEvent::SegmentJudged { ratio, .. } if (ratio - 1.0).abs() < 1e-9),
            "{ev:?}"
        );
    }
    #[test]
    fn gate_closure_restarts_the_round() {
        let mut j = r04();
        feed(&mut j, &[confirm(Symbol::Bar, 500)]);
        assert_eq!(j.confirmed(), 1);
        j.on_event(&InputEvent::GateClosed {
            reason: crate::selector::GateReason::Stale,
            t_us: 600_000,
        });
        assert_eq!(j.confirmed(), 0);
        assert_eq!(j.expected(), Some(Symbol::Bar));
        // A withdrawn round can be reset for a retry.
        feed(
            &mut j,
            &[
                confirm(Symbol::Bar, 0),
                leave(Symbol::Bar, 10),
                select(Symbol::Circle, 20),
            ],
        );
        assert!(j.is_finished());
        j.reset();
        assert!(!j.is_finished() && j.confirmed() == 0);
    }

    #[test]
    fn invalid_rounds_are_rejected() {
        let p = PaceTolerance::default();
        assert_eq!(
            RoundJudge::new(&[], &[], p).unwrap_err(),
            JudgeError::NoSymbols
        );
        assert!(matches!(
            RoundJudge::new(&[Symbol::Bar, Symbol::Circle], &[], p).unwrap_err(),
            JudgeError::TargetCount {
                segments: 2,
                expected: 1,
                got: 0
            }
        ));
        assert!(matches!(
            RoundJudge::new(&[Symbol::Bar], &[1.0], p).unwrap_err(),
            JudgeError::TargetCount { .. }
        ));
        assert_eq!(
            RoundJudge::new(&[Symbol::Bar, Symbol::Circle], &[0.0], p).unwrap_err(),
            JudgeError::NonPositiveTarget(0)
        );
        assert_eq!(
            RoundJudge::new(&[Symbol::Bar, Symbol::Circle], &[f64::NAN], p).unwrap_err(),
            JudgeError::NonPositiveTarget(0)
        );
        assert!(JudgeError::NoSymbols.to_string().contains("symbol"));
    }
}
