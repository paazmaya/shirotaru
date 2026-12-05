//! Register driver for the LSM6DS3 and LSM6DS3TR-C.
//!
//! Register reference: ST datasheets DocID026899 (LSM6DS3) and DocID030071
//! (LSM6DS3TR-C). The differences handled here are the width of the FIFO level
//! field and the enable bit of the embedded interrupt functions.

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c;
use shirotaru_proto::ImuSample;

use crate::hal::{BusRecover, Drain, ImuChip, ImuRead};

/// Address with `SA0` low.
pub const ADDRESS: u8 = 0x6A;
/// Most samples one `drain` call reads.
pub const MAX_DRAIN: usize = 16;

mod reg {
    pub const FIFO_CTRL1: u8 = 0x06;
    pub const FIFO_CTRL2: u8 = 0x07;
    pub const FIFO_CTRL3: u8 = 0x08;
    pub const FIFO_CTRL4: u8 = 0x09;
    pub const FIFO_CTRL5: u8 = 0x0A;
    pub const WHO_AM_I: u8 = 0x0F;
    pub const CTRL1_XL: u8 = 0x10;
    pub const CTRL2_G: u8 = 0x11;
    pub const CTRL3_C: u8 = 0x12;
    pub const CTRL6_C: u8 = 0x15;
    pub const WAKE_UP_SRC: u8 = 0x1B;
    pub const FIFO_STATUS1: u8 = 0x3A;
    pub const FIFO_DATA_OUT_L: u8 = 0x3E;
    pub const TAP_CFG: u8 = 0x58;
    pub const WAKE_UP_THS: u8 = 0x5B;
    pub const WAKE_UP_DUR: u8 = 0x5C;
    pub const MD1_CFG: u8 = 0x5E;
}

const SW_RESET: u8 = 0x01;
/// `BDU` and `IF_INC`.
const CTRL3_RUN: u8 = 0x44;
/// 104 Hz, ±16 g.
const CTRL1_104HZ_16G: u8 = 0x44;
/// 104 Hz, 2000 dps.
const CTRL2_104HZ_2000DPS: u8 = 0x4C;
/// Gyroscope and accelerometer in the FIFO without decimation.
const FIFO_BOTH: u8 = 0x09;
/// FIFO at 104 Hz, continuous mode.
const FIFO_CONTINUOUS_104HZ: u8 = 0x26;
/// 26 Hz, ±2 g, for motion wake.
const CTRL1_WAKE: u8 = 0x20;
/// Accelerometer low-power mode.
const CTRL6_LOW_POWER: u8 = 0x10;
/// Wake threshold: 4 × (2 g / 64) = 125 mg.
const WAKE_THRESHOLD: u8 = 4;
/// Latched interrupt.
const TAP_CFG_LIR: u8 = 0x01;
/// TR-C only: enable the embedded interrupt functions.
const TAP_CFG_ENABLE_TRC: u8 = 0x80;
const MD1_INT1_WU: u8 = 0x20;
const FIFO_OVER_RUN: u8 = 0x40;
const WORDS_PER_SAMPLE: u16 = 6;

/// Driver error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    /// Bus transfer failed.
    Bus(E),
    /// `WHO_AM_I` is neither chip.
    UnknownChip(u8),
}

/// Driver on any I²C bus.
pub struct Lsm6ds3<I, D> {
    i2c: I,
    delay: D,
    chip: ImuChip,
}

impl<I: I2c + BusRecover, D: DelayNs> Lsm6ds3<I, D> {
    /// Call [`ImuRead::init`] before reading.
    pub fn new(i2c: I, delay: D) -> Self {
        Self {
            i2c,
            delay,
            chip: ImuChip::Lsm6ds3,
        }
    }

    async fn write(&mut self, register: u8, value: u8) -> Result<(), Error<I::Error>> {
        self.i2c
            .write(ADDRESS, &[register, value])
            .await
            .map_err(Error::Bus)
    }

    async fn read(&mut self, register: u8, out: &mut [u8]) -> Result<(), Error<I::Error>> {
        self.i2c
            .write_read(ADDRESS, &[register], out)
            .await
            .map_err(Error::Bus)
    }

    async fn write_all(&mut self, writes: &[(u8, u8)]) -> Result<(), Error<I::Error>> {
        for &(register, value) in writes {
            self.write(register, value).await?;
        }
        Ok(())
    }

    /// `(unread words, pattern index of the next word, overrun)`.
    async fn fifo_status(&mut self) -> Result<(u16, u16, bool), Error<I::Error>> {
        let mut status = [0u8; 4];
        self.read(reg::FIFO_STATUS1, &mut status).await?;
        let level_mask = match self.chip {
            ImuChip::Lsm6ds3 => 0x0F,
            ImuChip::Lsm6ds3trC => 0x07,
        };
        let words = u16::from_le_bytes([status[0], status[1] & level_mask]);
        let pattern = u16::from_le_bytes([status[2], status[3] & 0x03]);
        Ok((words, pattern, status[1] & FIFO_OVER_RUN != 0))
    }
}

impl<I: I2c + BusRecover, D: DelayNs> ImuRead for Lsm6ds3<I, D> {
    type Error = Error<I::Error>;

    async fn init(&mut self) -> Result<ImuChip, Self::Error> {
        let mut who = [0u8];
        self.read(reg::WHO_AM_I, &mut who).await?;
        self.chip = match who[0] {
            0x69 => ImuChip::Lsm6ds3,
            0x6A => ImuChip::Lsm6ds3trC,
            other => return Err(Error::UnknownChip(other)),
        };
        self.write(reg::CTRL3_C, SW_RESET).await?;
        self.delay.delay_ms(10).await;
        self.write_all(&[
            (reg::CTRL3_C, CTRL3_RUN),
            (reg::CTRL1_XL, CTRL1_104HZ_16G),
            (reg::CTRL2_G, CTRL2_104HZ_2000DPS),
            // Bypass mode empties the FIFO before it is configured.
            (reg::FIFO_CTRL5, 0),
            (reg::FIFO_CTRL1, 0),
            (reg::FIFO_CTRL2, 0),
            (reg::FIFO_CTRL3, FIFO_BOTH),
            (reg::FIFO_CTRL4, 0),
            (reg::FIFO_CTRL5, FIFO_CONTINUOUS_104HZ),
        ])
        .await?;
        Ok(self.chip)
    }

    async fn drain(&mut self, out: &mut [ImuSample]) -> Result<Drain, Self::Error> {
        let (mut words, pattern, mut overrun) = self.fifo_status().await?;
        let offset = pattern % WORDS_PER_SAMPLE;
        if offset != 0 {
            // Not on gyroscope X: discard up to five words to realign.
            let discard = (WORDS_PER_SAMPLE - offset).min(words);
            let mut junk = [0u8; 2 * 5];
            self.read(reg::FIFO_DATA_OUT_L, &mut junk[..usize::from(discard) * 2])
                .await?;
            words -= discard;
            overrun = true;
        }
        let available = words / WORDS_PER_SAMPLE;
        let count = usize::from(available).min(out.len()).min(MAX_DRAIN);
        if count > 0 {
            let mut raw = [0u8; MAX_DRAIN * 12];
            let bytes = &mut raw[..count * 12];
            self.read(reg::FIFO_DATA_OUT_L, bytes).await?;
            let (words, _) = bytes.as_chunks::<2>();
            for (value, &word) in out.iter_mut().flatten().zip(words) {
                *value = i16::from_le_bytes(word);
            }
        }
        Ok(Drain {
            count,
            remaining: available - count as u16,
            overrun,
        })
    }

    async fn power_down(&mut self) -> Result<(), Self::Error> {
        self.write_all(&[(reg::FIFO_CTRL5, 0), (reg::CTRL2_G, 0), (reg::CTRL1_XL, 0)])
            .await
    }

    async fn arm_wake(&mut self) -> Result<(), Self::Error> {
        let tap_cfg = match self.chip {
            ImuChip::Lsm6ds3 => TAP_CFG_LIR,
            ImuChip::Lsm6ds3trC => TAP_CFG_LIR | TAP_CFG_ENABLE_TRC,
        };
        self.write_all(&[
            (reg::FIFO_CTRL5, 0),
            (reg::CTRL2_G, 0),
            (reg::CTRL6_C, CTRL6_LOW_POWER),
            (reg::CTRL1_XL, CTRL1_WAKE),
            (reg::TAP_CFG, tap_cfg),
            (reg::WAKE_UP_DUR, 0),
            (reg::WAKE_UP_THS, WAKE_THRESHOLD),
        ])
        .await?;
        // Let the filter settle before routing the event to INT1.
        self.delay.delay_ms(100).await;
        self.write(reg::MD1_CFG, MD1_INT1_WU).await?;
        let mut clear = [0u8];
        self.read(reg::WAKE_UP_SRC, &mut clear).await
    }

    async fn recover(&mut self) {
        self.i2c.recover().await;
    }
}

#[cfg(test)]
mod tests {
    use embassy_futures::block_on;

    use super::*;
    use crate::testkit::{FakeBus, Nack, NoDelay};

    fn bus(who: u8) -> FakeBus {
        let mut bus = FakeBus::new();
        bus.device(ADDRESS).set(reg::WHO_AM_I, who);
        bus
    }

    /// FIFO with `words` unread, next word at `pattern`, holding `data`.
    fn fill(bus: &mut FakeBus, words: u16, status2_flags: u8, pattern: u8, data: &[i16]) {
        let [lo, hi] = words.to_le_bytes();
        let bytes: Vec<u8> = data.iter().flat_map(|v| v.to_le_bytes()).collect();
        bus.device(ADDRESS)
            .set_all(reg::FIFO_STATUS1, &[lo, hi | status2_flags, pattern, 0])
            .stream(reg::FIFO_DATA_OUT_L, &bytes);
    }

    #[test]
    fn init_configures_both_variants() {
        block_on(async {
            for (who, chip) in [(0x69, ImuChip::Lsm6ds3), (0x6A, ImuChip::Lsm6ds3trC)] {
                let mut imu = Lsm6ds3::new(bus(who), NoDelay);
                assert_eq!(imu.init().await, Ok(chip));
                assert_eq!(chip.who_am_i(), who);
                let device = imu.i2c.device(ADDRESS);
                assert_eq!(device.written(reg::CTRL3_C), Some(0x44));
                assert_eq!(device.written(reg::CTRL1_XL), Some(0x44));
                assert_eq!(device.written(reg::CTRL2_G), Some(0x4C));
                assert_eq!(device.written(reg::FIFO_CTRL5), Some(0x26));
            }
        });
    }

    #[test]
    fn init_rejects_other_chips_and_reports_bus_errors() {
        block_on(async {
            let mut imu = Lsm6ds3::new(bus(0x6C), NoDelay);
            assert_eq!(imu.init().await, Err(Error::UnknownChip(0x6C)));
            let mut absent = Lsm6ds3::new(FakeBus::new(), NoDelay);
            assert_eq!(absent.init().await, Err(Error::Bus(Nack)));
            // Failure part-way through the configuration.
            for ok in [1, 2] {
                let mut failing = bus(0x69);
                failing.succeed_first = ok;
                failing.fail_next = 1;
                let mut imu = Lsm6ds3::new(failing, NoDelay);
                assert_eq!(imu.init().await, Err(Error::Bus(Nack)));
            }
        });
    }

    #[test]
    fn drain_decodes_samples_and_reports_the_rest() {
        block_on(async {
            let mut bus = bus(0x69);
            let data: Vec<i16> = (0..18).map(|v| v * -100).collect();
            fill(&mut bus, 20, 0, 0, &data);
            let mut imu = Lsm6ds3::new(bus, NoDelay);
            let mut out = [[0i16; 6]; 2];
            let drain = imu.drain(&mut out).await.unwrap();
            assert_eq!(
                drain,
                Drain {
                    count: 2,
                    remaining: 1,
                    overrun: false
                }
            );
            assert_eq!(out[0], [0, -100, -200, -300, -400, -500]);
            assert_eq!(out[1][5], -1100);
        });
    }

    #[test]
    fn drain_realigns_to_gyro_x() {
        block_on(async {
            let mut bus = bus(0x69);
            let mut data = vec![-1i16; 2]; // tail of a torn sample
            data.extend([1, 2, 3, 4, 5, 6]);
            fill(&mut bus, 8, 0, 4, &data);
            let mut imu = Lsm6ds3::new(bus, NoDelay);
            let mut out = [[0i16; 6]; 4];
            let drain = imu.drain(&mut out).await.unwrap();
            assert_eq!((drain.count, drain.overrun), (1, true));
            assert_eq!(out[0], [1, 2, 3, 4, 5, 6]);
            assert_eq!(imu.i2c.device(ADDRESS).stream_len(reg::FIFO_DATA_OUT_L), 0);
        });
    }

    #[test]
    fn level_mask_differs_between_variants() {
        block_on(async {
            for (who, expected) in [(0x69u8, 0x806 / 6 - 1), (0x6A, 0)] {
                let mut bus = bus(who);
                fill(&mut bus, 0x0806, FIFO_OVER_RUN, 0, &[]);
                let mut imu = Lsm6ds3::new(bus, NoDelay);
                imu.init().await.unwrap();
                let mut out = [[0i16; 6]; 1];
                let drain = imu.drain(&mut out).await.unwrap();
                assert!(drain.overrun);
                assert_eq!(drain.remaining, expected);
            }
        });
    }

    #[test]
    fn empty_fifo_and_errors() {
        block_on(async {
            let mut imu = Lsm6ds3::new(bus(0x69), NoDelay);
            let mut out = [[0i16; 6]; 4];
            assert_eq!(imu.drain(&mut out).await, Ok(Drain::default()));
            imu.i2c.fail_next = 1;
            assert_eq!(imu.drain(&mut out).await, Err(Error::Bus(Nack)));
            // Errors while discarding and while reading data.
            for pattern in [1, 0] {
                fill(&mut imu.i2c, 6, 0, pattern, &[0; 6]);
                imu.i2c.succeed_first = 1;
                imu.i2c.fail_next = 1;
                assert_eq!(imu.drain(&mut out).await, Err(Error::Bus(Nack)));
            }
        });
    }

    #[test]
    fn power_down_and_wake_registers() {
        block_on(async {
            let mut imu = Lsm6ds3::new(bus(0x6A), NoDelay);
            imu.init().await.unwrap();
            imu.arm_wake().await.unwrap();
            let device = imu.i2c.device(ADDRESS);
            assert_eq!(device.written(reg::CTRL2_G), Some(0), "gyro off");
            assert_eq!(device.written(reg::TAP_CFG), Some(0x81));
            assert_eq!(device.written(reg::MD1_CFG), Some(0x20));
            imu.power_down().await.unwrap();
            assert_eq!(imu.i2c.device(ADDRESS).written(reg::CTRL1_XL), Some(0));

            let mut ds3 = Lsm6ds3::new(bus(0x69), NoDelay);
            ds3.arm_wake().await.unwrap();
            assert_eq!(ds3.i2c.device(ADDRESS).written(reg::TAP_CFG), Some(0x01));
            ds3.recover().await;
            assert_eq!(ds3.i2c.clears, 1);
            ds3.i2c.fail_next = 1;
            assert!(ds3.arm_wake().await.is_err());
        });
    }
}
