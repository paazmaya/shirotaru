//! The `esp-hal` I²C controller with the bus recovery the drivers need.

use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_time::Timer;
use embedded_hal_async::i2c::{ErrorType, I2c as AsyncI2c, Operation};
use esp_hal::Async;
use esp_hal::gpio::{AnyPin, DriveMode, Flex, Level, Output, OutputConfig, Pull};
use esp_hal::i2c::master::{Config, ConfigError, Error, I2c, SoftwareTimeout};
use esp_hal::peripherals::I2C0;
use esp_hal::time::{Duration, Rate};
use shirotaru_firmware::bus::SensorBus;
use shirotaru_firmware::hal::BusControl;
use static_cell::StaticCell;

use crate::board;

/// The one sensor bus, shared by the IMU and magnetometer tasks.
pub type SharedBus = Mutex<NoopRawMutex, SensorBus<EspBus>>;

/// Half a clock period during the bit-banged bus clear (about 100 kHz).
const HALF_PERIOD_US: u64 = 5;

/// Sets up the controller and its switch.
pub fn shared_bus(
    i2c: I2C0<'static>,
    sda: board::SdaPin,
    scl: board::SclPin,
    reset: board::SwitchResetPin,
) -> &'static SharedBus {
    static BUS: StaticCell<SharedBus> = StaticCell::new();
    let driver = connect(i2c, sda.into(), scl.into()).ok();
    let bus = EspBus {
        driver,
        reset: Output::new(reset, Level::High, OutputConfig::default()),
    };
    BUS.init(Mutex::new(SensorBus::new(bus, board::SWITCH_ADDRESS)))
}

fn connect(
    i2c: I2C0<'static>,
    sda: AnyPin<'static>,
    scl: AnyPin<'static>,
) -> Result<I2c<'static, Async>, ConfigError> {
    // The software timeout turns a stuck bus into an error instead of a hang.
    let config = Config::default()
        .with_frequency(Rate::from_khz(board::I2C_KHZ))
        .with_software_timeout(SoftwareTimeout::Transaction(Duration::from_millis(20)));
    Ok(I2c::new(i2c, config)?
        .with_sda(sda)
        .with_scl(scl)
        .into_async())
}

/// The controller. `None` only if it could not be configured.
pub struct EspBus {
    driver: Option<I2c<'static, Async>>,
    reset: Output<'static>,
}

impl ErrorType for EspBus {
    type Error = Error;
}

impl AsyncI2c for EspBus {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Error> {
        match &mut self.driver {
            Some(driver) => AsyncI2c::transaction(driver, address, operations).await,
            None => Err(Error::Timeout),
        }
    }
}

fn open_drain(pin: u8) -> Flex<'static> {
    // SAFETY: only `EspBus` uses the SDA and SCL pins, and its I²C driver,
    // the other holder, has been dropped.
    let mut pin = Flex::new(unsafe { AnyPin::steal(pin) });
    pin.set_high();
    pin.apply_output_config(
        &OutputConfig::default()
            .with_drive_mode(DriveMode::OpenDrain)
            .with_pull(Pull::Up),
    );
    pin.set_output_enable(true);
    pin
}

async fn half_period() {
    Timer::after_micros(HALF_PERIOD_US).await;
}

impl BusControl for EspBus {
    async fn clear_bus(&mut self) {
        // Drop the driver so that the pins can be driven by hand.
        self.driver = None;
        {
            let mut scl = open_drain(board::SCL);
            let mut sda = open_drain(board::SDA);
            for _ in 0..9 {
                scl.set_low();
                half_period().await;
                scl.set_high();
                half_period().await;
            }
            // STOP: SDA rises while SCL is high.
            scl.set_low();
            sda.set_low();
            half_period().await;
            scl.set_high();
            half_period().await;
            sda.set_high();
            half_period().await;
        }
        // SAFETY: the previous driver and the two `Flex` pins are gone, so
        // this is again the only user of the controller and its pins.
        self.driver = unsafe {
            connect(
                I2C0::steal(),
                AnyPin::steal(board::SDA),
                AnyPin::steal(board::SCL),
            )
        }
        .ok();
    }

    async fn reset_switch(&mut self) {
        self.reset.set_low();
        Timer::after_micros(10).await;
        self.reset.set_high();
        Timer::after_micros(10).await;
    }
}
