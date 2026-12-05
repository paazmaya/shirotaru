//! Per-end transmit queue: frame ring plus the ranges that were lost
//! (plan.md §3.2).

use heapless::Vec;

use crate::ring::{FrameRing, TooLarge};

/// Ring size per end. The worst case (`low_latency`, ≈2.5 KB/s per end) then
/// still holds more than the required 15 s.
pub const RING_BYTES_PER_END: usize = 40 * 1024;

const MAX_GAPS: usize = 8;

/// Inclusive range of sequence numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeqRange {
    /// First lost `seq`.
    pub start: u32,
    /// Last lost `seq`.
    pub end: u32,
}

#[derive(Debug, Clone, Copy)]
struct PendingGap {
    range: SeqRange,
    sent: bool,
}

/// Lost ranges that have not been acknowledged yet, sorted by start.
#[derive(Debug)]
pub struct GapSet {
    gaps: Vec<PendingGap, MAX_GAPS>,
}

impl Default for GapSet {
    fn default() -> Self {
        Self::new()
    }
}

impl GapSet {
    /// No gaps.
    pub const fn new() -> Self {
        Self { gaps: Vec::new() }
    }

    /// Records a lost range, merging it with touching ranges. When the set is
    /// full the two closest ranges are merged, which over-reports the loss.
    pub fn add(&mut self, start: u32, end: u32) {
        let mut merged = SeqRange { start, end };
        let mut i = 0;
        while i < self.gaps.len() {
            let other = self.gaps[i].range;
            if other.start <= merged.end.saturating_add(1)
                && merged.start <= other.end.saturating_add(1)
            {
                merged.start = merged.start.min(other.start);
                merged.end = merged.end.max(other.end);
                self.gaps.remove(i);
            } else {
                i += 1;
            }
        }
        if self.gaps.is_full() {
            self.merge_closest();
        }
        let at = self
            .gaps
            .iter()
            .position(|g| g.range.start > merged.start)
            .unwrap_or(self.gaps.len());
        let gap = PendingGap {
            range: merged,
            sent: false,
        };
        // Cannot fail: a slot was freed above.
        let _ = self.gaps.insert(at, gap);
    }

    fn merge_closest(&mut self) {
        let closest = (1..self.gaps.len())
            .min_by_key(|&i| {
                self.gaps[i]
                    .range
                    .start
                    .saturating_sub(self.gaps[i - 1].range.end)
            })
            .unwrap_or(1);
        let removed = self.gaps.remove(closest);
        let target = &mut self.gaps[closest - 1];
        target.range.end = removed.range.end;
        target.sent = false;
    }

    /// Drops everything up to and including `acked`.
    pub fn ack(&mut self, acked: u32) {
        self.gaps.retain(|g| g.range.end > acked);
        for gap in &mut self.gaps {
            if gap.range.start <= acked {
                gap.range.start = acked + 1;
            }
        }
    }

    /// The next range to report.
    pub fn next_unsent(&self) -> Option<SeqRange> {
        self.gaps.iter().find(|g| !g.sent).map(|g| g.range)
    }

    /// Marks the range returned by `next_unsent` as sent.
    pub fn mark_sent(&mut self) {
        if let Some(gap) = self.gaps.iter_mut().find(|g| !g.sent) {
            gap.sent = true;
        }
    }

    /// Report everything again.
    pub fn rewind(&mut self) {
        for gap in &mut self.gaps {
            gap.sent = false;
        }
    }

    /// Forgets all gaps.
    pub fn clear(&mut self) {
        self.gaps.clear();
    }

    /// All unacknowledged ranges.
    pub fn ranges(&self) -> impl Iterator<Item = SeqRange> + '_ {
        self.gaps.iter().map(|g| g.range)
    }
}

/// What to transmit next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outgoing {
    /// Report a lost range.
    Gap(SeqRange),
    /// A buffered frame of `len` bytes was copied into the output buffer.
    Frame {
        /// Its sequence number.
        seq: u32,
        /// Its length.
        len: usize,
    },
}

/// Buffered frames and gaps for one end.
#[derive(Debug)]
pub struct TxQueue<const N: usize> {
    ring: FrameRing<N>,
    gaps: GapSet,
    next_seq: u32,
    dropped: u32,
}

impl<const N: usize> Default for TxQueue<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> TxQueue<N> {
    /// An empty queue whose first sequence number is 0.
    pub const fn new() -> Self {
        Self {
            ring: FrameRing::new(),
            gaps: GapSet::new(),
            next_seq: 0,
            dropped: 0,
        }
    }

    /// The `seq` the next packet of this end must carry.
    pub const fn next_seq(&self) -> u32 {
        self.next_seq
    }

    /// Skips `count` sequence numbers that were lost before reaching this
    /// queue and records them as a gap.
    pub fn skip(&mut self, count: u32) {
        if count == 0 {
            return;
        }
        let start = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(count);
        self.gaps.add(start, self.next_seq - 1);
        self.dropped = self.dropped.saturating_add(count);
    }

    /// Stores the frame that carries [`Self::next_seq`] and advances it.
    pub fn push(&mut self, frame: &[u8]) -> Result<(), TooLarge> {
        let seq = self.next_seq;
        let gaps = &mut self.gaps;
        let dropped = &mut self.dropped;
        self.ring.push(seq, frame, |lost| {
            gaps.add(lost, lost);
            *dropped = dropped.saturating_add(1);
        })?;
        self.next_seq = seq.saturating_add(1);
        Ok(())
    }

    /// Applies a cumulative acknowledgement. Returns `true` if it freed data.
    pub fn ack(&mut self, acked: u32) -> bool {
        // Never trust an acknowledgement beyond what was produced.
        if acked >= self.next_seq {
            return false;
        }
        let before = self.gaps.ranges().next();
        self.gaps.ack(acked);
        self.ring.ack(acked) > 0 || before != self.gaps.ranges().next()
    }

    /// The next item to send, gaps first. A frame longer than `max_len` can
    /// never be delivered on this link and is turned into a gap.
    pub fn next_outgoing(&mut self, out: &mut [u8], max_len: usize) -> Option<Outgoing> {
        loop {
            if let Some(range) = self.gaps.next_unsent() {
                return Some(Outgoing::Gap(range));
            }
            let limit = max_len.min(out.len());
            let (seq, len) = self.ring.peek_unsent(&mut out[..limit])?;
            if len <= limit {
                return Some(Outgoing::Frame { seq, len });
            }
            self.ring.mark_sent();
            self.gaps.add(seq, seq);
            self.dropped = self.dropped.saturating_add(1);
        }
    }

    /// Marks the item returned by `next_outgoing` as sent.
    pub fn mark_sent(&mut self, item: Outgoing) {
        match item {
            Outgoing::Gap(_) => self.gaps.mark_sent(),
            Outgoing::Frame { .. } => self.ring.mark_sent(),
        }
    }

    /// Re-send from the first unacknowledged `seq`.
    pub fn rewind(&mut self) {
        self.ring.rewind();
        self.gaps.rewind();
    }

    /// Discards the backlog; sequence numbers continue.
    pub fn discard(&mut self) {
        self.ring.clear();
        self.gaps.clear();
    }

    /// `true` while frames or gaps are unacknowledged.
    pub fn has_unacked(&self) -> bool {
        !self.ring.is_empty() || self.gaps.ranges().next().is_some()
    }

    /// Packets lost so far.
    pub const fn dropped(&self) -> u32 {
        self.dropped
    }

    /// Highest fill level in percent.
    pub fn high_water_pct(&self) -> u8 {
        self.ring.high_water_pct()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(set: &GapSet) -> std::vec::Vec<(u32, u32)> {
        set.ranges().map(|r| (r.start, r.end)).collect()
    }

    #[test]
    fn gaps_merge_when_touching_and_stay_sorted() {
        let mut set = GapSet::default();
        set.add(10, 12);
        set.add(2, 3);
        set.add(13, 13);
        set.add(4, 4);
        assert_eq!(ranges(&set), [(2, 4), (10, 13)]);
        set.add(0, 20);
        assert_eq!(ranges(&set), [(0, 20)]);
        set.clear();
        assert!(ranges(&set).is_empty());
    }

    #[test]
    fn full_gap_set_over_reports_instead_of_losing() {
        let mut set = GapSet::new();
        for i in 0..8 {
            set.add(i * 10, i * 10);
        }
        set.add(71 + 1, 72);
        assert_eq!(ranges(&set).len(), 8);
        assert_eq!(ranges(&set).last(), Some(&(72, 72)));
        assert!(set.ranges().any(|r| r.end > r.start), "two were merged");
    }

    #[test]
    fn gap_ack_trims() {
        let mut set = GapSet::new();
        set.add(5, 9);
        set.add(20, 21);
        set.ack(6);
        assert_eq!(ranges(&set), [(7, 9), (20, 21)]);
        set.ack(9);
        assert_eq!(ranges(&set), [(20, 21)]);
    }

    #[test]
    fn overflow_produces_a_gap_that_is_resent_until_acked() {
        let mut q: TxQueue<64> = TxQueue::default();
        for _ in 0..10 {
            q.push(&[7; 11]).unwrap();
        }
        // 64 / 16 = 4 records are kept.
        assert_eq!(q.dropped(), 6);
        assert_eq!(q.next_seq(), 10);
        let mut buf = [0u8; 32];
        let gap = q.next_outgoing(&mut buf, 32).unwrap();
        assert_eq!(gap, Outgoing::Gap(SeqRange { start: 0, end: 5 }));
        q.mark_sent(gap);
        let frame = q.next_outgoing(&mut buf, 32).unwrap();
        assert_eq!(frame, Outgoing::Frame { seq: 6, len: 11 });
        q.mark_sent(frame);

        q.rewind();
        assert!(matches!(
            q.next_outgoing(&mut buf, 32),
            Some(Outgoing::Gap(_))
        ));
        assert!(q.ack(5));
        assert_eq!(
            q.next_outgoing(&mut buf, 32),
            Some(Outgoing::Frame { seq: 6, len: 11 })
        );
        assert!(q.has_unacked());
        assert!(q.ack(9));
        assert!(!q.has_unacked());
        assert!(!q.ack(9), "nothing left to free");
        assert!(!q.ack(10), "beyond what was produced");
        assert!(q.high_water_pct() > 90);
    }

    #[test]
    fn skip_records_a_gap_and_oversized_frames_become_gaps() {
        let mut q: TxQueue<128> = TxQueue::new();
        q.skip(0);
        q.skip(3);
        assert_eq!(q.next_seq(), 3);
        q.push(&[1; 20]).unwrap();
        q.push(&[2; 4]).unwrap();
        let mut buf = [0u8; 64];
        let first = q.next_outgoing(&mut buf, 8).unwrap();
        assert_eq!(first, Outgoing::Gap(SeqRange { start: 0, end: 2 }));
        q.mark_sent(first);
        // Frame 3 does not fit 8 bytes: it is reported lost, merged with 0..2.
        let second = q.next_outgoing(&mut buf, 8).unwrap();
        assert_eq!(second, Outgoing::Gap(SeqRange { start: 0, end: 3 }));
        q.mark_sent(second);
        assert_eq!(
            q.next_outgoing(&mut buf, 8),
            Some(Outgoing::Frame { seq: 4, len: 4 })
        );
        assert_eq!(q.dropped(), 4);
        q.discard();
        assert!(!q.has_unacked());
        assert_eq!(q.next_seq(), 5);
        assert_eq!(q.next_outgoing(&mut buf, 64), None);
        assert_eq!(q.push(&[0; 200]), Err(TooLarge));
        assert_eq!(q.next_seq(), 5, "a refused frame consumes no seq");
    }
}
