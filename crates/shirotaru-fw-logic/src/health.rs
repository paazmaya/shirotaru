//! Bus-error bookkeeping and the watchdog heartbeat.

/// Consecutive failures after which a sensor is re-initialised.
pub const REINIT_AFTER: u8 = 5;

/// Error counter of one sensor.
#[derive(Debug, Clone, Default)]
pub struct BusHealth {
    errors: u32,
    consecutive: u8,
}

impl BusHealth {
    /// Healthy.
    pub const fn new() -> Self {
        Self {
            errors: 0,
            consecutive: 0,
        }
    }

    /// A transaction failed (counted even if the retry succeeds).
    pub fn error(&mut self) {
        self.errors = self.errors.saturating_add(1);
    }

    /// The operation succeeded, possibly after a retry.
    pub fn success(&mut self) {
        self.consecutive = 0;
    }

    /// The operation failed including its retry. Returns `true` when the
    /// sensor must be re-initialised.
    pub fn failure(&mut self) -> bool {
        self.consecutive += 1;
        if self.consecutive >= REINIT_AFTER {
            self.consecutive = 0;
            return true;
        }
        false
    }

    /// Total bus errors.
    pub const fn errors(&self) -> u32 {
        self.errors
    }
}

/// Feeds the hardware watchdog only when every task has checked in.
#[derive(Debug, Clone)]
pub struct Heartbeat {
    required: u8,
    seen: u8,
}

impl Heartbeat {
    /// `required` has one bit per task.
    pub const fn new(required: u8) -> Self {
        Self { required, seen: 0 }
    }

    /// A task checks in. Returns `true` when the watchdog should be fed.
    pub fn beat(&mut self, task: u8) -> bool {
        self.seen |= task;
        if self.seen & self.required == self.required {
            self.seen = 0;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reinit_after_five_consecutive_failures() {
        let mut h = BusHealth::default();
        for _ in 0..4 {
            h.error();
            assert!(!h.failure());
        }
        h.success();
        for _ in 0..4 {
            assert!(!h.failure());
        }
        assert!(h.failure());
        assert!(!h.failure(), "counting restarts");
        assert_eq!(h.errors(), 4);
        assert_eq!(BusHealth::new().errors(), 0);
    }

    #[test]
    fn heartbeat_needs_every_task() {
        let mut h = Heartbeat::new(0b111);
        assert!(!h.beat(0b001));
        assert!(!h.beat(0b001));
        assert!(!h.beat(0b010));
        assert!(h.beat(0b100));
        assert!(!h.beat(0b100), "cleared");
    }
}
