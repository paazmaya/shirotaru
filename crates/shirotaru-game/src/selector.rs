//! The elevation selector with hysteresis and the confirmation hold
//! (game.md §2.2).
//!
//! The selector reads the elevation of the red tip relative to the neutral
//! reference, as the mean of both ends. It reports band *entries* and
//! *exits* with the interpolated sample time at which the threshold was
//! crossed, so BLE batching and arrival jitter never change a pace result.

use shirotaru_fusion::tracker::ElevationFrame;

use crate::rounds::Symbol;

/// Thresholds of the selector. The values are starting points to be tuned
/// in the Milestone 1 playtest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelectorConfig {
    /// Entry threshold of `Circle` and `Bar`, degrees from neutral.
    pub enter_deg: f64,
    /// Release back to `Diamond`: inside this band, degrees.
    pub release_deg: f64,
    /// Largest disagreement of the two ends, degrees.
    pub agree_deg: f64,
    /// Time a selection must be held to be confirmed, milliseconds.
    pub hold_ms: u32,
    /// How far the stick must move from its confirmed resting elevation for
    /// the movement to count as started, degrees. A move into or out of
    /// Diamond leaves one band at the very threshold at which it enters the
    /// next, so the band exit alone would give such segments no length.
    pub depart_deg: f64,
}

impl Default for SelectorConfig {
    fn default() -> Self {
        SelectorConfig {
            enter_deg: 10.0,
            release_deg: 5.0,
            agree_deg: 5.0,
            hold_ms: 400,
            depart_deg: 2.0,
        }
    }
}

/// Why the input gate is closed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GateReason {
    /// One end has no data at this instant.
    Missing,
    /// A channel was at full scale.
    Clipped,
    /// The follower's clock sync is degraded (`paired`).
    SyncDegraded,
    /// The two ends disagree by more than the limit.
    Disagree {
        /// Measured disagreement, degrees.
        spread_deg: f64,
    },
    /// Fresh samples stopped arriving (reported by the freshness monitor).
    Stale,
}

/// What the input source tells the round (game.md §4 boundary table).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputEvent {
    /// The selector entered the band of `symbol` at `t_us`.
    Select {
        /// Entered band.
        symbol: Symbol,
        /// Sample time of the crossing.
        t_us: i64,
    },
    /// The selector left the band of `symbol`.
    Leave {
        /// Band left.
        symbol: Symbol,
        /// Sample time of the crossing.
        t_us: i64,
    },
    /// The selection was held for the hold duration.
    Confirm {
        /// Confirmed band.
        symbol: Symbol,
        /// Entry time plus the hold duration.
        t_us: i64,
    },
    /// After a confirmation the stick moved depart_deg away from where it
    /// rested: the movement towards the next symbol has started.
    Depart {
        /// The confirmed band the stick departs from.
        symbol: Symbol,
        /// Sample time of the crossing.
        t_us: i64,
    },
    /// The gate closed: no input until re-armed.
    GateClosed {
        /// Why.
        reason: GateReason,
        /// Frame time.
        t_us: i64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    /// Not armed: frames are ignored.
    Idle,
    /// Armed: the next valid frame sets the starting band silently.
    Waiting,
    /// Tracking.
    Live(Symbol),
}

/// Band classifier with hysteresis.
#[derive(Debug, Clone)]
pub struct Selector {
    cfg: SelectorConfig,
    neutral: [f64; 2],
    state: State,
    prev: Option<(i64, f64)>,
}

fn crossing_time(t0: i64, m0: f64, t1: i64, m1: f64, threshold: f64) -> i64 {
    if (m1 - m0).abs() < 1e-12 {
        return t1;
    }
    let u = ((threshold - m0) / (m1 - m0)).clamp(0.0, 1.0);
    t0 + ((t1 - t0) as f64 * u).round() as i64
}

impl Selector {
    /// A disarmed selector with a zero neutral reference.
    pub fn new(cfg: SelectorConfig) -> Self {
        Selector {
            cfg,
            neutral: [0.0; 2],
            state: State::Idle,
            prev: None,
        }
    }

    /// The configuration.
    pub fn config(&self) -> &SelectorConfig {
        &self.cfg
    }

    /// Sets the neutral elevation of each end and disarms.
    pub fn set_neutral(&mut self, neutral: [f64; 2]) {
        self.neutral = neutral;
        self.state = State::Idle;
        self.prev = None;
    }

    /// The neutral reference.
    pub fn neutral(&self) -> [f64; 2] {
        self.neutral
    }

    /// Arms the selector. The next valid frame fixes the starting band
    /// without an entry: resting at neutral never selects `Diamond`.
    pub fn arm(&mut self) {
        self.state = State::Waiting;
        self.prev = None;
    }

    /// Whether the selector is tracking or waiting for its first frame.
    pub fn is_armed(&self) -> bool {
        self.state != State::Idle
    }

    /// The band the selector is in, when tracking.
    pub fn band(&self) -> Option<Symbol> {
        match self.state {
            State::Live(b) => Some(b),
            _ => None,
        }
    }

    /// Time and relative mean elevation of the latest valid frame.
    pub fn last_sample(&self) -> Option<(i64, f64)> {
        self.prev
    }

    /// Closes the gate from outside (stale data, pause, interruption).
    pub fn close(&mut self, reason: GateReason, t_us: i64) -> Option<InputEvent> {
        if self.state == State::Idle {
            return None;
        }
        self.state = State::Idle;
        self.prev = None;
        Some(InputEvent::GateClosed { reason, t_us })
    }

    /// Feeds one aligned frame and returns the entries and exits it caused.
    pub fn push(&mut self, frame: &ElevationFrame) -> Vec<InputEvent> {
        let m = match self.relative_mean(frame) {
            Ok(m) => m,
            Err(reason) => {
                return self.close(reason, frame.t_us).into_iter().collect();
            }
        };
        match self.state {
            State::Idle => Vec::new(),
            State::Waiting => {
                let start = if m >= self.cfg.enter_deg {
                    Symbol::Circle
                } else if m <= -self.cfg.enter_deg {
                    Symbol::Bar
                } else {
                    Symbol::Diamond
                };
                self.state = State::Live(start);
                self.prev = Some((frame.t_us, m));
                Vec::new()
            }
            State::Live(band) => self.advance(band, frame.t_us, m),
        }
    }

    fn relative_mean(&self, frame: &ElevationFrame) -> Result<f64, GateReason> {
        let [Some(r), Some(b)] = frame.ends else {
            return Err(GateReason::Missing);
        };
        if r.clipped || b.clipped {
            return Err(GateReason::Clipped);
        }
        if r.degraded || b.degraded {
            return Err(GateReason::SyncDegraded);
        }
        let (rr, br) = (r.deg - self.neutral[0], b.deg - self.neutral[1]);
        let spread = (rr - br).abs();
        if spread > self.cfg.agree_deg {
            return Err(GateReason::Disagree { spread_deg: spread });
        }
        Ok((rr + br) / 2.0)
    }

    fn advance(&mut self, mut band: Symbol, t: i64, m: f64) -> Vec<InputEvent> {
        let (tp, mp) = self.prev.unwrap_or((t, m));
        let (enter, release) = (self.cfg.enter_deg, self.cfg.release_deg);
        let mut events = Vec::new();
        let mut cursor = tp;
        loop {
            let (threshold, next) = match band {
                Symbol::Diamond if m >= enter => (enter, Symbol::Circle),
                Symbol::Diamond if m <= -enter => (-enter, Symbol::Bar),
                Symbol::Circle if m <= release => (release, Symbol::Diamond),
                Symbol::Bar if m >= -release => (-release, Symbol::Diamond),
                _ => break,
            };
            let at = crossing_time(tp, mp, t, m, threshold).clamp(cursor, t.max(cursor));
            events.push(InputEvent::Leave {
                symbol: band,
                t_us: at,
            });
            events.push(InputEvent::Select {
                symbol: next,
                t_us: at,
            });
            cursor = at;
            band = next;
        }
        self.state = State::Live(band);
        self.prev = Some((t, m));
        events
    }
}

/// Times a selection and confirms it after the hold duration.
#[derive(Debug, Clone)]
pub struct HoldTracker {
    hold_us: i64,
    current: Option<(Symbol, i64)>,
}

impl HoldTracker {
    /// A tracker confirming after `hold_ms`.
    pub fn new(hold_ms: u32) -> Self {
        HoldTracker {
            hold_us: i64::from(hold_ms) * 1000,
            current: None,
        }
    }

    /// Changes the hold duration (assist, settings).
    pub fn set_hold_ms(&mut self, hold_ms: u32) {
        self.hold_us = i64::from(hold_ms) * 1000;
    }

    /// Notes a selector event.
    pub fn on_event(&mut self, ev: &InputEvent) {
        match *ev {
            InputEvent::Select { symbol, t_us } => self.current = Some((symbol, t_us)),
            InputEvent::Leave { symbol, .. } => {
                if self.current.is_some_and(|(s, _)| s == symbol) {
                    self.current = None;
                }
            }
            InputEvent::Confirm { .. } | InputEvent::GateClosed { .. } => self.current = None,
            InputEvent::Depart { .. } => {}
        }
    }

    /// Confirms the current selection once it has been held long enough. At
    /// most one confirmation per entry: the selector must leave the band and
    /// enter again to confirm again.
    pub fn tick(&mut self, now_us: i64) -> Option<InputEvent> {
        let (symbol, entry) = self.current?;
        let due = entry + self.hold_us;
        if now_us >= due {
            self.current = None;
            Some(InputEvent::Confirm { symbol, t_us: due })
        } else {
            None
        }
    }

    /// Forgets any pending selection.
    pub fn reset(&mut self) {
        self.current = None;
    }
}

/// The stick input source: selector plus hold, one entry point for the live
/// path and the pack compiler, so reference takes are segmented with exactly
/// the rules used in play.
#[derive(Debug, Clone)]
pub struct StickInput {
    /// The band classifier.
    pub selector: Selector,
    hold: HoldTracker,
    /// The confirmed band and the elevation it rests at, until the stick departs.
    watch: Option<(Symbol, f64)>,
}

impl StickInput {
    /// A disarmed input source.
    pub fn new(cfg: SelectorConfig) -> Self {
        StickInput {
            hold: HoldTracker::new(cfg.hold_ms),
            selector: Selector::new(cfg),
            watch: None,
        }
    }

    /// Sets the neutral reference and disarms.
    pub fn set_neutral(&mut self, neutral: [f64; 2]) {
        self.selector.set_neutral(neutral);
        self.hold.reset();
    }

    /// Arms for a new round (`Ready`).
    pub fn arm(&mut self) {
        self.selector.arm();
        self.hold.reset();
    }

    /// Changes the hold duration.
    pub fn set_hold_ms(&mut self, ms: u32) {
        self.hold.set_hold_ms(ms);
    }

    /// Closes the gate from outside, for example when samples go stale.
    pub fn close(&mut self, reason: GateReason, t_us: i64) -> Option<InputEvent> {
        self.hold.reset();
        self.watch = None;
        self.selector.close(reason, t_us)
    }

    /// Feeds one frame; returns selector events, a confirmation when due and
    /// the departure from a confirmed resting elevation.
    pub fn push(&mut self, frame: &ElevationFrame) -> Vec<InputEvent> {
        let before = self.selector.last_sample();
        let mut events = self.selector.push(frame);
        for ev in &events {
            self.hold.on_event(ev);
            if matches!(ev, InputEvent::GateClosed { .. }) {
                self.watch = None;
            }
        }
        let after = self.selector.last_sample();
        if let (Some((symbol, rest)), Some((t, m))) = (self.watch, after) {
            let dep = self.selector.config().depart_deg;
            if (m - rest).abs() >= dep {
                let (t0, m0) = before.unwrap_or((t, m));
                let threshold = rest + dep * (m - rest).signum();
                events.push(InputEvent::Depart {
                    symbol,
                    t_us: crossing_time(t0, m0, t, m, threshold).clamp(t0.min(t), t),
                });
                self.watch = None;
            }
        }
        if self.selector.is_armed()
            && let Some(confirm) = self.hold.tick(frame.t_us)
        {
            if let (InputEvent::Confirm { symbol, .. }, Some((_, m))) = (confirm, after) {
                self.watch = Some((symbol, m));
            }
            events.push(confirm);
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use shirotaru_fusion::tracker::EndElevation;

    use super::*;

    fn end(deg: f64) -> Option<EndElevation> {
        Some(EndElevation {
            deg,
            clipped: false,
            degraded: false,
        })
    }

    fn frame(t_ms: i64, r: f64, b: f64) -> ElevationFrame {
        ElevationFrame {
            t_us: t_ms * 1000,
            ends: [end(r), end(b)],
        }
    }

    fn armed() -> Selector {
        let mut s = Selector::new(SelectorConfig::default());
        s.arm();
        s
    }

    fn feed(s: &mut Selector, points: &[(i64, f64)]) -> Vec<InputEvent> {
        points
            .iter()
            .flat_map(|&(t, e)| s.push(&frame(t, e, e)))
            .collect()
    }

    #[test]
    fn resting_at_neutral_is_not_an_entry() {
        let mut s = armed();
        assert!(s.band().is_none());
        let ev = feed(&mut s, &[(0, 0.0), (10, 1.0), (20, -2.0), (30, 3.0)]);
        assert!(
            ev.is_empty(),
            "no Diamond selection from doing nothing: {ev:?}"
        );
        assert_eq!(s.band(), Some(Symbol::Diamond));
    }

    #[test]
    fn rising_through_the_threshold_selects_circle_at_the_interpolated_time() {
        let mut s = armed();
        let ev = feed(&mut s, &[(0, 0.0), (100, 8.0), (200, 14.0)]);
        // 10° lies a third of the way from 8° to 14°.
        assert_eq!(
            ev,
            vec![
                InputEvent::Leave {
                    symbol: Symbol::Diamond,
                    t_us: 133_333
                },
                InputEvent::Select {
                    symbol: Symbol::Circle,
                    t_us: 133_333
                },
            ]
        );
        assert_eq!(s.band(), Some(Symbol::Circle));
    }

    #[test]
    fn hysteresis_keeps_the_band_until_the_release_threshold() {
        let mut s = armed();
        feed(&mut s, &[(0, 0.0), (100, 12.0)]);
        // Wobbling between 6° and 14° never leaves Circle.
        let ev = feed(&mut s, &[(200, 6.5), (300, 13.0), (400, 6.0), (500, 11.0)]);
        assert!(ev.is_empty(), "{ev:?}");
        // Dropping to 5° leaves it, at the crossing of 5°.
        let ev = feed(&mut s, &[(600, 4.0)]);
        assert_eq!(ev.len(), 2);
        assert!(
            matches!(ev[0], InputEvent::Leave { symbol: Symbol::Circle, t_us } if (500_000..=600_000).contains(&t_us))
        );
        assert!(matches!(
            ev[1],
            InputEvent::Select {
                symbol: Symbol::Diamond,
                ..
            }
        ));
        // Back inside the neutral band, small movements stay Diamond until ±10°.
        assert!(feed(&mut s, &[(700, -9.0), (800, 9.0)]).is_empty());
        let ev = feed(&mut s, &[(900, -11.0)]);
        assert!(matches!(
            ev[1],
            InputEvent::Select {
                symbol: Symbol::Bar,
                ..
            }
        ));
        let ev = feed(&mut s, &[(1000, -6.0), (1100, -4.0)]);
        assert!(matches!(
            ev[0],
            InputEvent::Leave {
                symbol: Symbol::Bar,
                ..
            }
        ));
        assert_eq!(s.band(), Some(Symbol::Diamond));
    }

    #[test]
    fn a_fast_swing_reports_every_band_it_passes_through_in_order() {
        let mut s = armed();
        feed(&mut s, &[(0, 15.0), (100, 20.0)]);
        assert_eq!(s.band(), Some(Symbol::Circle));
        let ev = feed(&mut s, &[(200, -20.0)]);
        let kinds: Vec<(&str, Symbol)> = ev
            .iter()
            .map(|e| match e {
                InputEvent::Leave { symbol, .. } => ("leave", *symbol),
                InputEvent::Select { symbol, .. } => ("select", *symbol),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            kinds,
            vec![
                ("leave", Symbol::Circle),
                ("select", Symbol::Diamond),
                ("leave", Symbol::Diamond),
                ("select", Symbol::Bar),
            ]
        );
        let times: Vec<i64> = ev
            .iter()
            .map(|e| match e {
                InputEvent::Leave { t_us, .. } | InputEvent::Select { t_us, .. } => *t_us,
                _ => unreachable!(),
            })
            .collect();
        assert!(times.windows(2).all(|w| w[0] <= w[1]), "{times:?}");
        // 5° is 3/8 of the way from 20° to -20°, -10° is 3/4.
        assert_eq!(times, vec![137_500, 137_500, 175_000, 175_000]);
    }

    #[test]
    fn the_neutral_reference_shifts_the_bands_per_end() {
        let mut s = Selector::new(SelectorConfig::default());
        s.set_neutral([30.0, 28.0]);
        s.arm();
        let mut ev = Vec::new();
        ev.extend(s.push(&frame(0, 30.0, 28.0)));
        ev.extend(s.push(&frame(100, 41.0, 39.0)));
        assert!(matches!(
            ev.last(),
            Some(InputEvent::Select {
                symbol: Symbol::Circle,
                ..
            })
        ));
        assert_eq!(s.neutral(), [30.0, 28.0]);
        assert_eq!(s.config().enter_deg, 10.0);
    }

    #[test]
    fn a_start_outside_neutral_starts_in_that_band_silently() {
        for (start, band) in [
            (20.0, Symbol::Circle),
            (-20.0, Symbol::Bar),
            (7.0, Symbol::Diamond),
        ] {
            let mut s = armed();
            assert!(feed(&mut s, &[(0, start)]).is_empty());
            assert_eq!(s.band(), Some(band));
        }
    }

    #[test]
    fn bad_input_closes_the_gate_once_and_needs_a_new_arm() {
        let mut s = armed();
        feed(&mut s, &[(0, 0.0), (100, 1.0)]);
        // Disagreement beyond 5°.
        let ev = s.push(&frame(200, 8.0, 0.0));
        assert_eq!(
            ev,
            vec![InputEvent::GateClosed {
                reason: GateReason::Disagree { spread_deg: 8.0 },
                t_us: 200_000
            }]
        );
        assert!(!s.is_armed() && s.band().is_none());
        assert!(
            s.push(&frame(300, 0.0, 0.0)).is_empty(),
            "stays closed until armed"
        );
        assert!(s.push(&frame(400, 30.0, 30.0)).is_empty());
        s.arm();
        assert!(s.push(&frame(500, 30.0, 30.0)).is_empty());
        assert_eq!(
            s.band(),
            Some(Symbol::Circle),
            "re-armed in the band it finds"
        );

        let mut clipped = frame(600, 0.0, 0.0);
        clipped.ends[1] = Some(EndElevation {
            deg: 0.0,
            clipped: true,
            degraded: false,
        });
        assert!(matches!(
            s.push(&clipped)[0],
            InputEvent::GateClosed {
                reason: GateReason::Clipped,
                ..
            }
        ));
        s.arm();
        let mut degraded = frame(700, 0.0, 0.0);
        degraded.ends[0] = Some(EndElevation {
            deg: 0.0,
            clipped: false,
            degraded: true,
        });
        assert!(matches!(
            s.push(&degraded)[0],
            InputEvent::GateClosed {
                reason: GateReason::SyncDegraded,
                ..
            }
        ));
        s.arm();
        let missing = ElevationFrame {
            t_us: 800_000,
            ends: [end(0.0), None],
        };
        assert!(matches!(
            s.push(&missing)[0],
            InputEvent::GateClosed {
                reason: GateReason::Missing,
                ..
            }
        ));
        // Closing from outside, only while armed.
        assert!(s.close(GateReason::Stale, 900_000).is_none());
        s.arm();
        assert_eq!(
            s.close(GateReason::Stale, 900_000),
            Some(InputEvent::GateClosed {
                reason: GateReason::Stale,
                t_us: 900_000
            })
        );
    }

    #[test]
    fn holding_a_selection_confirms_it_once() {
        let mut input = StickInput::new(SelectorConfig {
            hold_ms: 400,
            ..SelectorConfig::default()
        });
        input.arm();
        let mut events = Vec::new();
        for t in (0..=1500).step_by(50) {
            let e = if t < 300 { 0.0 } else { 20.0 };
            events.extend(input.push(&frame(t, e, e)));
        }
        let confirms: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, InputEvent::Confirm { .. }))
            .collect();
        assert_eq!(confirms.len(), 1);
        let select_t = events.iter().find_map(|e| match e {
            InputEvent::Select { t_us, .. } => Some(*t_us),
            _ => None,
        });
        match confirms[0] {
            InputEvent::Confirm { symbol, t_us } => {
                assert_eq!(*symbol, Symbol::Circle);
                assert_eq!(
                    *t_us,
                    select_t.unwrap() + 400_000,
                    "entry plus hold, whatever the frame rate"
                );
            }
            _ => unreachable!(),
        }
    }

    #[test]
    fn leaving_before_the_hold_cancels_and_a_new_entry_is_needed() {
        let mut input = StickInput::new(SelectorConfig {
            hold_ms: 400,
            ..SelectorConfig::default()
        });
        input.arm();
        let mut events = Vec::new();
        // Up for 200 ms, back to neutral, up again and held.
        for (t, e) in [
            (0, 0.0),
            (50, 20.0),
            (250, 20.0),
            (300, 0.0),
            (350, 0.0),
            (400, 20.0),
            (900, 20.0),
            (1400, 20.0),
        ] {
            events.extend(input.push(&frame(t, e, e)));
        }
        let confirms: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, InputEvent::Confirm { .. }))
            .collect();
        assert_eq!(confirms.len(), 1, "{events:?}");
        // Staying in the band does not confirm again.
        let more = input.push(&frame(2000, 20.0, 20.0));
        assert!(more.is_empty());
    }

    #[test]
    fn gate_closure_clears_a_pending_hold() {
        let mut input = StickInput::new(SelectorConfig::default());
        input.arm();
        input.push(&frame(0, 0.0, 0.0));
        input.push(&frame(100, 20.0, 20.0));
        let ev = input.push(&frame(200, 20.0, -20.0));
        assert!(matches!(ev[0], InputEvent::GateClosed { .. }));
        assert!(
            input.push(&frame(2000, 20.0, 20.0)).is_empty(),
            "nothing after the gate closed"
        );
        input.arm();
        input.push(&frame(2100, 20.0, 20.0));
        input.push(&frame(2200, 0.0, 0.0));
        assert!(input.close(GateReason::Stale, 2_300_000).is_some());
        input.set_neutral([5.0, 5.0]);
        input.set_hold_ms(100);
        input.arm();
        let mut got = Vec::new();
        for t in [0, 50, 100, 200, 300] {
            let e = if t == 0 { 5.0 } else { 25.0 };
            got.extend(input.push(&frame(5000 + t, e, e)));
        }
        assert!(
            got.iter().any(|e| matches!(
                e,
                InputEvent::Confirm {
                    symbol: Symbol::Circle,
                    ..
                }
            )),
            "{got:?}"
        );
    }

    #[test]
    fn the_stick_departing_from_its_resting_elevation_is_reported_once() {
        let mut input = StickInput::new(SelectorConfig {
            hold_ms: 200,
            ..SelectorConfig::default()
        });
        input.arm();
        let mut events = Vec::new();
        // Neutral, up to 20° and held until confirmed, then a slow descent.
        for (t, e) in [
            (0, 0.0),
            (50, 20.0),
            (300, 20.0),
            (350, 20.0),
            (400, 19.0),
            (450, 17.0),
            (500, 14.0),
            (550, 8.0),
        ] {
            events.extend(input.push(&frame(t, e, e)));
        }
        let departs: Vec<_> = events
            .iter()
            .filter(|e| matches!(e, InputEvent::Depart { .. }))
            .collect();
        assert_eq!(departs.len(), 1, "{events:?}");
        // Resting at 20°; 18° lies between 19° at 400 ms and 17° at 450 ms.
        assert_eq!(
            *departs[0],
            InputEvent::Depart {
                symbol: Symbol::Circle,
                t_us: 425_000
            }
        );
        // The departure comes before the band exit at 5°.
        let leave = events.iter().find_map(|e| match e {
            InputEvent::Leave {
                symbol: Symbol::Circle,
                t_us,
            } => Some(*t_us),
            _ => None,
        });
        assert!(leave.is_none_or(|l| l > 425_000));
    }

    #[test]
    fn a_departure_upwards_and_a_gate_closure_are_handled() {
        let mut input = StickInput::new(SelectorConfig {
            hold_ms: 100,
            ..SelectorConfig::default()
        });
        input.arm();
        let mut events = Vec::new();
        for (t, e) in [
            (0, 0.0),
            (50, -20.0),
            (200, -20.0),
            (250, -20.0),
            (300, -17.0),
        ] {
            events.extend(input.push(&frame(t, e, e)));
        }
        let depart = events.iter().find_map(|e| match e {
            InputEvent::Depart { symbol, t_us } => Some((*symbol, *t_us)),
            _ => None,
        });
        assert_eq!(depart.map(|d| d.0), Some(Symbol::Bar));
        assert!(depart.unwrap().1 > 250_000 && depart.unwrap().1 <= 300_000);
        // A closed gate forgets the watch: no departure without a new confirmation.
        input.arm();
        for (t, e) in [(1000, -20.0), (1200, -20.0), (1250, -20.0)] {
            input.push(&frame(t, e, e));
        }
        let closed = input.push(&frame(1300, -20.0, 0.0));
        assert!(matches!(closed[0], InputEvent::GateClosed { .. }));
        input.arm();
        assert!(input.push(&frame(2000, 0.0, 0.0)).is_empty());
        assert!(
            input
                .push(&frame(2100, 5.0, 5.0))
                .iter()
                .all(|e| !matches!(e, InputEvent::Depart { .. }))
        );
        // Closing from outside also forgets it.
        input.arm();
        for (t, e) in [(3000, -20.0), (3100, -20.0), (3300, -20.0), (3350, -20.0)] {
            input.push(&frame(t, e, e));
        }
        assert!(input.close(GateReason::Stale, 3_400_000).is_some());
        input.arm();
        assert!(input.push(&frame(4000, -20.0, -20.0)).is_empty());
        assert!(
            input
                .push(&frame(4050, -10.0, -10.0))
                .iter()
                .all(|e| !matches!(e, InputEvent::Depart { .. }))
        );
    }
    #[test]
    fn hold_tracker_ignores_unrelated_leaves() {
        let mut h = HoldTracker::new(100);
        assert!(h.tick(1_000_000).is_none());
        h.on_event(&InputEvent::Select {
            symbol: Symbol::Bar,
            t_us: 0,
        });
        h.on_event(&InputEvent::Leave {
            symbol: Symbol::Circle,
            t_us: 10,
        });
        assert_eq!(
            h.tick(100_000),
            Some(InputEvent::Confirm {
                symbol: Symbol::Bar,
                t_us: 100_000
            })
        );
        h.on_event(&InputEvent::Select {
            symbol: Symbol::Bar,
            t_us: 0,
        });
        h.on_event(&InputEvent::Confirm {
            symbol: Symbol::Bar,
            t_us: 0,
        });
        assert!(h.tick(1_000_000).is_none());
        h.on_event(&InputEvent::Select {
            symbol: Symbol::Bar,
            t_us: 0,
        });
        h.on_event(&InputEvent::Depart {
            symbol: Symbol::Bar,
            t_us: 5,
        });
        assert!(
            h.tick(1_000_000).is_some(),
            "a departure does not cancel a pending hold"
        );
        h.on_event(&InputEvent::Select {
            symbol: Symbol::Bar,
            t_us: 0,
        });
        h.reset();
        assert!(h.tick(1_000_000).is_none());
    }
}
