//! Freshness of the two IMU streams (game.md §4, "BLE and tracking").
//!
//! A recent BLE callback alone does not make old buffered samples fresh. The
//! monitor learns the transport offset between the gateway clock and the
//! host's monotonic clock from regularly paced packets, then measures the age
//! of the newest sample against it. The gateway clock is continuous within a
//! boot, so the baseline survives a reconnect: a catch-up burst of buffered
//! samples then shows up as old and stays stale until live data returns. The
//! baseline is dropped only for a new `boot_id` ([`FreshnessMonitor::reset`])
//! and it never grows on its own, so a paced replay of old data cannot
//! redefine "fresh".

use std::collections::VecDeque;

use shirotaru_proto::End;

/// Default freshness deadline per stream, microseconds (300 ms).
pub const DEADLINE_US: i64 = 300_000;
/// A packet is regularly paced when its arrival spacing differs from its
/// sample spacing by less than this, microseconds.
const REGULAR_TOLERANCE_US: i64 = 35_000;
/// Regular packets needed before a baseline is taken.
const REGULAR_NEEDED: u32 = 4;
/// Offsets kept for the minimum filter.
const WINDOW: usize = 32;

#[derive(Debug, Clone, Default)]
struct EndState {
    last: Option<(i64, i64)>,
    regular: u32,
    offsets: VecDeque<i64>,
    base: Option<i64>,
}

/// State of the streams at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// Both ends deliver fresh samples.
    Fresh,
    /// The baseline is not yet established (start, or after a new boot).
    Establishing,
    /// An end's newest sample is older than the deadline.
    Stale {
        /// The end that lags.
        end: End,
        /// Age of its newest sample, microseconds.
        age_us: i64,
    },
}

/// Monitors both ends.
#[derive(Debug, Clone)]
pub struct FreshnessMonitor {
    deadline_us: i64,
    ends: [EndState; 2],
}

impl FreshnessMonitor {
    /// A monitor with the given deadline in microseconds.
    pub fn new(deadline_us: i64) -> Self {
        FreshnessMonitor {
            deadline_us,
            ends: [EndState::default(), EndState::default()],
        }
    }

    /// Forgets everything: a new `boot_id` restarts the gateway clock.
    pub fn reset(&mut self) {
        self.ends = [EndState::default(), EndState::default()];
    }

    /// The link was lost and came back on the same boot: keeps the baseline
    /// but makes the next packets prove their pacing again.
    pub fn on_reconnect(&mut self) {
        for s in &mut self.ends {
            s.regular = 0;
            s.offsets.clear();
        }
    }

    /// Notes a packet: the gateway time of its newest sample and the host's
    /// monotonic arrival time, both in microseconds.
    pub fn on_packet(&mut self, end: End, newest_sample_us: i64, arrival_us: i64) {
        let s = &mut self.ends[end.index()];
        let regular = s.last.is_none_or(|(prev_sample, prev_arrival)| {
            newest_sample_us > prev_sample
                && ((arrival_us - prev_arrival) - (newest_sample_us - prev_sample)).abs()
                    < REGULAR_TOLERANCE_US
        });
        if s.last.is_some() && !regular {
            s.regular = 0;
            s.offsets.clear();
        } else {
            s.regular = s.regular.saturating_add(u32::from(s.last.is_some()));
            s.offsets.push_back(arrival_us - newest_sample_us);
            if s.offsets.len() > WINDOW {
                s.offsets.pop_front();
            }
            if s.regular >= REGULAR_NEEDED {
                let min = s.offsets.iter().copied().min().unwrap_or(0);
                s.base = Some(s.base.map_or(min, |b| b.min(min)));
            }
        }
        s.last = Some((newest_sample_us, arrival_us));
    }

    /// Age of the newest sample of `end` at host time `now_us`, once a
    /// baseline exists.
    pub fn age_us(&self, end: End, now_us: i64) -> Option<i64> {
        let s = &self.ends[end.index()];
        let (sample, _) = s.last?;
        Some((now_us - sample - s.base?).max(0))
    }

    /// Whether both streams are fresh at `now_us`.
    pub fn check(&self, now_us: i64) -> Freshness {
        let mut establishing = false;
        for end in End::ALL {
            match self.age_us(end, now_us) {
                None => establishing = true,
                Some(age) if age > self.deadline_us => {
                    return Freshness::Stale { end, age_us: age };
                }
                Some(_) => {}
            }
        }
        if establishing {
            Freshness::Establishing
        } else {
            Freshness::Fresh
        }
    }
}

impl Default for FreshnessMonitor {
    fn default() -> Self {
        FreshnessMonitor::new(DEADLINE_US)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regular 50 ms packets from both ends with 12 ms transport delay.
    fn stream(m: &mut FreshnessMonitor, from_ms: i64, to_ms: i64) {
        let mut t = from_ms;
        while t <= to_ms {
            for end in End::ALL {
                m.on_packet(end, t * 1000, (t + 12) * 1000);
            }
            t += 50;
        }
    }

    #[test]
    fn regular_packets_are_fresh_once_the_baseline_is_known() {
        let mut m = FreshnessMonitor::default();
        assert_eq!(m.check(0), Freshness::Establishing);
        stream(&mut m, 0, 100);
        assert_eq!(
            m.check(112_000),
            Freshness::Establishing,
            "three packets are not enough"
        );
        stream(&mut m, 150, 600);
        assert_eq!(m.check(612_000), Freshness::Fresh);
        assert_eq!(m.age_us(End::Red, 612_000), Some(0));
        assert_eq!(m.age_us(End::Red, 700_000), Some(88_000));
    }

    #[test]
    fn silence_makes_the_stream_stale_after_the_deadline() {
        let mut m = FreshnessMonitor::default();
        stream(&mut m, 0, 600);
        assert_eq!(
            m.check(912_000),
            Freshness::Fresh,
            "exactly 300 ms is still allowed"
        );
        match m.check(913_000) {
            Freshness::Stale { age_us, .. } => assert_eq!(age_us, 301_000),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn one_silent_end_is_named() {
        let mut m = FreshnessMonitor::default();
        stream(&mut m, 0, 600);
        for t in (650..=1200).step_by(50) {
            m.on_packet(End::Red, t * 1000, (t + 12) * 1000);
        }
        match m.check(1_212_000) {
            Freshness::Stale { end, .. } => assert_eq!(end, End::Blue),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_catch_up_burst_after_a_reconnect_stays_stale_until_live_data_returns() {
        let mut m = FreshnessMonitor::default();
        stream(&mut m, 0, 600);
        m.on_reconnect();
        // Ten buffered packets (700..1150 ms of gateway time) arrive together
        // at host time 2 s.
        for k in 0..10 {
            for end in End::ALL {
                m.on_packet(end, (700 + k * 50) * 1000, 2_000_000 + k * 1000);
            }
        }
        match m.check(2_020_000) {
            Freshness::Stale { age_us, .. } => assert!(age_us > 800_000, "{age_us}"),
            other => panic!("{other:?}"),
        }
        // A paced replay of old data does not move the baseline either.
        for k in 0..8 {
            for end in End::ALL {
                m.on_packet(end, (1_200 + k * 50) * 1000, (2_100 + k * 50) * 1000);
            }
        }
        assert!(matches!(m.check(2_500_000), Freshness::Stale { .. }));
        // Live packets: the gateway clock has run on through the whole outage,
        // so a live sample is as old as the transport delay and no more.
        for k in 0..6 {
            for end in End::ALL {
                m.on_packet(end, (2_488 + k * 50) * 1000, (2_500 + k * 50) * 1000);
            }
        }
        assert_eq!(m.check(2_762_000), Freshness::Fresh);
    }

    #[test]
    fn a_new_boot_starts_from_scratch() {
        let mut m = FreshnessMonitor::default();
        stream(&mut m, 0, 600);
        m.reset();
        assert_eq!(m.check(612_000), Freshness::Establishing);
        assert_eq!(m.age_us(End::Red, 612_000), None);
        stream(&mut m, 0, 300);
        assert_eq!(m.check(312_000), Freshness::Fresh);
    }

    #[test]
    fn jittery_but_regular_arrivals_stay_fresh() {
        let mut m = FreshnessMonitor::default();
        for k in 0..40i64 {
            let jitter = (k * 7919) % 25 * 1000; // up to 24 ms
            for end in End::ALL {
                m.on_packet(end, k * 50_000, k * 50_000 + 10_000 + jitter);
            }
        }
        assert_eq!(m.check(39 * 50_000 + 40_000), Freshness::Fresh);
    }

    #[test]
    fn the_baseline_only_improves() {
        let mut m = FreshnessMonitor::default();
        for k in 0..10i64 {
            for end in End::ALL {
                m.on_packet(end, k * 50_000, k * 50_000 + 30_000);
            }
        }
        assert_eq!(m.age_us(End::Red, 9 * 50_000 + 30_000), Some(0));
        for k in 10..20i64 {
            for end in End::ALL {
                m.on_packet(end, k * 50_000, k * 50_000 + 10_000);
            }
        }
        assert_eq!(
            m.age_us(End::Red, 19 * 50_000 + 10_000),
            Some(0),
            "a faster path lowers the baseline"
        );
        // A later, slower path reads as old rather than as the new normal.
        for k in 20..40i64 {
            for end in End::ALL {
                m.on_packet(end, k * 50_000, k * 50_000 + 50_000);
            }
        }
        assert_eq!(m.age_us(End::Red, 39 * 50_000 + 50_000), Some(40_000));
    }

    #[test]
    fn a_non_advancing_sample_clock_breaks_regularity() {
        let mut m = FreshnessMonitor::default();
        m.on_packet(End::Red, 100_000, 112_000);
        m.on_packet(End::Red, 100_000, 162_000);
        m.on_packet(End::Red, 150_000, 212_000);
        assert_eq!(
            m.age_us(End::Red, 212_000),
            None,
            "regularity was broken, no baseline yet"
        );
    }
}
