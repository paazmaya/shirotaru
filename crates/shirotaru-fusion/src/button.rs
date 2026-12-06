//! Click and long press, derived in the app from the firmware's
//! `press_start` / `press_end` edges (plan.md §3.4).

use shirotaru_proto::{ButtonEvent, ButtonKind};

/// Default boundary between a click and a long press, milliseconds.
pub const DEFAULT_LONG_PRESS_MS: u32 = 600;

/// What a press turned out to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    /// Released before the long-press threshold.
    Click,
    /// Held at least the long-press threshold.
    LongPress,
}

/// Turns edges into gestures.
#[derive(Debug, Clone)]
pub struct ButtonGestures {
    long_press_us: u64,
    down_since: Option<u64>,
    long_fired: bool,
}

impl ButtonGestures {
    /// A deriver with the given threshold in milliseconds.
    pub fn new(long_press_ms: u32) -> Self {
        ButtonGestures {
            long_press_us: u64::from(long_press_ms) * 1000,
            down_since: None,
            long_fired: false,
        }
    }

    /// Changes the threshold (a setting).
    pub fn set_long_press_ms(&mut self, ms: u32) {
        self.long_press_us = u64::from(ms) * 1000;
    }

    /// Whether the button is currently down.
    pub fn is_down(&self) -> bool {
        self.down_since.is_some()
    }

    /// Feeds an edge. A release gives the gesture, unless the long press was
    /// already reported by [`ButtonGestures::poll`] while held.
    pub fn on_event(&mut self, ev: &ButtonEvent) -> Option<Gesture> {
        match ev.kind {
            ButtonKind::PressStart => {
                self.down_since = Some(ev.t_us);
                self.long_fired = false;
                None
            }
            ButtonKind::PressEnd => {
                let start = self.down_since.take()?;
                if std::mem::take(&mut self.long_fired) {
                    return None;
                }
                Some(if ev.t_us.saturating_sub(start) >= self.long_press_us {
                    Gesture::LongPress
                } else {
                    Gesture::Click
                })
            }
        }
    }

    /// Reports a long press as soon as the button has been held long enough,
    /// without waiting for the release (the call-back must not lag).
    pub fn poll(&mut self, now_us: u64) -> Option<Gesture> {
        let start = self.down_since?;
        if !self.long_fired && now_us.saturating_sub(start) >= self.long_press_us {
            self.long_fired = true;
            return Some(Gesture::LongPress);
        }
        None
    }

    /// Forgets a press in progress (new boot, reconnect).
    pub fn reset(&mut self) {
        self.down_since = None;
        self.long_fired = false;
    }
}

impl Default for ButtonGestures {
    fn default() -> Self {
        ButtonGestures::new(DEFAULT_LONG_PRESS_MS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(kind: ButtonKind, t_ms: u64) -> ButtonEvent {
        ButtonEvent {
            kind,
            t_us: t_ms * 1000,
            seq: 0,
        }
    }

    #[test]
    fn short_and_long_presses_are_told_apart() {
        let mut b = ButtonGestures::default();
        assert!(!b.is_down());
        assert_eq!(b.on_event(&ev(ButtonKind::PressStart, 0)), None);
        assert!(b.is_down());
        assert_eq!(
            b.on_event(&ev(ButtonKind::PressEnd, 599)),
            Some(Gesture::Click)
        );
        b.on_event(&ev(ButtonKind::PressStart, 1000));
        assert_eq!(
            b.on_event(&ev(ButtonKind::PressEnd, 1600)),
            Some(Gesture::LongPress)
        );
        assert!(!b.is_down());
    }

    #[test]
    fn a_stray_release_is_ignored_and_a_new_start_restarts() {
        let mut b = ButtonGestures::default();
        assert_eq!(b.on_event(&ev(ButtonKind::PressEnd, 10)), None);
        b.on_event(&ev(ButtonKind::PressStart, 0));
        b.on_event(&ev(ButtonKind::PressStart, 900));
        assert_eq!(
            b.on_event(&ev(ButtonKind::PressEnd, 1000)),
            Some(Gesture::Click)
        );
    }

    #[test]
    fn polling_reports_the_long_press_once_while_held() {
        let mut b = ButtonGestures::new(500);
        assert_eq!(b.poll(10_000_000), None, "nothing is down");
        b.on_event(&ev(ButtonKind::PressStart, 100));
        assert_eq!(b.poll(400_000), None);
        assert_eq!(b.poll(600_000), Some(Gesture::LongPress));
        assert_eq!(b.poll(900_000), None, "only once");
        assert_eq!(
            b.on_event(&ev(ButtonKind::PressEnd, 1000)),
            None,
            "already reported"
        );
        b.on_event(&ev(ButtonKind::PressStart, 2000));
        assert_eq!(
            b.on_event(&ev(ButtonKind::PressEnd, 2100)),
            Some(Gesture::Click)
        );
    }

    #[test]
    fn the_threshold_can_change_and_state_can_reset() {
        let mut b = ButtonGestures::default();
        b.set_long_press_ms(200);
        b.on_event(&ev(ButtonKind::PressStart, 0));
        assert_eq!(
            b.on_event(&ev(ButtonKind::PressEnd, 250)),
            Some(Gesture::LongPress)
        );
        b.on_event(&ev(ButtonKind::PressStart, 0));
        b.reset();
        assert!(!b.is_down());
        assert_eq!(b.on_event(&ev(ButtonKind::PressEnd, 10)), None);
    }
}
