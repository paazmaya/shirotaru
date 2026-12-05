//! One sensor's polling pipeline: bus recovery, error counting, re-init and
//! packetising (plan.md Phase 1, "bus error recovery").

use shirotaru_fw_logic::health::BusHealth;
use shirotaru_fw_logic::packetizer::{
    ImuBatch, ImuPacketizer, MagBatch, MagPacketizer, mag_batch_size,
};
use shirotaru_proto::{End, IMU_ODR_HZ, ImuSample, MagInfo};

use crate::config::MAG_POLL_US;
use crate::hal::{Clock, ImuRead, MagRead};
use crate::lsm6ds3::MAX_DRAIN;

/// Reads per poll while the FIFO has a backlog.
const MAX_DRAINS_PER_POLL: usize = 4;

/// An IMU and its pipeline.
pub struct ImuChannel<S> {
    sensor: S,
    packetizer: ImuPacketizer,
    health: BusHealth,
    who_am_i: u8,
    overruns: u32,
}

impl<S: ImuRead> ImuChannel<S> {
    /// Pipeline for the IMU at `end`.
    pub fn new(end: End, sensor: S) -> Self {
        Self {
            sensor,
            packetizer: ImuPacketizer::new(end, IMU_ODR_HZ),
            health: BusHealth::new(),
            who_am_i: 0,
            overruns: 0,
        }
    }

    /// `WHO_AM_I` of the detected chip, 0 while none is configured.
    pub const fn who_am_i(&self) -> u8 {
        self.who_am_i
    }

    /// `(bus errors, FIFO overruns)`.
    pub const fn counters(&self) -> (u32, u32) {
        (self.health.errors(), self.overruns)
    }

    /// The driver.
    pub fn sensor(&mut self) -> &mut S {
        &mut self.sensor
    }

    /// Initialises the chip if that has not succeeded yet.
    pub async fn ensure_started(&mut self) -> bool {
        if self.who_am_i == 0 {
            match self.sensor.init().await {
                Ok(chip) => self.who_am_i = chip.who_am_i(),
                Err(_) => {
                    self.health.error();
                    self.sensor.recover().await;
                }
            }
        }
        self.who_am_i != 0
    }

    /// Drains the FIFO and emits full batches.
    pub async fn poll(
        &mut self,
        clock: &impl Clock,
        batch_size: u8,
        mut out: impl FnMut(ImuBatch),
    ) {
        if !self.ensure_started().await {
            return;
        }
        let mut samples: [ImuSample; MAX_DRAIN] = [[0; 6]; MAX_DRAIN];
        for _ in 0..MAX_DRAINS_PER_POLL {
            let drained_at = clock.now_us();
            let result = match self.sensor.drain(&mut samples).await {
                Ok(drain) => Ok(drain),
                Err(_) => {
                    // Bus clear, then one retry.
                    self.health.error();
                    self.sensor.recover().await;
                    self.sensor.drain(&mut samples).await
                }
            };
            let Ok(drain) = result else {
                if self.health.failure() {
                    self.who_am_i = 0;
                    if let Some(batch) = self.packetizer.discontinuity() {
                        out(batch);
                    }
                }
                return;
            };
            self.health.success();
            if drain.overrun {
                self.overruns = self.overruns.saturating_add(1);
                if let Some(batch) = self.packetizer.discontinuity() {
                    out(batch);
                }
            }
            self.packetizer.drain(
                &samples[..drain.count],
                drain.remaining,
                drained_at,
                batch_size,
                &mut out,
            );
            if drain.remaining == 0 || drain.count == 0 {
                return;
            }
        }
    }

    /// Powers the IMU down, or leaves motion wake armed.
    pub async fn shutdown(&mut self, keep_wake: bool) {
        // Best effort: the board is going to sleep either way.
        let _ = if keep_wake {
            self.sensor.arm_wake().await
        } else {
            self.sensor.power_down().await
        };
    }
}

/// A magnetometer and its pipeline.
pub struct MagChannel<S> {
    sensor: S,
    end: End,
    info: MagInfo,
    packetizer: MagPacketizer,
    health: BusHealth,
    started: bool,
}

impl<S: MagRead> MagChannel<S> {
    /// Pipeline for the magnetometer at `end`.
    pub fn new(end: End, sensor: S) -> Self {
        Self {
            sensor,
            end,
            info: MagInfo::default(),
            packetizer: MagPacketizer::new(end, 50, MAG_POLL_US),
            health: BusHealth::new(),
            started: false,
        }
    }

    /// Detects the chip once. A missing or unsupported part means gyro-only.
    pub async fn detect(&mut self) -> MagInfo {
        self.info = self.sensor.detect().await;
        if self.info.odr_hz > 0 {
            self.packetizer = MagPacketizer::new(self.end, self.info.odr_hz, MAG_POLL_US);
        }
        self.started = false;
        self.info
    }

    /// The detected part.
    pub const fn info(&self) -> MagInfo {
        self.info
    }

    /// `(bus errors, skipped samples, overflows)`.
    pub const fn counters(&self) -> (u32, u32, u32) {
        (
            self.health.errors(),
            self.packetizer.skipped(),
            self.packetizer.overflows(),
        )
    }

    /// The driver.
    pub fn sensor(&mut self) -> &mut S {
        &mut self.sensor
    }

    /// Polls once; returns a batch when one is complete.
    pub async fn poll(&mut self, clock: &impl Clock, packet_ms: u16) -> Option<MagBatch> {
        if self.info.odr_hz == 0 {
            return None;
        }
        if !self.started {
            if self.sensor.init().await.is_err() {
                self.health.error();
                self.sensor.recover().await;
                return None;
            }
            self.started = true;
        }
        let polled_at = clock.now_us();
        let result = match self.sensor.poll().await {
            Ok(reading) => Ok(reading),
            Err(_) => {
                self.health.error();
                self.sensor.recover().await;
                self.sensor.poll().await
            }
        };
        let Ok(reading) = result else {
            if self.health.failure() {
                self.started = false;
            }
            return None;
        };
        self.health.success();
        let reading = reading?;
        let size = mag_batch_size(self.info.odr_hz, packet_ms);
        self.packetizer.sample(
            reading.raw,
            reading.overflow,
            reading.skipped,
            polled_at,
            size,
        )
    }

    /// Puts the magnetometer to standby.
    pub async fn shutdown(&mut self) {
        let _ = self.sensor.standby().await;
        self.started = false;
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use embassy_futures::block_on;
    use shirotaru_proto::{MagPart, MagSample};

    use super::*;
    use crate::hal::{Drain, ImuChip, MagReading};
    use crate::mag::info_for;
    use crate::testkit::StepClock;

    #[derive(Default)]
    struct FakeImu {
        init_fails: u32,
        drains: VecDeque<Result<Drain, ()>>,
        recoveries: u32,
        inits: u32,
        powered_down: bool,
        wake_armed: bool,
    }

    impl ImuRead for FakeImu {
        type Error = ();
        async fn init(&mut self) -> Result<ImuChip, ()> {
            self.inits += 1;
            if self.init_fails > 0 {
                self.init_fails -= 1;
                return Err(());
            }
            Ok(ImuChip::Lsm6ds3trC)
        }
        async fn drain(&mut self, out: &mut [ImuSample]) -> Result<Drain, ()> {
            let drain = self.drains.pop_front().unwrap_or(Ok(Drain::default()))?;
            out[..drain.count].fill([1; 6]);
            Ok(drain)
        }
        async fn power_down(&mut self) -> Result<(), ()> {
            self.powered_down = true;
            Ok(())
        }
        async fn arm_wake(&mut self) -> Result<(), ()> {
            self.wake_armed = true;
            Err(())
        }
        async fn recover(&mut self) {
            self.recoveries += 1;
        }
    }

    fn some(count: usize, remaining: u16, overrun: bool) -> Result<Drain, ()> {
        Ok(Drain {
            count,
            remaining,
            overrun,
        })
    }

    async fn poll_imu(channel: &mut ImuChannel<FakeImu>, clock: &StepClock) -> Vec<ImuBatch> {
        let mut out = Vec::new();
        channel.poll(clock, 10, |b| out.push(b)).await;
        out
    }

    #[test]
    fn drains_backlog_and_splits_at_overruns() {
        block_on(async {
            let clock = StepClock::new(50_000);
            let mut channel = ImuChannel::new(End::Red, FakeImu::default());
            channel
                .sensor()
                .drains
                .extend([some(8, 4, false), some(4, 0, false)]);
            let batches = poll_imu(&mut channel, &clock).await;
            assert_eq!(batches.len(), 1);
            assert_eq!(channel.who_am_i(), 0x6A);
            channel.sensor().drains.push_back(some(3, 0, true));
            let batches = poll_imu(&mut channel, &clock).await;
            assert_eq!(batches[0].samples.len(), 2, "flushed before the loss");
            assert_eq!(channel.counters(), (0, 1));
            // A drain that reports a backlog but returns nothing must not spin.
            channel.sensor().drains.push_back(some(0, 7, false));
            assert!(poll_imu(&mut channel, &clock).await.is_empty());
        });
    }

    #[test]
    fn retries_once_and_reinitialises_after_five_failures() {
        block_on(async {
            let clock = StepClock::new(50_000);
            let mut channel = ImuChannel::new(End::Red, FakeImu::default());
            channel.sensor().drains.extend([Err(()), some(2, 0, false)]);
            poll_imu(&mut channel, &clock).await;
            assert_eq!(channel.counters().0, 1);
            assert_eq!(channel.sensor().recoveries, 1);

            let mut flushed = 0;
            for _ in 0..5 {
                channel.sensor().drains.extend([Err(()), Err(())]);
                flushed += poll_imu(&mut channel, &clock).await.len();
            }
            assert_eq!(flushed, 1, "pending samples are emitted");
            assert_eq!(channel.who_am_i(), 0);
            assert_eq!(channel.counters().0, 6);
            poll_imu(&mut channel, &clock).await;
            assert_eq!(channel.sensor().inits, 2);
        });
    }

    #[test]
    fn missing_imu_and_shutdown() {
        block_on(async {
            let clock = StepClock::new(1);
            let sensor = FakeImu {
                init_fails: 1,
                ..FakeImu::default()
            };
            let mut channel = ImuChannel::new(End::Blue, sensor);
            assert!(poll_imu(&mut channel, &clock).await.is_empty());
            assert_eq!((channel.counters().0, channel.who_am_i()), (1, 0));
            assert!(channel.ensure_started().await);
            channel.shutdown(true).await;
            assert!(channel.sensor().wake_armed && !channel.sensor().powered_down);
            channel.shutdown(false).await;
            assert!(channel.sensor().powered_down);
        });
    }

    struct FakeMag {
        part: MagPart,
        init_fails: u32,
        polls: VecDeque<Result<Option<MagSample>, ()>>,
        inits: u32,
        recoveries: u32,
        standby: bool,
    }

    impl FakeMag {
        fn new(part: MagPart) -> Self {
            Self {
                part,
                init_fails: 0,
                polls: VecDeque::new(),
                inits: 0,
                recoveries: 0,
                standby: false,
            }
        }
    }

    impl MagRead for FakeMag {
        type Error = ();
        async fn detect(&mut self) -> MagInfo {
            info_for(self.part)
        }
        async fn init(&mut self) -> Result<(), ()> {
            self.inits += 1;
            if self.init_fails > 0 {
                self.init_fails -= 1;
                return Err(());
            }
            Ok(())
        }
        async fn poll(&mut self) -> Result<Option<MagReading>, ()> {
            let next = self.polls.pop_front().unwrap_or(Ok(None))?;
            Ok(next.map(|raw| MagReading {
                raw,
                overflow: false,
                skipped: false,
            }))
        }
        async fn standby(&mut self) -> Result<(), ()> {
            self.standby = true;
            Ok(())
        }
        async fn recover(&mut self) {
            self.recoveries += 1;
        }
    }

    #[test]
    fn absent_magnetometer_is_never_polled() {
        block_on(async {
            let clock = StepClock::new(10_000);
            let mut channel = MagChannel::new(End::Red, FakeMag::new(MagPart::None));
            assert_eq!(channel.detect().await.part, MagPart::None);
            assert_eq!(channel.poll(&clock, 100).await, None);
            assert_eq!(channel.sensor().inits, 0);
        });
    }

    #[test]
    fn batches_samples_for_the_packet_duration() {
        block_on(async {
            let clock = StepClock::new(10_000);
            let mut channel = MagChannel::new(End::Blue, FakeMag::new(MagPart::Qmc5883l));
            channel.detect().await;
            assert_eq!(channel.info().odr_hz, 50);
            channel.sensor().polls.extend([Ok(Some([1; 3])), Ok(None)]);
            channel.sensor().polls.extend([Ok(Some([2; 3])); 4]);
            let mut batches = Vec::new();
            for _ in 0..6 {
                batches.extend(channel.poll(&clock, 100).await);
            }
            assert_eq!(batches.len(), 1);
            assert_eq!(batches[0].samples.len(), 5);
            assert_eq!(batches[0].end, End::Blue);
            channel.shutdown().await;
            assert!(channel.sensor().standby);
        });
    }

    #[test]
    fn recovers_and_reinitialises() {
        block_on(async {
            let clock = StepClock::new(10_000);
            let mut sensor = FakeMag::new(MagPart::Hmc5883l);
            sensor.init_fails = 1;
            let mut channel = MagChannel::new(End::Red, sensor);
            channel.detect().await;
            assert_eq!(channel.poll(&clock, 100).await, None);
            assert_eq!(channel.counters(), (1, 0, 0));
            channel.sensor().polls.extend([Err(()), Ok(None)]);
            assert_eq!(channel.poll(&clock, 100).await, None);
            assert_eq!(channel.sensor().inits, 2);
            assert_eq!(channel.sensor().recoveries, 2);
            for _ in 0..5 {
                channel.sensor().polls.extend([Err(()), Err(())]);
                channel.poll(&clock, 100).await;
            }
            channel.poll(&clock, 100).await;
            assert_eq!(channel.sensor().inits, 3);
            assert_eq!(channel.counters().0, 7);
        });
    }
}
