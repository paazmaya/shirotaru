//! QMC5883L and HMC5883L drivers with chip detection (plan.md §2.5, D29).

use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::i2c::I2c;
use shirotaru_proto::{
    MAG_LSB_PER_G_HMC, MAG_LSB_PER_G_QMC, MAG_ODR_HZ_HMC, MAG_ODR_HZ_QMC, MAG_RANGE_MG_HMC,
    MAG_RANGE_MG_QMC, MagInfo, MagPart,
};

use crate::hal::{BusRecover, MagRead, MagReading};

/// QMC5883L address.
pub const QMC_ADDRESS: u8 = 0x0D;
/// HMC5883L address.
pub const HMC_ADDRESS: u8 = 0x1E;

mod qmc {
    pub const STATUS: u8 = 0x06;
    pub const CONTROL1: u8 = 0x09;
    pub const CONTROL2: u8 = 0x0A;
    pub const SET_RESET: u8 = 0x0B;
    pub const CHIP_ID: u8 = 0x0D;
    pub const CHIP_ID_VALUE: u8 = 0xFF;
    pub const SOFT_RESET: u8 = 0x80;
    /// Pointer roll-over between 0x00 and 0x06, interrupt pin disabled.
    pub const CONTROL2_RUN: u8 = 0x41;
    /// OSR 512, ±2 G, 50 Hz, continuous.
    pub const CONTROL1_RUN: u8 = 0x05;
    pub const DRDY: u8 = 0x01;
    pub const OVL: u8 = 0x02;
    pub const DOR: u8 = 0x04;
}

mod hmc {
    pub const CONFIG_A: u8 = 0x00;
    pub const CONFIG_B: u8 = 0x01;
    pub const MODE: u8 = 0x02;
    pub const DATA: u8 = 0x03;
    pub const STATUS: u8 = 0x09;
    pub const ID_A: u8 = 0x0A;
    /// 8 samples averaged, 75 Hz.
    pub const CONFIG_A_RUN: u8 = 0x78;
    /// ±1.9 G.
    pub const CONFIG_B_RUN: u8 = 0x40;
    pub const CONTINUOUS: u8 = 0x00;
    pub const IDLE: u8 = 0x03;
    pub const RDY: u8 = 0x01;
    /// Reading reported on over- or underflow.
    pub const OVERFLOW_VALUE: i16 = -4096;
}

/// Description of a detected part.
pub fn info_for(part: MagPart) -> MagInfo {
    let (odr_hz, range_mg, lsb_per_gauss) = match part {
        MagPart::Qmc5883l => (MAG_ODR_HZ_QMC as u8, MAG_RANGE_MG_QMC, MAG_LSB_PER_G_QMC),
        MagPart::Hmc5883l => (MAG_ODR_HZ_HMC as u8, MAG_RANGE_MG_HMC, MAG_LSB_PER_G_HMC),
        MagPart::None | MagPart::Unsupported => (0, 0, 0),
    };
    MagInfo {
        part,
        odr_hz,
        range_mg,
        lsb_per_gauss,
    }
}

/// Driver for whichever supported chip is on the bus.
pub struct Magnetometer<I, D> {
    i2c: I,
    delay: D,
    part: MagPart,
}

impl<I: I2c + BusRecover, D: DelayNs> Magnetometer<I, D> {
    /// Call [`MagRead::detect`] first.
    pub fn new(i2c: I, delay: D) -> Self {
        Self {
            i2c,
            delay,
            part: MagPart::None,
        }
    }

    async fn write(&mut self, address: u8, register: u8, value: u8) -> Result<(), I::Error> {
        self.i2c.write(address, &[register, value]).await
    }

    async fn read(&mut self, address: u8, register: u8, out: &mut [u8]) -> Result<(), I::Error> {
        self.i2c.write_read(address, &[register], out).await
    }

    async fn probe(&mut self) -> MagPart {
        let mut answered = false;
        let mut chip_id = [0u8];
        if self
            .read(QMC_ADDRESS, qmc::CHIP_ID, &mut chip_id)
            .await
            .is_ok()
        {
            if chip_id[0] == qmc::CHIP_ID_VALUE {
                return MagPart::Qmc5883l;
            }
            answered = true;
        }
        let mut id = [0u8; 3];
        if self.read(HMC_ADDRESS, hmc::ID_A, &mut id).await.is_ok() {
            if id == *b"H43" {
                return MagPart::Hmc5883l;
            }
            answered = true;
        }
        if answered {
            MagPart::Unsupported
        } else {
            MagPart::None
        }
    }

    async fn poll_qmc(&mut self) -> Result<Option<MagReading>, I::Error> {
        // One burst starting at the status register: with roll-over enabled it
        // continues at X, so DRDY is sampled before reading data clears it.
        let mut raw = [0u8; 7];
        self.read(QMC_ADDRESS, qmc::STATUS, &mut raw).await?;
        let status = raw[0];
        if status & qmc::DRDY == 0 {
            return Ok(None);
        }
        let axis = |i: usize| i16::from_le_bytes([raw[1 + 2 * i], raw[2 + 2 * i]]);
        Ok(Some(MagReading {
            raw: [axis(0), axis(1), axis(2)],
            overflow: status & qmc::OVL != 0,
            skipped: status & qmc::DOR != 0,
        }))
    }

    async fn poll_hmc(&mut self) -> Result<Option<MagReading>, I::Error> {
        let mut status = [0u8];
        self.read(HMC_ADDRESS, hmc::STATUS, &mut status).await?;
        if status[0] & hmc::RDY == 0 {
            return Ok(None);
        }
        let mut raw = [0u8; 6];
        self.read(HMC_ADDRESS, hmc::DATA, &mut raw).await?;
        let word = |i: usize| i16::from_be_bytes([raw[2 * i], raw[2 * i + 1]]);
        // Register order is X, Z, Y.
        let sample = [word(0), word(2), word(1)];
        Ok(Some(MagReading {
            raw: sample,
            overflow: sample.contains(&hmc::OVERFLOW_VALUE),
            skipped: false,
        }))
    }
}

impl<I: I2c + BusRecover, D: DelayNs> MagRead for Magnetometer<I, D> {
    type Error = I::Error;

    async fn detect(&mut self) -> MagInfo {
        self.part = self.probe().await;
        info_for(self.part)
    }

    async fn init(&mut self) -> Result<(), Self::Error> {
        match self.part {
            MagPart::Qmc5883l => {
                self.write(QMC_ADDRESS, qmc::CONTROL2, qmc::SOFT_RESET)
                    .await?;
                self.delay.delay_ms(1).await;
                self.write(QMC_ADDRESS, qmc::SET_RESET, 0x01).await?;
                self.write(QMC_ADDRESS, qmc::CONTROL2, qmc::CONTROL2_RUN)
                    .await?;
                self.write(QMC_ADDRESS, qmc::CONTROL1, qmc::CONTROL1_RUN)
                    .await
            }
            MagPart::Hmc5883l => {
                self.write(HMC_ADDRESS, hmc::CONFIG_A, hmc::CONFIG_A_RUN)
                    .await?;
                self.write(HMC_ADDRESS, hmc::CONFIG_B, hmc::CONFIG_B_RUN)
                    .await?;
                self.write(HMC_ADDRESS, hmc::MODE, hmc::CONTINUOUS).await
            }
            MagPart::None | MagPart::Unsupported => Ok(()),
        }
    }

    async fn poll(&mut self) -> Result<Option<MagReading>, Self::Error> {
        match self.part {
            MagPart::Qmc5883l => self.poll_qmc().await,
            MagPart::Hmc5883l => self.poll_hmc().await,
            MagPart::None | MagPart::Unsupported => Ok(None),
        }
    }

    async fn standby(&mut self) -> Result<(), Self::Error> {
        match self.part {
            MagPart::Qmc5883l => self.write(QMC_ADDRESS, qmc::CONTROL1, 0).await,
            MagPart::Hmc5883l => self.write(HMC_ADDRESS, hmc::MODE, hmc::IDLE).await,
            MagPart::None | MagPart::Unsupported => Ok(()),
        }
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

    fn qmc_bus() -> FakeBus {
        let mut bus = FakeBus::new();
        bus.device(QMC_ADDRESS).set(qmc::CHIP_ID, 0xFF);
        bus
    }

    fn hmc_bus() -> FakeBus {
        let mut bus = FakeBus::new();
        bus.device(HMC_ADDRESS).set_all(hmc::ID_A, b"H43");
        bus
    }

    async fn detected(bus: FakeBus) -> Magnetometer<FakeBus, NoDelay> {
        let mut mag = Magnetometer::new(bus, NoDelay);
        mag.detect().await;
        mag
    }

    #[test]
    fn detects_each_case() {
        block_on(async {
            let mut other_id = FakeBus::new();
            other_id.device(QMC_ADDRESS).set(qmc::CHIP_ID, 0x12);
            let mut other_hmc = FakeBus::new();
            other_hmc.device(HMC_ADDRESS);
            for (bus, part) in [
                (qmc_bus(), MagPart::Qmc5883l),
                (hmc_bus(), MagPart::Hmc5883l),
                (other_id, MagPart::Unsupported),
                (other_hmc, MagPart::Unsupported),
                (FakeBus::new(), MagPart::None),
            ] {
                let mut mag = Magnetometer::new(bus, NoDelay);
                assert_eq!(mag.detect().await, info_for(part));
            }
            assert_eq!(info_for(MagPart::Qmc5883l).odr_hz, 50);
            assert_eq!(info_for(MagPart::Hmc5883l).lsb_per_gauss, 820);
        });
    }

    #[test]
    fn qmc_configuration_polling_and_standby() {
        block_on(async {
            let mut mag = detected(qmc_bus()).await;
            mag.init().await.unwrap();
            let device = mag.i2c.device(QMC_ADDRESS);
            assert_eq!(device.written(qmc::SET_RESET), Some(1));
            assert_eq!(device.written(qmc::CONTROL2), Some(0x41));
            assert_eq!(device.written(qmc::CONTROL1), Some(0x05));
            assert_eq!(mag.poll().await, Ok(None));

            mag.i2c
                .device(QMC_ADDRESS)
                .stream(qmc::STATUS, &[0x07, 1, 0, 0xFF, 0xFF, 0x00, 0x80]);
            assert_eq!(
                mag.poll().await,
                Ok(Some(MagReading {
                    raw: [1, -1, i16::MIN],
                    overflow: true,
                    skipped: true,
                }))
            );
            mag.standby().await.unwrap();
            assert_eq!(mag.i2c.device(QMC_ADDRESS).written(qmc::CONTROL1), Some(0));
        });
    }

    #[test]
    fn hmc_reorders_xzy_and_flags_overflow() {
        block_on(async {
            let mut mag = detected(hmc_bus()).await;
            mag.init().await.unwrap();
            assert_eq!(
                mag.i2c.device(HMC_ADDRESS).written(hmc::CONFIG_A),
                Some(0x78)
            );
            assert_eq!(mag.poll().await, Ok(None));
            mag.i2c
                .device(HMC_ADDRESS)
                .set(hmc::STATUS, 1)
                // X = 1, Z = 3, Y = -4096.
                .set_all(hmc::DATA, &[0, 1, 0, 3, 0xF0, 0x00]);
            assert_eq!(
                mag.poll().await,
                Ok(Some(MagReading {
                    raw: [1, -4096, 3],
                    overflow: true,
                    skipped: false,
                }))
            );
            mag.standby().await.unwrap();
            assert_eq!(mag.i2c.device(HMC_ADDRESS).written(hmc::MODE), Some(3));
        });
    }

    #[test]
    fn unsupported_does_nothing() {
        block_on(async {
            let mut mag = detected(FakeBus::new()).await;
            mag.init().await.unwrap();
            assert_eq!(mag.poll().await, Ok(None));
            mag.standby().await.unwrap();
            mag.recover().await;
            assert_eq!(mag.i2c.clears, 1);
        });
    }

    #[test]
    fn bus_errors_surface() {
        block_on(async {
            for bus in [qmc_bus(), hmc_bus()] {
                let mut mag = detected(bus).await;
                mag.i2c.fail_next = 1;
                assert_eq!(mag.init().await, Err(Nack));
                mag.i2c.succeed_first = 1;
                mag.i2c.fail_next = 1;
                assert_eq!(mag.init().await, Err(Nack));
                mag.i2c.fail_next = 1;
                assert_eq!(mag.poll().await, Err(Nack));
            }
            let mut mag = detected(hmc_bus()).await;
            mag.i2c.device(HMC_ADDRESS).set(hmc::STATUS, 1);
            mag.i2c.succeed_first = 1;
            mag.i2c.fail_next = 1;
            assert_eq!(mag.poll().await, Err(Nack));
        });
    }
}
