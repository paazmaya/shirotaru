//! Bounded retry delays for ESP-NOW sends (plan.md §3.6).

use crate::US_PER_MS;

const DELAYS_US: [u64; 3] = [5 * US_PER_MS, 15 * US_PER_MS, 50 * US_PER_MS];

/// 5 ms → 15 ms → 50 ms, then 50 ms.
#[derive(Debug, Clone, Default)]
pub struct Backoff {
    step: usize,
}

impl Backoff {
    /// First delay next.
    pub const fn new() -> Self {
        Self { step: 0 }
    }

    /// Delay before the next retry.
    pub fn next_delay_us(&mut self) -> u64 {
        let delay = DELAYS_US[self.step];
        self.step = (self.step + 1).min(DELAYS_US.len() - 1);
        delay
    }

    /// The send succeeded.
    pub fn reset(&mut self) {
        self.step = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_then_saturates() {
        let mut b = Backoff::default();
        let delays: [u64; 4] = core::array::from_fn(|_| b.next_delay_us());
        assert_eq!(delays, [5_000, 15_000, 50_000, 50_000]);
        b.reset();
        assert_eq!(b.next_delay_us(), Backoff::new().next_delay_us());
    }
}
