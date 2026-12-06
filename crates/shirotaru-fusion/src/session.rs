//! In-memory session data: calibrated rows, the common ground between the
//! binary `.sbo` file, the CSV exchange format and the fusion pipeline.

use shirotaru_proto::End;
use thiserror::Error;

/// Marker rows of the CSV `event` column (plan.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// Session-zero: heading and reference field captured.
    SessionZero,
    /// Re-zero during a session.
    ReZero,
    /// Stick button went down.
    PressStart,
    /// Stick button came up.
    PressEnd,
    /// Data is missing from here.
    GapStart,
    /// Data is present again.
    GapEnd,
}

impl EventKind {
    /// Every kind, in CSV declaration order.
    pub const ALL: [EventKind; 6] = [
        EventKind::SessionZero,
        EventKind::ReZero,
        EventKind::PressStart,
        EventKind::PressEnd,
        EventKind::GapStart,
        EventKind::GapEnd,
    ];

    /// The CSV spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            EventKind::SessionZero => "session_zero",
            EventKind::ReZero => "re_zero",
            EventKind::PressStart => "press_start",
            EventKind::PressEnd => "press_end",
            EventKind::GapStart => "gap_start",
            EventKind::GapEnd => "gap_end",
        }
    }

    /// Parses the CSV spelling.
    pub fn parse(s: &str) -> Option<EventKind> {
        EventKind::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

/// One IMU sample in the calibrated body frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImuRow {
    /// Microseconds since session-zero, gateway timebase.
    pub t_us: i64,
    /// Source end.
    pub end: End,
    /// Raw counts in wire order `[gx, gy, gz, ax, ay, az]`, when known.
    pub raw: Option<[i16; 6]>,
    /// Specific force, m/s².
    pub accel: [f64; 3],
    /// Angular rate, rad/s.
    pub gyro: [f64; 3],
    /// A channel was at full scale.
    pub clipped: bool,
}

/// One magnetometer sample in the calibrated body frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MagRow {
    /// Microseconds since session-zero, gateway timebase.
    pub t_us: i64,
    /// Source end.
    pub end: End,
    /// Raw counts `[mx, my, mz]`, when known.
    pub raw: Option<[i16; 3]>,
    /// Calibrated field, µT.
    pub field_ut: [f64; 3],
    /// The chip reported overflow.
    pub overflow: bool,
}

/// A marker row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventRow {
    /// Microseconds since session-zero.
    pub t_us: i64,
    /// What happened.
    pub kind: EventKind,
}

/// A stream whose timestamps are not strictly increasing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("timestamps of the {stream} stream of the {end} are not strictly increasing at {t_us} µs")]
pub struct NonMonotonic {
    /// `imu` or `magnetometer`.
    pub stream: &'static str,
    /// Which end.
    pub end: &'static str,
    /// Offending timestamp.
    pub t_us: i64,
}

/// All rows of one session, each list sorted by time.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionData {
    /// IMU rows of both ends, interleaved by time.
    pub imu: Vec<ImuRow>,
    /// Magnetometer rows of both ends, interleaved by time.
    pub mag: Vec<MagRow>,
    /// Marker rows.
    pub events: Vec<EventRow>,
}

impl SessionData {
    /// No rows.
    pub fn is_empty(&self) -> bool {
        self.imu.is_empty() && self.mag.is_empty() && self.events.is_empty()
    }

    /// Time of the first and last row of any kind.
    pub fn span_us(&self) -> Option<(i64, i64)> {
        let times = self
            .imu
            .iter()
            .map(|r| r.t_us)
            .chain(self.mag.iter().map(|r| r.t_us))
            .chain(self.events.iter().map(|r| r.t_us));
        times.fold(None, |acc, t| match acc {
            None => Some((t, t)),
            Some((lo, hi)) => Some((lo.min(t), hi.max(t))),
        })
    }

    /// IMU rows of one end.
    pub fn imu_of(&self, end: End) -> impl Iterator<Item = &ImuRow> {
        self.imu.iter().filter(move |r| r.end == end)
    }

    /// Magnetometer rows of one end.
    pub fn mag_of(&self, end: End) -> impl Iterator<Item = &MagRow> {
        self.mag.iter().filter(move |r| r.end == end)
    }

    /// Whether any IMU or magnetometer row exists for `end`.
    pub fn has_end(&self, end: End) -> bool {
        self.imu_of(end).next().is_some()
    }

    /// Intervals between `gap_start` and `gap_end` events. An unterminated
    /// gap extends to the end of the session.
    pub fn gap_intervals(&self) -> Vec<(i64, i64)> {
        let mut out = Vec::new();
        let mut open: Option<i64> = None;
        for e in &self.events {
            match e.kind {
                EventKind::GapStart => {
                    open.get_or_insert(e.t_us);
                }
                EventKind::GapEnd => {
                    if let Some(start) = open.take() {
                        out.push((start, e.t_us));
                    }
                }
                _ => {}
            }
        }
        if let (Some(start), Some((_, last))) = (open, self.span_us()) {
            out.push((start, last.max(start)));
        }
        out
    }

    /// Times of events of one kind.
    pub fn event_times(&self, kind: EventKind) -> Vec<i64> {
        self.events
            .iter()
            .filter(|e| e.kind == kind)
            .map(|e| e.t_us)
            .collect()
    }

    /// Checks that each (stream, end) has strictly increasing timestamps.
    pub fn check_monotonic(&self) -> Result<(), NonMonotonic> {
        for end in End::ALL {
            let name = if end == End::Red {
                "red end"
            } else {
                "blue end"
            };
            let mut last: Option<i64> = None;
            for r in self.imu_of(end) {
                if last.is_some_and(|l| r.t_us <= l) {
                    return Err(NonMonotonic {
                        stream: "imu",
                        end: name,
                        t_us: r.t_us,
                    });
                }
                last = Some(r.t_us);
            }
            let mut last: Option<i64> = None;
            for r in self.mag_of(end) {
                if last.is_some_and(|l| r.t_us <= l) {
                    return Err(NonMonotonic {
                        stream: "magnetometer",
                        end: name,
                        t_us: r.t_us,
                    });
                }
                last = Some(r.t_us);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    pub fn imu(t_us: i64, end: End, v: f64) -> ImuRow {
        ImuRow {
            t_us,
            end,
            raw: Some([v as i16, 0, 0, 0, 0, 2048]),
            accel: [0.0, 0.0, v],
            gyro: [v, 0.0, 0.0],
            clipped: false,
        }
    }

    pub fn mag(t_us: i64, end: End, v: f64) -> MagRow {
        MagRow {
            t_us,
            end,
            raw: Some([v as i16, 1, -1]),
            field_ut: [v, 1.0, -1.0],
            overflow: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use super::*;

    #[test]
    fn event_names_round_trip() {
        for kind in EventKind::ALL {
            assert_eq!(EventKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(EventKind::parse("nope"), None);
    }

    #[test]
    fn span_and_selectors() {
        let mut s = SessionData::default();
        assert!(s.is_empty());
        assert_eq!(s.span_us(), None);
        s.imu.push(imu(10, End::Red, 1.0));
        s.imu.push(imu(20, End::Blue, 1.0));
        s.mag.push(mag(5, End::Red, 1.0));
        s.events.push(EventRow {
            t_us: 30,
            kind: EventKind::PressStart,
        });
        assert!(!s.is_empty());
        assert_eq!(s.span_us(), Some((5, 30)));
        assert_eq!(s.imu_of(End::Blue).count(), 1);
        assert_eq!(s.mag_of(End::Red).count(), 1);
        assert!(s.has_end(End::Red));
        assert_eq!(s.event_times(EventKind::PressStart), vec![30]);
        assert!(s.event_times(EventKind::ReZero).is_empty());
    }

    #[test]
    fn gap_intervals_pair_up_and_close_at_the_end() {
        let mut s = SessionData::default();
        s.imu.push(imu(100, End::Red, 0.0));
        for (t, kind) in [
            (10, EventKind::GapStart),
            (20, EventKind::GapStart),
            (30, EventKind::GapEnd),
            (40, EventKind::GapEnd),
            (50, EventKind::GapStart),
        ] {
            s.events.push(EventRow { t_us: t, kind });
        }
        assert_eq!(s.gap_intervals(), vec![(10, 30), (50, 100)]);
        let closed = SessionData::default();
        assert!(closed.gap_intervals().is_empty());
    }

    #[test]
    fn monotonic_check_names_the_stream() {
        let mut s = SessionData::default();
        s.imu.push(imu(10, End::Red, 0.0));
        s.imu.push(imu(10, End::Blue, 0.0));
        s.mag.push(mag(10, End::Red, 0.0));
        s.mag.push(mag(20, End::Red, 0.0));
        assert!(s.check_monotonic().is_ok());
        s.imu.push(imu(10, End::Red, 0.0));
        let err = s.check_monotonic().unwrap_err();
        assert_eq!(err.stream, "imu");
        assert_eq!(err.end, "red end");
        assert!(err.to_string().contains("not strictly increasing"));
        s.imu.pop();
        s.mag.push(mag(15, End::Red, 0.0));
        let err = s.check_monotonic().unwrap_err();
        assert_eq!((err.stream, err.t_us), ("magnetometer", 15));
        let mut blue = SessionData::default();
        blue.imu.push(imu(5, End::Blue, 0.0));
        blue.imu.push(imu(4, End::Blue, 0.0));
        assert_eq!(blue.check_monotonic().unwrap_err().end, "blue end");
    }
}
