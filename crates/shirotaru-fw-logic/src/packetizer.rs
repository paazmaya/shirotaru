//! Groups raw samples into packet-sized batches with timestamps.

use heapless::Vec;
use shirotaru_proto::{End, ImuSample, ImuSamples, MagSample, MagSamples, clip, mag_status};

use crate::timestamp::OdrEstimator;

/// Raw magnitude regarded as full scale.
const CLIP_LIMIT: u16 = 32_760;
/// Estimator window for the IMU FIFO (20 drains ≈ 1 s).
pub const IMU_WINDOW: usize = 20;
/// Estimator window for the magnetometer (50 samples ≈ 1 s).
pub const MAG_WINDOW: usize = 50;

/// An IMU batch that still needs a sequence number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImuBatch {
    /// Source end.
    pub end: End,
    /// Time of the first sample, local clock.
    pub t_us: u64,
    /// Estimated data rate × 100.
    pub odr_hz_x100: u16,
    /// Clipping bitmask.
    pub clipping: u8,
    /// Samples.
    pub samples: ImuSamples,
}

/// A magnetometer batch that still needs a sequence number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MagBatch {
    /// Source end.
    pub end: End,
    /// Time of the first sample, local clock.
    pub t_us: u64,
    /// Estimated data rate × 100.
    pub odr_hz_x100: u16,
    /// Status bitmask.
    pub status: u8,
    /// Samples.
    pub samples: MagSamples,
}

/// Which channels of a sample are at full scale.
pub fn clipping_mask(sample: &ImuSample) -> u8 {
    const BITS: [u8; 6] = [clip::GX, clip::GY, clip::GZ, clip::AX, clip::AY, clip::AZ];
    sample
        .iter()
        .zip(BITS)
        .filter(|(v, _)| v.unsigned_abs() >= CLIP_LIMIT)
        .fold(0, |mask, (_, bit)| mask | bit)
}

/// Samples waiting to fill a batch.
#[derive(Debug)]
struct Pending<const C: usize, const N: usize> {
    samples: Vec<[i16; C], N>,
    first_index: u64,
    flags: u8,
}

impl<const C: usize, const N: usize> Pending<C, N> {
    const fn new() -> Self {
        Self {
            samples: Vec::new(),
            first_index: 0,
            flags: 0,
        }
    }

    /// Adds a sample; returns `true` when the batch reached `size`.
    fn push(&mut self, sample: [i16; C], index: u64, flags: u8, size: usize) -> bool {
        if self.samples.is_empty() {
            self.first_index = index;
        }
        self.flags |= flags;
        // Cannot be full: a batch is taken as soon as it reaches `size <= N`.
        let _ = self.samples.push(sample);
        self.samples.len() >= size.clamp(1, N)
    }

    fn take(&mut self) -> Option<(u64, u8, Vec<[i16; C], N>)> {
        if self.samples.is_empty() {
            return None;
        }
        let out = (
            self.first_index,
            self.flags,
            core::mem::take(&mut self.samples),
        );
        self.flags = 0;
        Some(out)
    }
}

/// Turns FIFO drains of one IMU into [`ImuBatch`]es.
#[derive(Debug)]
pub struct ImuPacketizer {
    end: End,
    estimator: OdrEstimator<IMU_WINDOW>,
    pending: Pending<6, 12>,
    next_index: u64,
    last_t_us: u64,
}

impl ImuPacketizer {
    /// For an IMU running at `odr_hz`.
    pub fn new(end: End, odr_hz: u16) -> Self {
        let odr_x100 = u32::from(odr_hz) * 100;
        let latency_us = 500_000 / u64::from(odr_hz.max(1));
        Self {
            end,
            estimator: OdrEstimator::new(odr_x100, latency_us),
            pending: Pending::new(),
            next_index: 0,
            last_t_us: 0,
        }
    }

    /// Feeds the samples of one drain. `remaining` samples were still in the
    /// FIFO afterwards; `batch_size` is the current packet size.
    pub fn drain(
        &mut self,
        samples: &[ImuSample],
        remaining: u16,
        drained_at_us: u64,
        batch_size: u8,
        mut out: impl FnMut(ImuBatch),
    ) {
        if samples.is_empty() {
            return;
        }
        let newest = self.next_index + samples.len() as u64 - 1 + u64::from(remaining);
        self.estimator.observe(newest, drained_at_us);
        for sample in samples {
            let index = self.next_index;
            self.next_index += 1;
            let full = self.pending.push(
                *sample,
                index,
                clipping_mask(sample),
                usize::from(batch_size),
            );
            if full && let Some(batch) = self.flush() {
                out(batch);
            }
        }
    }

    /// Emits whatever is pending.
    pub fn flush(&mut self) -> Option<ImuBatch> {
        let (first, clipping, samples) = self.pending.take()?;
        let t_us = self
            .estimator
            .time_of(first)
            .unwrap_or(0)
            .max(self.last_t_us + 1);
        self.last_t_us = t_us;
        Some(ImuBatch {
            end: self.end,
            t_us,
            odr_hz_x100: self.estimator.odr_hz_x100().min(u32::from(u16::MAX)) as u16,
            clipping,
            samples,
        })
    }

    /// Call after a FIFO overrun: emits the pending samples and forgets the
    /// timing history, because the sample index is no longer continuous.
    pub fn discontinuity(&mut self) -> Option<ImuBatch> {
        let batch = self.flush();
        self.estimator.reset();
        batch
    }
}

/// Samples per magnetometer packet of `packet_ms` at `odr_hz`.
pub fn mag_batch_size(odr_hz: u8, packet_ms: u16) -> u8 {
    let samples = (u32::from(odr_hz) * u32::from(packet_ms)).div_ceil(1000);
    samples.clamp(1, 8) as u8
}

/// Turns magnetometer polls into [`MagBatch`]es.
#[derive(Debug)]
pub struct MagPacketizer {
    end: End,
    estimator: OdrEstimator<MAG_WINDOW>,
    pending: Pending<3, 8>,
    next_index: u64,
    last_t_us: u64,
    last_poll_us: Option<u64>,
    period_us: u64,
    skipped: u32,
    overflows: u32,
}

impl MagPacketizer {
    /// For a magnetometer at `odr_hz`, polled every `poll_us`.
    pub fn new(end: End, odr_hz: u8, poll_us: u64) -> Self {
        let odr_x100 = u32::from(odr_hz) * 100;
        Self {
            end,
            // The sample is on average half a poll period old.
            estimator: OdrEstimator::new(odr_x100, poll_us / 2),
            pending: Pending::new(),
            next_index: 0,
            last_t_us: 0,
            last_poll_us: None,
            period_us: 1_000_000 / u64::from(odr_hz.max(1)),
            skipped: 0,
            overflows: 0,
        }
    }

    /// Feeds one new sample (a poll that found data ready). `chip_skip` is the
    /// chip's data-skip flag; chips without one are covered by the timing check.
    pub fn sample(
        &mut self,
        raw: MagSample,
        overflow: bool,
        chip_skip: bool,
        polled_at_us: u64,
        batch_size: u8,
    ) -> Option<MagBatch> {
        let late = self
            .last_poll_us
            .is_some_and(|last| polled_at_us.saturating_sub(last) * 2 > self.period_us * 3);
        let skipped = chip_skip || late;
        self.last_poll_us = Some(polled_at_us);
        let mut flags = 0;
        if overflow {
            self.overflows = self.overflows.saturating_add(1);
            flags |= mag_status::OVERFLOW;
        }
        // A skip breaks the sample index: close the batch and restart the fit.
        let mut closed = None;
        if skipped {
            self.skipped = self.skipped.saturating_add(1);
            closed = self.flush();
            self.estimator.reset();
            flags |= mag_status::SKIPPED;
        }
        let index = self.next_index;
        self.next_index += 1;
        self.estimator.observe(index, polled_at_us);
        let full = self
            .pending
            .push(raw, index, flags, usize::from(batch_size));
        // A closed batch wins; the new one is emitted by a later call.
        closed.or_else(|| if full { self.flush() } else { None })
    }

    /// Emits whatever is pending.
    pub fn flush(&mut self) -> Option<MagBatch> {
        let (first, status, samples) = self.pending.take()?;
        let t_us = self
            .estimator
            .time_of(first)
            .unwrap_or(0)
            .max(self.last_t_us + 1);
        self.last_t_us = t_us;
        Some(MagBatch {
            end: self.end,
            t_us,
            odr_hz_x100: self.estimator.odr_hz_x100().min(u32::from(u16::MAX)) as u16,
            status,
            samples,
        })
    }

    /// Samples skipped so far.
    pub const fn skipped(&self) -> u32 {
        self.skipped
    }

    /// Overflows so far.
    pub const fn overflows(&self) -> u32 {
        self.overflows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_imu(p: &mut ImuPacketizer, drains: usize, batch: u8) -> std::vec::Vec<ImuBatch> {
        let mut out = std::vec::Vec::new();
        for k in 0..drains as u64 {
            p.drain(&[[1; 6]; 5], 0, 48_077 * (k + 1), batch, |b| out.push(b));
        }
        out
    }

    #[test]
    fn imu_batches_are_sized_and_evenly_timed() {
        let mut p = ImuPacketizer::new(End::Red, 104);
        let batches = run_imu(&mut p, 20, 10);
        assert_eq!(batches.len(), 10);
        assert!(
            batches
                .iter()
                .all(|b| b.samples.len() == 10 && b.end == End::Red)
        );
        let step = batches[9].t_us - batches[8].t_us;
        assert!((95_000..97_500).contains(&step), "step {step}");
        assert!((10_300..10_500).contains(&batches[9].odr_hz_x100));
    }

    #[test]
    fn imu_flush_discontinuity_and_clipping() {
        let mut p = ImuPacketizer::new(End::Blue, 104);
        p.drain(&[], 0, 10, 10, |_| panic!("empty drain"));
        assert_eq!(p.flush(), None);
        p.drain(&[[i16::MIN, 0, 0, 0, 0, i16::MAX]], 2, 100_000, 10, |_| {});
        let batch = p.discontinuity().unwrap();
        assert_eq!(batch.clipping, clip::GX | clip::AZ);
        assert!(batch.t_us < 100_000);
        // Time never goes backwards, even if the new fit says so.
        p.drain(&[[0; 6]], 0, 50, 10, |_| {});
        assert!(p.flush().unwrap().t_us > batch.t_us);
    }

    #[test]
    fn clipping_covers_each_channel() {
        assert_eq!(clipping_mask(&[0; 6]), 0);
        assert_eq!(clipping_mask(&[32_760; 6]), 0x3F);
        assert_eq!(clipping_mask(&[32_759; 6]), 0);
    }

    #[test]
    fn mag_batch_sizes_follow_rate_and_profile() {
        assert_eq!(mag_batch_size(50, 100), 5);
        assert_eq!(mag_batch_size(50, 50), 3);
        assert_eq!(mag_batch_size(75, 100), 8);
        assert_eq!(mag_batch_size(0, 100), 1);
    }

    #[test]
    fn mag_batches_have_uniform_times() {
        let mut p = MagPacketizer::new(End::Red, 50, 10_000);
        let mut batches = std::vec::Vec::new();
        for k in 0..30u64 {
            // Poll jitter of one period of the 10 ms poll.
            let t = 1_000_000 + k * 20_000 + (k % 2) * 5_000;
            batches.extend(p.sample([k as i16, 0, 0], false, false, t, 5));
        }
        assert_eq!(batches.len(), 6);
        assert_eq!(p.skipped(), 0);
        let step = batches[5].t_us - batches[4].t_us;
        assert!((95_000..105_000).contains(&step), "step {step}");
        assert_eq!(batches[5].status, 0);
        assert!((4_800..5_200).contains(&batches[5].odr_hz_x100));
    }

    #[test]
    fn mag_skips_and_overflows_are_flagged() {
        let mut p = MagPacketizer::new(End::Blue, 50, 10_000);
        assert_eq!(p.sample([1; 3], true, false, 20_000, 5), None);
        // A late poll (> 1.5 periods) closes the open batch.
        let closed = p.sample([2; 3], false, false, 80_000, 5).unwrap();
        assert_eq!(closed.samples.len(), 1);
        assert_eq!(closed.status, mag_status::OVERFLOW);
        // The chip flag does the same.
        let closed = p.sample([3; 3], false, true, 100_000, 5).unwrap();
        assert_eq!(closed.status, mag_status::SKIPPED);
        assert_eq!((p.skipped(), p.overflows()), (2, 1));
        assert_eq!(p.flush().unwrap().status, mag_status::SKIPPED);
        assert_eq!(p.flush(), None);
    }
}
