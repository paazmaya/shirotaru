//! ODR-to-MCU timestamp estimator (plan.md Phase 1).
//!
//! A sensor runs from its own oscillator. Each observation says "the sample
//! with index `i` was the newest one at MCU time `t`". A linear regression over
//! a sliding window gives the real sample period and a jitter-free time for any
//! index. Integer arithmetic only, so there is no float drift.

use heapless::Deque;

/// Accepted deviation from the nominal period before the fit is discarded.
const TOLERANCE_PERCENT: i128 = 10;

#[derive(Debug, Clone, Copy)]
struct Observation {
    index: u64,
    t_us: u64,
}

/// Estimator over the last `W` observations.
#[derive(Debug)]
pub struct OdrEstimator<const W: usize> {
    window: Deque<Observation, W>,
    nominal_hz_x100: u32,
    latency_us: u64,
}

/// Regression line `t = (t0 + (num * (i - i0) + offset) / den)`.
struct Fit {
    i0: u64,
    t0: u64,
    n: i128,
    sum_x: i128,
    sum_y: i128,
    num: i128,
    den: i128,
}

impl<const W: usize> OdrEstimator<W> {
    /// `nominal_hz_x100` is the configured data rate × 100 (non-zero);
    /// `latency_us` is the average age of the newest sample when observed
    /// (half a sample period for a FIFO, half the poll period otherwise).
    pub const fn new(nominal_hz_x100: u32, latency_us: u64) -> Self {
        Self {
            window: Deque::new(),
            nominal_hz_x100,
            latency_us,
        }
    }

    /// Discards the history, for example after a FIFO overrun.
    pub fn reset(&mut self) {
        self.window.clear();
    }

    /// Changes the nominal rate (chip detection) and resets.
    pub fn set_nominal(&mut self, nominal_hz_x100: u32, latency_us: u64) {
        self.nominal_hz_x100 = nominal_hz_x100;
        self.latency_us = latency_us;
        self.reset();
    }

    /// Records that sample `index` was the newest at `t_us`.
    pub fn observe(&mut self, index: u64, t_us: u64) {
        if self.window.back().is_some_and(|o| index <= o.index) {
            return;
        }
        if self.window.is_full() {
            self.window.pop_front();
        }
        let _ = self.window.push_back(Observation { index, t_us });
    }

    fn nominal_period_ns(&self) -> i128 {
        100_000_000_000 / i128::from(self.nominal_hz_x100.max(1))
    }

    fn fit(&self) -> Option<Fit> {
        if self.window.len() < 3 {
            return None;
        }
        let first = self.window.front()?;
        let (i0, t0) = (first.index, first.t_us);
        let (mut sum_x, mut sum_y, mut sum_xx, mut sum_xy) = (0i128, 0i128, 0i128, 0i128);
        for o in &self.window {
            let x = i128::from(o.index - i0);
            let y = i128::from(o.t_us.saturating_sub(t0));
            sum_x += x;
            sum_y += y;
            sum_xx += x * x;
            sum_xy += x * y;
        }
        let n = self.window.len() as i128;
        let den = n * sum_xx - sum_x * sum_x;
        let num = n * sum_xy - sum_x * sum_y;
        if den <= 0 || num <= 0 {
            return None;
        }
        // Reject slopes that cannot be this sensor.
        let period_ns = num * 1000 / den;
        let nominal = self.nominal_period_ns();
        if (period_ns - nominal).abs() * 100 > nominal * TOLERANCE_PERCENT {
            return None;
        }
        Some(Fit {
            i0,
            t0,
            n,
            sum_x,
            sum_y,
            num,
            den,
        })
    }

    /// Estimated output data rate × 100; nominal until the fit is usable.
    pub fn odr_hz_x100(&self) -> u32 {
        match self.fit() {
            Some(f) => ((100_000_000 * f.den + f.num / 2) / f.num) as u32,
            None => self.nominal_hz_x100,
        }
    }

    /// MCU time of the sample with `index`, or `None` before any observation.
    pub fn time_of(&self, index: u64) -> Option<u64> {
        let latest = *self.window.back()?;
        let t = match self.fit() {
            Some(f) => {
                let x = i128::from(index) - i128::from(f.i0);
                let y = (f.sum_y * f.den + f.num * (f.n * x - f.sum_x)) / (f.n * f.den);
                i128::from(f.t0) + y
            }
            None => {
                let delta = i128::from(index) - i128::from(latest.index);
                i128::from(latest.t_us) + delta * self.nominal_period_ns() / 1000
            }
        };
        Some((t - i128::from(self.latency_us)).max(0) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOMINAL: u32 = 10_400;

    #[test]
    fn nominal_before_enough_observations() {
        let mut e: OdrEstimator<20> = OdrEstimator::new(NOMINAL, 0);
        assert_eq!(e.time_of(0), None);
        assert_eq!(e.odr_hz_x100(), NOMINAL);
        e.observe(10, 1_000_000);
        assert_eq!(e.time_of(10), Some(1_000_000));
        assert_eq!(e.time_of(0), Some(1_000_000 - 96_153));
    }

    #[test]
    fn learns_a_fast_oscillator_despite_jitter() {
        // True rate 106 Hz, drains every ~50 ms with ±1 ms jitter.
        let period = 1_000_000.0 / 106.0;
        let mut e: OdrEstimator<20> = OdrEstimator::new(NOMINAL, 0);
        let mut newest = 0;
        for k in 0..200u64 {
            let jitter = [0i64, 700, -900, 300, -200][(k % 5) as usize];
            let drain = (5_000_000 + k * 50_000).saturating_add_signed(jitter);
            newest = ((drain - 5_000_000) as f64 / period) as u64;
            e.observe(newest, drain);
        }
        let odr = e.odr_hz_x100();
        assert!((10_500..=10_700).contains(&odr), "odr {odr}");
        let t = e.time_of(newest).unwrap();
        let truth = 5_000_000 + (newest as f64 * period) as u64;
        assert!(t.abs_diff(truth) < 10_000, "error {}", t.abs_diff(truth));
    }

    #[test]
    fn shifts_by_the_latency_and_never_underflows() {
        let mut e: OdrEstimator<4> = OdrEstimator::new(10_000, 5_000);
        for i in 1..=6u64 {
            e.observe(i, i * 10_000);
        }
        assert_eq!(e.time_of(6), Some(55_000));
        assert_eq!(e.odr_hz_x100(), 10_000);
        assert_eq!(e.time_of(0), Some(0));
    }

    #[test]
    fn rejects_implausible_slopes_and_stale_indices() {
        let mut e: OdrEstimator<8> = OdrEstimator::new(10_000, 0);
        for i in 1..=4u64 {
            e.observe(i, i * 20_000); // 50 Hz, far from 100 Hz
        }
        assert_eq!(e.odr_hz_x100(), 10_000);
        e.observe(4, 999_999); // no new sample: ignored
        assert_eq!(e.time_of(4), Some(80_000));
        e.reset();
        assert_eq!(e.time_of(4), None);
        e.set_nominal(5_000, 100);
        assert_eq!(e.odr_hz_x100(), 5_000);
        // Constant time (all observations at once) is not a usable fit.
        for i in 1..=4u64 {
            e.observe(i, 1_000);
        }
        assert_eq!(e.odr_hz_x100(), 5_000);
    }
}
