//! 1S LiPo state-of-charge estimate (plan.md Phase 1).

use shirotaru_proto::BatteryReading;

/// `(millivolts, percent)` points of the discharge curve at rest.
const CURVE: [(u16, u8); 12] = [
    (3000, 0),
    (3300, 5),
    (3600, 10),
    (3700, 20),
    (3750, 30),
    (3790, 40),
    (3830, 50),
    (3870, 60),
    (3920, 70),
    (3980, 80),
    (4060, 90),
    (4200, 100),
];
/// Readings below this mean the divider is not connected.
const ABSENT_MV: u16 = 500;
/// A drop is accepted once it is at least this many points.
const DROP_STEP: u8 = 3;
/// A rise is accepted once it is at least this many points.
const RISE_STEP: u8 = 5;
/// Ratio of the 100 kΩ / 100 kΩ divider.
const DIVIDER_RATIO: u32 = 2;

/// Piecewise-linear state of charge for a cell voltage.
pub fn soc_from_mv(mv: u16) -> u8 {
    if mv <= CURVE[0].0 {
        return CURVE[0].1;
    }
    for pair in CURVE.windows(2) {
        let (lo_mv, lo_pct) = pair[0];
        let (hi_mv, hi_pct) = pair[1];
        if mv <= hi_mv {
            let span = u32::from(hi_mv - lo_mv);
            let part = u32::from(mv - lo_mv) * u32::from(hi_pct - lo_pct);
            return lo_pct + ((part + span / 2) / span) as u8;
        }
    }
    100
}

/// Cell voltage from calibrated ADC pin readings in millivolts, or `None`
/// without samples.
pub fn cell_mv(pin_mv: &[u16]) -> Option<u16> {
    if pin_mv.is_empty() {
        return None;
    }
    let sum: u32 = pin_mv.iter().map(|&v| u32::from(v)).sum();
    let average = (sum + pin_mv.len() as u32 / 2) / pin_mv.len() as u32;
    Some((average * DIVIDER_RATIO).min(u32::from(u16::MAX)) as u16)
}

/// Holds the reported state of charge steady against radio-burst droop.
#[derive(Debug, Clone, Default)]
pub struct BatteryEstimator {
    reported: Option<u8>,
}

impl BatteryEstimator {
    /// No reading yet.
    pub const fn new() -> Self {
        Self { reported: None }
    }

    /// Feeds a cell voltage.
    pub fn update(&mut self, mv: u16) -> Option<BatteryReading> {
        if mv < ABSENT_MV {
            self.reported = None;
            return None;
        }
        let soc = soc_from_mv(mv);
        let held = match self.reported {
            None => soc,
            Some(old) if soc.saturating_add(DROP_STEP) <= old => soc,
            Some(old) if old.saturating_add(RISE_STEP) <= soc => soc,
            Some(old) => old,
        };
        self.reported = Some(held);
        Some(BatteryReading {
            millivolts: mv,
            soc_pct: held,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_is_monotonic_and_bounded() {
        assert_eq!(soc_from_mv(0), 0);
        assert_eq!(soc_from_mv(3000), 0);
        assert_eq!(soc_from_mv(3150), 3);
        assert_eq!(soc_from_mv(3830), 50);
        assert_eq!(soc_from_mv(4200), 100);
        assert_eq!(soc_from_mv(4300), 100);
        let mut last = 0;
        for mv in (2900..4300).step_by(5) {
            assert!(soc_from_mv(mv) >= last);
            last = soc_from_mv(mv);
        }
    }

    #[test]
    fn averages_and_undoes_the_divider() {
        assert_eq!(cell_mv(&[]), None);
        assert_eq!(cell_mv(&[1999, 2000, 2000, 2001]), Some(4000));
        assert_eq!(cell_mv(&[u16::MAX]), Some(u16::MAX));
    }

    #[test]
    fn hysteresis_ignores_small_changes() {
        let mut e = BatteryEstimator::default();
        assert_eq!(e.update(3830).unwrap().soc_pct, 50);
        let droop = e.update(3822).unwrap();
        assert_eq!((droop.millivolts, droop.soc_pct), (3822, 50));
        assert_eq!(e.update(3815).unwrap().soc_pct, 46);
        assert_eq!(e.update(3830).unwrap().soc_pct, 46, "small rise held");
        assert_eq!(e.update(3980).unwrap().soc_pct, 80);
        assert_eq!(e.update(100), None);
        assert_eq!(BatteryEstimator::new().update(3700).unwrap().soc_pct, 20);
    }
}
