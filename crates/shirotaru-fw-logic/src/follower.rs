//! Master-side admission of follower data (`paired`).
//!
//! The follower numbers its own packets and may reboot independently of the
//! gateway. The gateway therefore assigns its own blue `seq` and only uses the
//! follower's numbers to find losses and duplicates.

/// What to do with a follower packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admit {
    /// Store it, after skipping `lost` gateway sequence numbers.
    Store {
        /// Packets lost between the previous one and this one.
        lost: u32,
    },
    /// Already stored.
    Duplicate,
}

/// Tracks the follower's sequence numbers.
#[derive(Debug, Clone, Default)]
pub struct FollowerBridge {
    mac: Option<[u8; 6]>,
    next: Option<u32>,
    newest_t_us: u64,
}

impl FollowerBridge {
    /// No follower seen.
    pub const fn new() -> Self {
        Self {
            mac: None,
            next: None,
            newest_t_us: 0,
        }
    }

    /// MAC of the follower, once known.
    pub const fn mac(&self) -> Option<[u8; 6]> {
        self.mac
    }

    /// Learns the follower from a `FollowerInfo` or a packet. A different MAC
    /// (replaced board) restarts the tracking.
    pub fn learn(&mut self, mac: [u8; 6]) {
        if self.mac != Some(mac) {
            self.mac = Some(mac);
            self.next = None;
            self.newest_t_us = 0;
        }
    }

    /// `true` if frames without a stick ID may be accepted from `mac`.
    pub fn is_follower(&self, mac: [u8; 6]) -> bool {
        self.mac == Some(mac)
    }

    /// Decides about a data packet with the follower's `seq`.
    pub fn packet(&mut self, seq: u32, t_us: u64) -> Admit {
        let lost = match self.next {
            None => 0,
            Some(next) if seq >= next => seq - next,
            // A lower number with newer data means the follower restarted.
            Some(_) if t_us > self.newest_t_us => 0,
            Some(_) => return Admit::Duplicate,
        };
        self.next = Some(seq.saturating_add(1));
        self.newest_t_us = self.newest_t_us.max(t_us);
        Admit::Store { lost }
    }

    /// Applies a follower `Gap`; returns how many numbers to skip.
    pub fn gap(&mut self, end_seq: u32) -> u32 {
        match self.next {
            Some(next) if end_seq >= next => {
                self.next = Some(end_seq.saturating_add(1));
                end_seq - next + 1
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_losses_and_drops_duplicates() {
        let mut b = FollowerBridge::default();
        assert_eq!(b.packet(500, 1_000), Admit::Store { lost: 0 });
        assert_eq!(b.packet(501, 1_100), Admit::Store { lost: 0 });
        assert_eq!(b.packet(501, 1_100), Admit::Duplicate);
        assert_eq!(b.packet(500, 1_000), Admit::Duplicate);
        assert_eq!(b.packet(505, 1_500), Admit::Store { lost: 3 });
    }

    #[test]
    fn follower_gap_is_not_counted_twice() {
        let mut b = FollowerBridge::new();
        assert_eq!(b.gap(9), 0, "nothing to compare with yet");
        b.packet(0, 10);
        assert_eq!(b.gap(4), 4);
        assert_eq!(b.gap(4), 0);
        assert_eq!(b.packet(5, 60), Admit::Store { lost: 0 });
    }

    #[test]
    fn reboot_and_replacement_restart_numbering() {
        let mut b = FollowerBridge::new();
        b.learn([1; 6]);
        assert!(b.is_follower([1; 6]));
        assert!(!b.is_follower([2; 6]));
        b.packet(100, 5_000);
        assert_eq!(b.packet(0, 9_000), Admit::Store { lost: 0 }, "rebooted");
        assert_eq!(b.packet(1, 9_100), Admit::Store { lost: 0 });
        b.learn([1; 6]);
        assert_eq!(b.packet(3, 9_300), Admit::Store { lost: 1 }, "same board");
        b.learn([2; 6]);
        assert_eq!(b.mac(), Some([2; 6]));
        assert_eq!(b.packet(0, 100), Admit::Store { lost: 0 });
    }
}
