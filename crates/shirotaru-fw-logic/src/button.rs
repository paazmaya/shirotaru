//! Button debounce and the boot-time bond-reset hold (plan.md §3.4, §3.5).
//!
//! The firmware only emits `press_start` and `press_end`; clicks and long
//! presses are derived by the app.

use shirotaru_proto::{BOND_RESET_HOLD_MS, ButtonEvent, ButtonKind};

use crate::US_PER_MS;

/// Default debounce time (the plan allows 20–50 ms).
pub const DEBOUNCE_US: u64 = 30 * US_PER_MS;

/// Time-based debouncer fed with raw levels on edges and on timer expiry.
#[derive(Debug, Clone)]
pub struct Debouncer {
    debounce_us: u64,
    stable: bool,
    candidate_since: Option<u64>,
    armed: bool,
    next_seq: u32,
}

impl Debouncer {
    /// Creates a debouncer. A button already held (the wake press) emits
    /// nothing until it has been released.
    pub const fn new(debounce_us: u64, initially_pressed: bool) -> Self {
        Self {
            debounce_us,
            stable: initially_pressed,
            candidate_since: None,
            armed: !initially_pressed,
            next_seq: 0,
        }
    }

    /// Feeds the raw level. The event time is the time of the edge, not the
    /// time the debounce expired.
    pub fn update(&mut self, pressed: bool, now_us: u64) -> Option<ButtonEvent> {
        if pressed == self.stable {
            // A bounce shorter than the debounce time is dropped.
            self.candidate_since = None;
            return None;
        }
        let since = *self.candidate_since.get_or_insert(now_us);
        if now_us.saturating_sub(since) < self.debounce_us {
            return None;
        }
        self.stable = pressed;
        self.candidate_since = None;
        if !self.armed {
            self.armed = true;
            return None;
        }
        let event = ButtonEvent {
            kind: if pressed {
                ButtonKind::PressStart
            } else {
                ButtonKind::PressEnd
            },
            t_us: since,
            seq: self.next_seq,
        };
        self.next_seq = self.next_seq.wrapping_add(1);
        Some(event)
    }

    /// When a pending change must be re-checked, if one is pending.
    pub fn deadline_us(&self) -> Option<u64> {
        self.candidate_since.map(|since| since + self.debounce_us)
    }
}

/// Result of watching the button after power-on or wake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootHold {
    /// Still held, not long enough yet.
    Waiting,
    /// Released before the hold time.
    Released,
    /// Held long enough: clear the stored bond.
    ClearBond,
}

/// Detects the ≥ 5 s hold that clears bonds.
#[derive(Debug, Clone)]
pub struct BootHoldDetector {
    boot_us: u64,
}

impl BootHoldDetector {
    /// Starts watching at `boot_us`.
    pub const fn new(boot_us: u64) -> Self {
        Self { boot_us }
    }

    /// Poll until the result is not [`BootHold::Waiting`].
    pub fn update(&self, pressed: bool, now_us: u64) -> BootHold {
        if !pressed {
            BootHold::Released
        } else if now_us.saturating_sub(self.boot_us) >= u64::from(BOND_RESET_HOLD_MS) * US_PER_MS {
            BootHold::ClearBond
        } else {
            BootHold::Waiting
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_start_and_end_with_edge_times() {
        let mut d = Debouncer::new(DEBOUNCE_US, false);
        assert_eq!(d.update(true, 1_000), None);
        assert_eq!(d.deadline_us(), Some(31_000));
        assert_eq!(d.update(true, 20_000), None);
        let start = d.update(true, 31_000).unwrap();
        assert_eq!(
            (start.kind, start.t_us, start.seq),
            (ButtonKind::PressStart, 1_000, 0)
        );
        assert_eq!(d.deadline_us(), None);
        assert_eq!(d.update(false, 700_000), None);
        let end = d.update(false, 730_000).unwrap();
        assert_eq!(
            (end.kind, end.t_us, end.seq),
            (ButtonKind::PressEnd, 700_000, 1)
        );
    }

    #[test]
    fn drops_bounces() {
        let mut d = Debouncer::new(DEBOUNCE_US, false);
        for i in 0..10u64 {
            assert_eq!(d.update(i % 2 == 0, i * 2_000), None);
        }
        assert_eq!(d.update(false, 100_000), None);
    }

    #[test]
    fn wake_press_is_swallowed_until_released() {
        let mut d = Debouncer::new(DEBOUNCE_US, true);
        assert_eq!(d.update(true, 0), None);
        assert_eq!(d.update(false, 1_000), None);
        assert_eq!(d.update(false, 40_000), None, "release only arms");
        assert_eq!(d.update(true, 50_000), None);
        assert_eq!(d.update(true, 80_000).unwrap().kind, ButtonKind::PressStart);
    }

    #[test]
    fn boot_hold() {
        let hold = BootHoldDetector::new(1_000);
        assert_eq!(hold.update(true, 2_000), BootHold::Waiting);
        assert_eq!(hold.update(true, 5_000_999), BootHold::Waiting);
        assert_eq!(hold.update(true, 5_001_000), BootHold::ClearBond);
        assert_eq!(hold.update(false, 3_000), BootHold::Released);
    }
}
