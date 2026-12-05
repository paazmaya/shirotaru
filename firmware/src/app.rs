//! Hardware wiring: start-up, then the role of this board.

#[cfg(feature = "gateway")]
mod ble;
#[cfg(feature = "topology-paired-follower")]
mod follower;
#[cfg(feature = "gateway")]
mod gateway;
mod i2c;
#[cfg(feature = "espnow")]
mod radio;
mod sensors;
mod shared;
mod sleep;
#[cfg(feature = "gateway")]
mod storage;

use embassy_executor::Spawner;
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use esp_println as _;
use shirotaru_firmware::config;
use shirotaru_proto::FirmwareVersion;

esp_bootloader_esp_idf::esp_app_desc!();

/// Heap for `esp-radio` only; the application itself does not allocate.
const HEAP_BYTES: usize = if cfg!(feature = "topology-paired-master") {
    96 * 1024
} else {
    72 * 1024
};

const FW_VERSION: FirmwareVersion = config::version(
    env!("CARGO_PKG_VERSION_MAJOR"),
    env!("CARGO_PKG_VERSION_MINOR"),
    env!("CARGO_PKG_VERSION_PATCH"),
);

#[cfg(any(
    feature = "topology-paired-master",
    feature = "topology-paired-follower"
))]
const STICK_ID: u8 = config::stick_id(env!(
    "SHIROTARU_STICK_ID",
    "paired topologies need SHIROTARU_STICK_ID (0-255), the same on both boards"
));
#[cfg(feature = "topology-single")]
const STICK_ID: u8 = match option_env!("SHIROTARU_STICK_ID") {
    Some(value) => config::stick_id(value),
    None => 0,
};

#[cfg(feature = "espnow")]
const ESPNOW_CHANNEL: u8 = config::espnow_channel(option_env!("SHIROTARU_ESPNOW_CHANNEL"));

/// The base MAC address, which is also the station (ESP-NOW) address.
fn mac_address() -> [u8; 6] {
    let mut mac = [0; 6];
    mac.copy_from_slice(esp_hal::efuse::base_mac_address().as_bytes());
    mac
}

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_alloc::heap_allocator!(size: HEAP_BYTES);
    let timers = TimerGroup::new(p.TIMG0);
    esp_rtos::start(timers.timer0, p.FROM_CPU_INTR0);
    let watchdog = TimerGroup::new(p.TIMG1).wdt;

    let bus = i2c::shared_bus(p.I2C0, p.GPIO6, p.GPIO7, p.GPIO10);

    #[cfg(feature = "gateway")]
    gateway::run(
        spawner,
        gateway::Hardware {
            bus,
            watchdog,
            button: p.GPIO3,
            battery: p.GPIO1,
            adc: p.ADC1,
            flash: p.FLASH,
            bluetooth: p.BT,
            #[cfg(feature = "espnow")]
            wifi: p.WIFI,
            low_power: p.LPWR,
        },
    )
    .await;

    #[cfg(feature = "topology-paired-follower")]
    follower::run(
        spawner,
        follower::Hardware {
            bus,
            watchdog,
            int1: p.GPIO4,
            wifi: p.WIFI,
            low_power: p.LPWR,
        },
    )
    .await;
}
