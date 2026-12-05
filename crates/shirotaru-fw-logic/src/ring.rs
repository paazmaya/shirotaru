//! Statically sized byte ring of sequence-numbered frames.
//!
//! Record layout: `[len: u8][seq: u32 LE][frame: len B]`. Records are appended
//! at the tail, freed from the head by cumulative acknowledgements, and a send
//! cursor walks the unsent ones so they can be replayed after a reconnect.

const HEADER: usize = 5;

/// Ring of frames with `N` bytes of storage.
#[derive(Debug)]
pub struct FrameRing<const N: usize> {
    data: [u8; N],
    head: usize,
    used: usize,
    /// Bytes from the head that have already been sent.
    sent: usize,
    high_water: usize,
}

/// A record could never fit in the ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooLarge;

impl<const N: usize> Default for FrameRing<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> FrameRing<N> {
    /// An empty ring. `const`, so it can live in a `static`.
    pub const fn new() -> Self {
        Self {
            data: [0; N],
            head: 0,
            used: 0,
            sent: 0,
            high_water: 0,
        }
    }

    /// Capacity in bytes.
    pub const fn capacity(&self) -> usize {
        N
    }

    /// Bytes currently held.
    pub const fn used(&self) -> usize {
        self.used
    }

    /// `true` when nothing is buffered.
    pub const fn is_empty(&self) -> bool {
        self.used == 0
    }

    /// Highest fill level so far in percent.
    pub fn high_water_pct(&self) -> u8 {
        (self.high_water * 100 / N.max(1)).min(100) as u8
    }

    fn read(&self, offset: usize, out: &mut [u8]) {
        let start = (self.head + offset) % N;
        let first = out.len().min(N - start);
        out[..first].copy_from_slice(&self.data[start..start + first]);
        let rest = out.len() - first;
        out[first..].copy_from_slice(&self.data[..rest]);
    }

    fn write(&mut self, offset: usize, bytes: &[u8]) {
        let start = (self.head + offset) % N;
        let first = bytes.len().min(N - start);
        self.data[start..start + first].copy_from_slice(&bytes[..first]);
        let rest = bytes.len() - first;
        self.data[..rest].copy_from_slice(&bytes[first..]);
    }

    /// `(frame length, seq)` of the record at `offset` from the head.
    fn header(&self, offset: usize) -> Option<(usize, u32)> {
        if offset >= self.used {
            return None;
        }
        let mut raw = [0u8; HEADER];
        self.read(offset, &mut raw);
        let seq = u32::from_le_bytes([raw[1], raw[2], raw[3], raw[4]]);
        Some((usize::from(raw[0]), seq))
    }

    /// Appends a frame, evicting the oldest records until it fits. Each evicted
    /// `seq` is passed to `evicted`.
    pub fn push(
        &mut self,
        seq: u32,
        frame: &[u8],
        mut evicted: impl FnMut(u32),
    ) -> Result<(), TooLarge> {
        let size = HEADER + frame.len();
        if frame.len() > usize::from(u8::MAX) || size > N {
            return Err(TooLarge);
        }
        while N - self.used < size {
            // The ring is not empty here, because `size` fits an empty ring.
            if let Some(lost) = self.pop() {
                evicted(lost);
            }
        }
        let mut header = [0u8; HEADER];
        header[0] = frame.len() as u8;
        header[1..].copy_from_slice(&seq.to_le_bytes());
        self.write(self.used, &header);
        self.write(self.used + HEADER, frame);
        self.used += size;
        self.high_water = self.high_water.max(self.used);
        Ok(())
    }

    /// Removes the oldest record and returns its `seq`.
    pub fn pop(&mut self) -> Option<u32> {
        let (len, seq) = self.header(0)?;
        let size = HEADER + len;
        self.head = (self.head + size) % N;
        self.used -= size;
        self.sent = self.sent.saturating_sub(size);
        Some(seq)
    }

    /// `seq` of the oldest record.
    pub fn front_seq(&self) -> Option<u32> {
        self.header(0).map(|(_, seq)| seq)
    }

    /// Frees every record with `seq <= acked`. Returns how many were freed.
    pub fn ack(&mut self, acked: u32) -> usize {
        let mut freed = 0;
        while self.front_seq().is_some_and(|seq| seq <= acked) {
            self.pop();
            freed += 1;
        }
        freed
    }

    /// Copies the next unsent frame into `out` without marking it sent.
    /// Returns `(seq, length)`; the length may exceed `out`, in which case
    /// nothing is copied.
    pub fn peek_unsent(&self, out: &mut [u8]) -> Option<(u32, usize)> {
        let (len, seq) = self.header(self.sent)?;
        if len <= out.len() {
            self.read(self.sent + HEADER, &mut out[..len]);
        }
        Some((seq, len))
    }

    /// Advances the send cursor past the frame returned by `peek_unsent`.
    pub fn mark_sent(&mut self) {
        if let Some((len, _)) = self.header(self.sent) {
            self.sent += HEADER + len;
        }
    }

    /// Moves the send cursor back to the oldest unacknowledged record.
    pub fn rewind(&mut self) {
        self.sent = 0;
    }

    /// Drops everything.
    pub fn clear(&mut self) {
        self.head = 0;
        self.used = 0;
        self.sent = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drain<const N: usize>(ring: &mut FrameRing<N>) -> Vec<(u32, Vec<u8>)> {
        let mut out = Vec::new();
        let mut buf = [0u8; 255];
        while let Some((seq, len)) = ring.peek_unsent(&mut buf) {
            out.push((seq, buf[..len].to_vec()));
            ring.mark_sent();
        }
        out
    }

    #[test]
    fn wraps_and_keeps_contents() {
        let mut ring: FrameRing<64> = FrameRing::new();
        let mut evicted = Vec::new();
        for seq in 0..40u32 {
            let frame = vec![seq as u8; 7 + (seq % 5) as usize];
            ring.push(seq, &frame, |s| evicted.push(s)).unwrap();
        }
        let kept = drain(&mut ring);
        assert!(!kept.is_empty());
        for (seq, frame) in &kept {
            assert_eq!(frame, &vec![*seq as u8; 7 + (*seq % 5) as usize]);
        }
        let first_kept = kept[0].0;
        assert_eq!(evicted, (0..first_kept).collect::<Vec<_>>());
        assert!(ring.high_water_pct() > 70);
    }

    #[test]
    fn ack_frees_and_rewind_replays() {
        let mut ring: FrameRing<256> = FrameRing::default();
        assert!(ring.is_empty());
        for seq in 0..5 {
            ring.push(seq, &[seq as u8; 4], |_| panic!("no eviction"))
                .unwrap();
        }
        assert_eq!(drain(&mut ring).len(), 5);
        assert_eq!(drain(&mut ring).len(), 0);
        assert_eq!(ring.ack(1), 2);
        assert_eq!(ring.front_seq(), Some(2));
        ring.rewind();
        let replay: Vec<u32> = drain(&mut ring).iter().map(|r| r.0).collect();
        assert_eq!(replay, [2, 3, 4]);
        assert_eq!(ring.ack(100), 3);
        assert_eq!(ring.used(), 0);
        assert_eq!(ring.pop(), None);
        ring.mark_sent();
        assert_eq!(ring.capacity(), 256);
    }

    #[test]
    fn ack_before_send_keeps_the_cursor_valid() {
        let mut ring: FrameRing<64> = FrameRing::new();
        ring.push(0, &[1], |_| {}).unwrap();
        ring.push(1, &[2], |_| {}).unwrap();
        ring.ack(0);
        assert_eq!(drain(&mut ring), [(1, vec![2])]);
    }

    #[test]
    fn oversized_frames_and_small_buffers() {
        let mut ring: FrameRing<16> = FrameRing::new();
        assert_eq!(ring.push(0, &[0; 12], |_| {}), Err(TooLarge));
        let mut big: FrameRing<1024> = FrameRing::new();
        assert_eq!(big.push(0, &[0; 256], |_| {}), Err(TooLarge));
        ring.push(3, &[9; 8], |_| {}).unwrap();
        assert_eq!(ring.peek_unsent(&mut [0; 2]), Some((3, 8)));
        ring.clear();
        assert!(ring.is_empty());
    }
}
