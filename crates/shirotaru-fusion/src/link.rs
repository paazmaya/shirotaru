//! Client side of the reliability rules: shared per-end sequence tracking,
//! de-duplication, gap handling and the cumulative `Ack` (plan.md §3.2).

use std::collections::BTreeSet;

use shirotaru_proto::{Ack, End, Gap};

/// Out-of-order sequence numbers remembered per end.
const MAX_PENDING: usize = 4096;

/// Whether a packet was seen before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// First time: process it.
    New,
    /// A retransmission: ignore it.
    Duplicate,
}

#[derive(Debug, Clone, Default)]
struct EndState {
    contiguous: Option<u32>,
    pending: BTreeSet<u32>,
}

impl EndState {
    fn absorb(&mut self) {
        while let Some(c) = self.contiguous {
            if self.pending.remove(&(c + 1)) {
                self.contiguous = Some(c + 1);
            } else {
                break;
            }
        }
    }

    fn on_packet(&mut self, seq: u32) -> Seen {
        let Some(c) = self.contiguous else {
            // The first packet of a session anchors the counter: earlier
            // numbers belong to data this session never asked for.
            self.contiguous = Some(seq);
            return Seen::New;
        };
        if seq <= c {
            return Seen::Duplicate;
        }
        if seq == c + 1 {
            self.contiguous = Some(seq);
            self.absorb();
            return Seen::New;
        }
        if self.pending.contains(&seq) {
            return Seen::Duplicate;
        }
        if self.pending.len() >= MAX_PENDING {
            // Give up on the oldest hole rather than grow without bound.
            if let Some(&first) = self.pending.iter().next() {
                self.pending.remove(&first);
                self.contiguous = Some(first);
                self.absorb();
            }
        }
        self.pending.insert(seq);
        Seen::New
    }

    fn on_gap(&mut self, start: u32, end: u32) {
        let Some(c) = self.contiguous else {
            self.contiguous = Some(end);
            return;
        };
        if end <= c || start > c.saturating_add(1) {
            // Wholly old, or a hole beyond the next number: remember the
            // numbers as received so they cannot block the counter later.
            if end > c && end - start < MAX_PENDING as u32 {
                self.pending.extend(start..=end);
                self.absorb();
            }
            return;
        }
        self.contiguous = Some(end);
        self.pending.retain(|s| *s > end);
        self.absorb();
    }
}

/// Tracks what has been received from the gateway.
#[derive(Debug, Clone, Default)]
pub struct AckTracker {
    boot_id: Option<u32>,
    ends: [EndState; 2],
}

impl AckTracker {
    /// A tracker that has seen nothing.
    pub fn new() -> Self {
        AckTracker::default()
    }

    /// The boot the numbers belong to.
    pub fn boot_id(&self) -> Option<u32> {
        self.boot_id
    }

    /// Records the boot of a `DeviceInfo`. A different boot clears all
    /// sequence state; returns whether it did.
    pub fn on_boot(&mut self, boot_id: u32) -> bool {
        let changed = self.boot_id.is_some_and(|b| b != boot_id);
        if changed {
            self.ends = Default::default();
        }
        self.boot_id = Some(boot_id);
        changed
    }

    /// Registers a packet of either kind (they share the counter).
    pub fn on_packet(&mut self, end: End, seq: u32) -> Seen {
        self.ends[end.index()].on_packet(seq)
    }

    /// Registers a `Gap`: the numbers will never arrive.
    pub fn on_gap(&mut self, gap: &Gap) {
        self.ends[gap.end.index()].on_gap(gap.start_seq, gap.end_seq);
    }

    /// Highest contiguous number received for `end`.
    pub fn contiguous(&self, end: End) -> Option<u32> {
        self.ends[end.index()].contiguous
    }

    /// The cumulative `Ack` to send (about every 500 ms), once the boot is
    /// known.
    pub fn ack(&self, nonce: u32) -> Option<Ack> {
        Some(Ack {
            nonce,
            boot_id: self.boot_id?,
            red: self.contiguous(End::Red),
            blue: self.contiguous(End::Blue),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_order_packets_advance_the_counter() {
        let mut t = AckTracker::new();
        assert!(t.ack(1).is_none(), "no boot yet");
        t.on_boot(7);
        assert_eq!(t.ack(1).unwrap().red, None);
        for seq in 0..5 {
            assert_eq!(t.on_packet(End::Red, seq), Seen::New);
        }
        assert_eq!(t.contiguous(End::Red), Some(4));
        assert_eq!(t.contiguous(End::Blue), None);
        let ack = t.ack(99).unwrap();
        assert_eq!(
            (ack.nonce, ack.boot_id, ack.red, ack.blue),
            (99, 7, Some(4), None)
        );
        assert_eq!(t.boot_id(), Some(7));
    }

    #[test]
    fn duplicates_and_reordering_are_handled() {
        let mut t = AckTracker::new();
        assert_eq!(t.on_packet(End::Blue, 0), Seen::New);
        assert_eq!(t.on_packet(End::Blue, 0), Seen::Duplicate);
        assert_eq!(t.on_packet(End::Blue, 3), Seen::New);
        assert_eq!(t.on_packet(End::Blue, 3), Seen::Duplicate);
        assert_eq!(t.contiguous(End::Blue), Some(0), "1 and 2 are missing");
        assert_eq!(t.on_packet(End::Blue, 2), Seen::New);
        assert_eq!(t.on_packet(End::Blue, 1), Seen::New);
        assert_eq!(t.contiguous(End::Blue), Some(3), "the hole closed");
        assert_eq!(t.on_packet(End::Blue, 2), Seen::Duplicate);
        // Ends are independent.
        assert_eq!(t.on_packet(End::Red, 0), Seen::New);
    }

    #[test]
    fn the_first_packet_anchors_a_session_that_joins_mid_boot() {
        let mut t = AckTracker::new();
        assert_eq!(t.on_packet(End::Red, 500), Seen::New);
        assert_eq!(t.on_packet(End::Red, 501), Seen::New);
        assert_eq!(t.contiguous(End::Red), Some(501));
        assert_eq!(t.on_packet(End::Red, 499), Seen::Duplicate);
    }

    #[test]
    fn a_new_boot_resets_everything() {
        let mut t = AckTracker::new();
        assert!(!t.on_boot(1));
        t.on_packet(End::Red, 0);
        t.on_packet(End::Red, 1);
        assert!(!t.on_boot(1), "the same boot keeps its state");
        assert_eq!(t.contiguous(End::Red), Some(1));
        assert!(t.on_boot(2));
        assert_eq!(t.contiguous(End::Red), None);
        assert_eq!(
            t.on_packet(End::Red, 0),
            Seen::New,
            "sequence numbers restart"
        );
        assert_eq!(t.ack(5).unwrap().boot_id, 2);
    }

    #[test]
    fn gaps_let_the_counter_skip_lost_numbers() {
        let mut t = AckTracker::new();
        t.on_packet(End::Red, 0);
        t.on_packet(End::Red, 1);
        t.on_gap(&Gap {
            end: End::Red,
            start_seq: 2,
            end_seq: 5,
        });
        assert_eq!(t.contiguous(End::Red), Some(5));
        assert_eq!(t.on_packet(End::Red, 6), Seen::New);
        assert_eq!(t.contiguous(End::Red), Some(6));
        // A gap that is already behind us changes nothing.
        t.on_gap(&Gap {
            end: End::Red,
            start_seq: 1,
            end_seq: 3,
        });
        assert_eq!(t.contiguous(End::Red), Some(6));
        // A gap announced before the packets in front of it.
        t.on_packet(End::Red, 12);
        t.on_gap(&Gap {
            end: End::Red,
            start_seq: 8,
            end_seq: 11,
        });
        assert_eq!(t.contiguous(End::Red), Some(6), "7 is still outstanding");
        t.on_packet(End::Red, 7);
        assert_eq!(t.contiguous(End::Red), Some(12));
        // A gap that arrives first anchors the counter.
        let mut fresh = AckTracker::new();
        fresh.on_gap(&Gap {
            end: End::Blue,
            start_seq: 0,
            end_seq: 9,
        });
        assert_eq!(fresh.contiguous(End::Blue), Some(9));
        // An absurdly large far-ahead gap is ignored instead of exploding.
        let mut big = AckTracker::new();
        big.on_packet(End::Red, 0);
        big.on_gap(&Gap {
            end: End::Red,
            start_seq: 10,
            end_seq: 1_000_000,
        });
        assert_eq!(big.contiguous(End::Red), Some(0));
        // A gap overlapping pending numbers drops them.
        let mut over = AckTracker::new();
        over.on_packet(End::Red, 0);
        over.on_packet(End::Red, 4);
        over.on_gap(&Gap {
            end: End::Red,
            start_seq: 1,
            end_seq: 3,
        });
        assert_eq!(over.contiguous(End::Red), Some(4));
    }

    #[test]
    fn the_pending_set_is_bounded() {
        let mut t = AckTracker::new();
        t.on_packet(End::Red, 0);
        for k in 0..(MAX_PENDING as u32 + 10) {
            t.on_packet(End::Red, 2 + 2 * k);
        }
        assert!(t.ends[0].pending.len() <= MAX_PENDING);
        assert!(
            t.contiguous(End::Red).unwrap() > 0,
            "the oldest hole was given up"
        );
    }
}
