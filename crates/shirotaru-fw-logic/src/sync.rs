//! Follower clock synchronisation from master beacons (plan.md §3.3).

use heapless::Deque;
use shirotaru_proto::SyncQuality;

use crate::US_PER_S;

/// Beacons used for the fit.
const WINDOW: usize = 10;
/// Beacons needed before timestamps can be converted.
const LOCK_COUNT: usize = 2;
/// A beacon further than this from the fit is treated as delayed.
const OUTLIER_US: u64 = 3_000;
/// Consecutive outliers that mean the fit itself is wrong.
const MAX_OUTLIERS: u8 = 3;
/// Larger slopes than this are not crystal drift.
const MAX_SKEW_PPM: i128 = 500;
/// Without a beacon for this long, packets are marked degraded.
pub const DEGRADED_AFTER_US: u64 = 5 * US_PER_S;
/// Without a beacon for this long, the follower goes to sleep.
pub const LOST_AFTER_US: u64 = 10 * US_PER_S;

#[derive(Debug, Clone, Copy)]
struct Point {
    local_us: u64,
    /// `master - local`.
    offset_us: i64,
}

/// Offset and skew estimator.
#[derive(Debug)]
pub struct SyncEstimator {
    window: Deque<Point, WINDOW>,
    last: Option<(u32, u64)>,
    last_rx_us: Option<u64>,
    missed: u32,
    residual_us: i32,
    outliers: u8,
}

impl Default for SyncEstimator {
    fn default() -> Self {
        Self::new()
    }
}

impl SyncEstimator {
    /// Not locked.
    pub const fn new() -> Self {
        Self {
            window: Deque::new(),
            last: None,
            last_rx_us: None,
            missed: 0,
            residual_us: 0,
            outliers: 0,
        }
    }

    /// Feeds one beacon received at `local_rx_us`.
    pub fn beacon(&mut self, counter: u32, master_us: u64, local_rx_us: u64) {
        if let Some((last_counter, last_master)) = self.last {
            if counter == last_counter && master_us == last_master {
                return;
            }
            if counter <= last_counter || master_us <= last_master {
                // The master rebooted.
                self.window.clear();
                self.outliers = 0;
            } else {
                self.missed = self.missed.saturating_add(counter - last_counter - 1);
            }
        }
        self.last = Some((counter, master_us));
        self.last_rx_us = Some(local_rx_us);

        let offset_us = (i128::from(master_us) - i128::from(local_rx_us)) as i64;
        if let Some(predicted) = self.offset_at(local_rx_us) {
            let residual = offset_us.saturating_sub(predicted);
            self.residual_us = residual.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            if self.window.len() > LOCK_COUNT && residual.unsigned_abs() > OUTLIER_US {
                self.outliers += 1;
                if self.outliers < MAX_OUTLIERS {
                    return;
                }
                self.window.clear();
            }
        }
        self.outliers = 0;
        if self.window.is_full() {
            self.window.pop_front();
        }
        let _ = self.window.push_back(Point {
            local_us: local_rx_us,
            offset_us,
        });
    }

    /// Fitted offset at a local time; offset-only with a single point.
    fn offset_at(&self, local_us: u64) -> Option<i64> {
        let first = *self.window.front()?;
        let n = self.window.len() as i128;
        let (mut sx, mut sy, mut sxx, mut sxy) = (0i128, 0i128, 0i128, 0i128);
        for p in &self.window {
            let x = i128::from(p.local_us) - i128::from(first.local_us);
            let y = i128::from(p.offset_us) - i128::from(first.offset_us);
            sx += x;
            sy += y;
            sxx += x * x;
            sxy += x * y;
        }
        let den = n * sxx - sx * sx;
        let num = n * sxy - sx * sy;
        let sane = den > 0 && num.abs() * 1_000_000 <= den * MAX_SKEW_PPM;
        let y = if sane {
            let x = i128::from(local_us) - i128::from(first.local_us);
            (sy * den + num * (n * x - sx)) / (n * den)
        } else {
            sy / n
        };
        Some((i128::from(first.offset_us) + y) as i64)
    }

    /// `true` once timestamps can be converted.
    pub fn is_locked(&self) -> bool {
        self.window.len() >= LOCK_COUNT
    }

    /// Converts a local time to the master timebase.
    pub fn to_master(&self, local_us: u64) -> Option<u64> {
        if !self.is_locked() {
            return None;
        }
        let offset = self.offset_at(local_us)?;
        Some(local_us.saturating_add_signed(offset))
    }

    fn silence_us(&self, now_us: u64) -> Option<u64> {
        self.last_rx_us.map(|t| now_us.saturating_sub(t))
    }

    /// Flag for packets produced now.
    pub fn quality(&self, now_us: u64) -> SyncQuality {
        match self.silence_us(now_us) {
            Some(s) if s <= DEGRADED_AFTER_US => SyncQuality::Ok,
            _ => SyncQuality::Degraded,
        }
    }

    /// Time since the last beacon, or since `since_us` if none arrived.
    pub fn silent_for_us(&self, since_us: u64, now_us: u64) -> u64 {
        now_us.saturating_sub(self.last_rx_us.unwrap_or(since_us))
    }

    /// Beacons missed since boot.
    pub const fn missed_beacons(&self) -> u32 {
        self.missed
    }

    /// Residual of the latest beacon.
    pub const fn residual_us(&self) -> i32 {
        self.residual_us
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follower clock: `ppm` fast, started `offset` µs after the master.
    fn local(master_us: u64, ppm: i64, offset: u64) -> u64 {
        let since = master_us as i64;
        (since + since * ppm / 1_000_000) as u64 - offset
    }

    fn feed(s: &mut SyncEstimator, range: core::ops::Range<u32>, ppm: i64) {
        for i in range {
            let master = 20_000_000 + u64::from(i) * US_PER_S;
            s.beacon(i, master, local(master, ppm, 4_000_000));
        }
    }

    #[test]
    fn locks_and_tracks_skew_below_1_ms() {
        let mut s = SyncEstimator::default();
        assert_eq!(s.to_master(0), None);
        assert_eq!(s.quality(0), SyncQuality::Degraded);
        assert_eq!(s.silent_for_us(100, 600), 500);
        feed(&mut s, 0..1, 20);
        assert!(!s.is_locked());
        feed(&mut s, 1..30, 20);
        // 3 s after the last beacon.
        let master = 20_000_000 + 32 * US_PER_S;
        let mapped = s.to_master(local(master, 20, 4_000_000)).unwrap();
        assert!(
            mapped.abs_diff(master) < 10,
            "error {}",
            mapped.abs_diff(master)
        );
        assert_eq!(s.missed_beacons(), 0);
        assert!(s.residual_us().abs() < 10);
    }

    #[test]
    fn quality_and_silence() {
        let mut s = SyncEstimator::new();
        s.beacon(0, 1_000_000, 500_000);
        assert_eq!(s.quality(5_500_000), SyncQuality::Ok);
        assert_eq!(s.quality(5_500_001), SyncQuality::Degraded);
        assert_eq!(s.silent_for_us(0, 10_500_000), LOST_AFTER_US);
        s.beacon(4, 5_000_000, 4_500_000);
        assert_eq!(s.missed_beacons(), 3);
        s.beacon(4, 5_000_000, 4_600_000); // duplicate
        assert_eq!(s.silent_for_us(0, 4_600_000), 100_000);
    }

    #[test]
    fn delayed_beacons_are_ignored_until_they_persist() {
        let mut s = SyncEstimator::new();
        feed(&mut s, 0..10, 0);
        let probe = 50_000_000;
        let before = s.to_master(probe).unwrap();
        let master = 20_000_000 + 10 * US_PER_S;
        s.beacon(10, master, local(master, 0, 4_000_000) + 20_000);
        assert_eq!(s.to_master(probe), Some(before));
        assert_eq!(s.residual_us(), -20_000);
        // Three in a row: the clock really did jump.
        for i in 11..13u32 {
            let master = 20_000_000 + u64::from(i) * US_PER_S;
            s.beacon(i, master, local(master, 0, 4_000_000) + 20_000);
        }
        assert!(!s.is_locked(), "window restarted");
    }

    #[test]
    fn master_reboot_restarts_the_fit() {
        let mut s = SyncEstimator::new();
        feed(&mut s, 0..5, 0);
        s.beacon(0, 1_000, 90_000_000);
        assert!(!s.is_locked());
        s.beacon(1, 1_001_000, 91_000_000);
        assert_eq!(s.to_master(92_000_000), Some(2_001_000));
    }

    #[test]
    fn absurd_skew_falls_back_to_the_mean_offset() {
        let mut s = SyncEstimator::new();
        s.beacon(0, 10_000_000, 1_000_000);
        s.beacon(1, 11_100_000, 2_000_000); // 100 000 ppm
        assert_eq!(s.to_master(3_000_000), Some(12_050_000));
    }
}
