//! Sharing one I²C controller, optionally through a TCA9543A/PCA9543A switch.
//!
//! The channel selection and the transfer happen under one lock, so the IMU and
//! magnetometer tasks cannot interleave between them.

use embassy_sync::blocking_mutex::raw::RawMutex;
use embassy_sync::mutex::Mutex;
use embedded_hal_async::i2c::{ErrorType, I2c, Operation};

use crate::hal::{BusControl, BusRecover};

/// The controller plus the switch state.
#[derive(Debug)]
pub struct SensorBus<B> {
    bus: B,
    switch: Option<u8>,
    selected: Option<u8>,
}

impl<B> SensorBus<B> {
    /// `switch` is the switch address, or `None` when the sensors are wired
    /// directly.
    pub const fn new(bus: B, switch: Option<u8>) -> Self {
        Self {
            bus,
            switch,
            selected: None,
        }
    }

    /// The underlying controller.
    pub fn inner(&mut self) -> &mut B {
        &mut self.bus
    }
}

/// One switch channel, usable wherever an I²C bus is expected.
pub struct MuxedI2c<'a, M: RawMutex, B> {
    shared: &'a Mutex<M, SensorBus<B>>,
    channel: u8,
}

impl<'a, M: RawMutex, B> MuxedI2c<'a, M, B> {
    /// `channel` is 0 or 1; it is ignored without a switch.
    pub const fn new(shared: &'a Mutex<M, SensorBus<B>>, channel: u8) -> Self {
        Self { shared, channel }
    }
}

impl<M: RawMutex, B: ErrorType> ErrorType for MuxedI2c<'_, M, B> {
    type Error = B::Error;
}

impl<M: RawMutex, B: I2c> I2c for MuxedI2c<'_, M, B> {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        let mut shared = self.shared.lock().await;
        if let Some(switch) = shared.switch
            && shared.selected != Some(self.channel)
        {
            // The control register is written only when the channel changes.
            shared.selected = None;
            let control = [1u8 << self.channel];
            shared.bus.write(switch, &control).await?;
            shared.selected = Some(self.channel);
        }
        let result = shared.bus.transaction(address, operations).await;
        if result.is_err() {
            // Select again next time: the switch may have lost its state.
            shared.selected = None;
        }
        result
    }
}

impl<M: RawMutex, B: BusControl> BusRecover for MuxedI2c<'_, M, B> {
    async fn recover(&mut self) {
        let mut shared = self.shared.lock().await;
        shared.bus.clear_bus().await;
        if shared.switch.is_some() {
            shared.bus.reset_switch().await;
        }
        shared.selected = None;
    }
}

#[cfg(test)]
mod tests {
    use embassy_futures::block_on;
    use embassy_sync::blocking_mutex::raw::NoopRawMutex;

    use super::*;
    use crate::testkit::FakeBus;

    #[test]
    fn selects_only_when_the_channel_changes() {
        block_on(async {
            let mut fake = FakeBus::new();
            fake.device(0x6A).set(0x0F, 0x69);
            let shared = Mutex::<NoopRawMutex, _>::new(SensorBus::new(fake, Some(0x70)));
            let mut red = MuxedI2c::new(&shared, 0);
            let mut blue = MuxedI2c::new(&shared, 1);
            let mut byte = [0];
            red.write_read(0x6A, &[0x0F], &mut byte).await.unwrap();
            red.write_read(0x6A, &[0x0F], &mut byte).await.unwrap();
            blue.write_read(0x6A, &[0x0F], &mut byte).await.unwrap();
            red.write_read(0x6A, &[0x0F], &mut byte).await.unwrap();
            assert_eq!(byte, [0x69]);
            assert_eq!(shared.lock().await.inner().switch_writes, [1, 2, 1]);
        });
    }

    #[test]
    fn errors_force_a_new_selection_and_recovery_resets_the_switch() {
        block_on(async {
            let mut fake = FakeBus::new();
            fake.device(0x6A);
            let shared = Mutex::<NoopRawMutex, _>::new(SensorBus::new(fake, Some(0x70)));
            let mut red = MuxedI2c::new(&shared, 0);
            red.write(0x6A, &[0]).await.unwrap();
            assert!(red.write(0x11, &[0]).await.is_err());
            red.write(0x6A, &[0]).await.unwrap();
            assert_eq!(shared.lock().await.inner().switch_writes, [1, 1]);

            red.recover().await;
            {
                let mut bus = shared.lock().await;
                assert_eq!((bus.inner().clears, bus.inner().switch_resets), (1, 1));
                bus.inner().fail_next = 1;
            }
            // The failing transfer is now the channel selection itself.
            assert!(red.write(0x6A, &[0]).await.is_err());
            red.write(0x6A, &[0]).await.unwrap();
        });
    }

    #[test]
    fn without_a_switch_the_bus_is_passed_through() {
        block_on(async {
            let mut fake = FakeBus::new();
            fake.device(0x0D);
            let shared = Mutex::<NoopRawMutex, _>::new(SensorBus::new(fake, None));
            let mut end = MuxedI2c::new(&shared, 1);
            end.write(0x0D, &[9, 1]).await.unwrap();
            end.recover().await;
            let mut bus = shared.lock().await;
            assert!(bus.inner().switch_writes.is_empty());
            assert_eq!((bus.inner().clears, bus.inner().switch_resets), (1, 0));
        });
    }
}
