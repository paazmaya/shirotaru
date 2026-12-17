//! The gateway role (`single` and the `paired` master): start-up, the buffer,
//! button and battery tasks, and the power-down sequence.

use core::cell::RefCell;

use defmt::info;
use embassy_executor::Spawner;
use embassy_futures::select::{Either, Either3, select, select3};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Instant, Ticker, Timer, with_timeout};
use esp_hal::analog::adc::{Adc, AdcCalCurve, AdcConfig, Attenuation};
use esp_hal::gpio::{Input, InputConfig, Pull};
use esp_hal::peripherals::{ADC1, BT, FLASH, LPWR, TIMG1};
use esp_hal::timer::timg::Wdt;
use esp_radio::ble::controller::BleConnector;
use shirotaru_firmware::config::{
    BATTERY_INTERVAL_US, BATTERY_SAMPLES, POWER_NOTICE_TIMEOUT_MS, beat as beats, device_name,
};
use shirotaru_firmware::gateway::{GatewayConfig, GatewayCore};
use shirotaru_fw_logic::battery::cell_mv;
use shirotaru_fw_logic::button::{BootHold, BootHoldDetector, DEBOUNCE_US, Debouncer};
use shirotaru_fw_logic::txqueue::RING_BYTES_PER_END;
use shirotaru_proto::ButtonEvent;
use static_cell::{ConstStaticCell, StaticCell};

use super::i2c::SharedBus;
use super::shared::{
    self, PACKETS, STOPPED, SensorMsg, count_dropped, now_us, set_batch_sizes, stop_requested,
};
use super::storage::Storage;
use super::{FW_VERSION, STICK_ID, ble, mac_address, sensors, sleep};
use crate::board;

/// The gateway state. Borrow it only between `await` points.
pub type Core = RefCell<GatewayCore<RING_BYTES_PER_END>>;

static CORE: ConstStaticCell<Core> = ConstStaticCell::new(RefCell::new(GatewayCore::new()));

/// `EVENT_CH` of the plan.
static EVENTS: Channel<CriticalSectionRawMutex, ButtonEvent, 8> = Channel::new();
/// The stick has been still for the whole timeout.
static SLEEP_DUE: Signal<CriticalSectionRawMutex, ()> = Signal::new();
/// A central connected: measure the battery now.
pub static BATTERY_NOW: Signal<CriticalSectionRawMutex, ()> = Signal::new();
/// The button pin, handed back once released, to arm it for wake.
static BUTTON_PIN: Signal<CriticalSectionRawMutex, Input<'static>> = Signal::new();

/// The peripherals of this role.
pub struct Hardware {
    pub bus: &'static SharedBus,
    pub watchdog: Wdt<TIMG1<'static>>,
    pub button: board::ButtonPin,
    pub battery: board::BatteryPin,
    pub adc: ADC1<'static>,
    pub flash: FLASH<'static>,
    pub bluetooth: BT<'static>,
    #[cfg(feature = "espnow")]
    pub wifi: esp_hal::peripherals::WIFI<'static>,
    pub low_power: LPWR<'static>,
}

/// `true` if the button was held long enough to clear the bond.
async fn bond_reset_requested(button: &Input<'static>) -> bool {
    let hold = BootHoldDetector::new(now_us());
    loop {
        match hold.update(button.is_low(), now_us()) {
            BootHold::Waiting => Timer::after_millis(50).await,
            BootHold::Released => return false,
            BootHold::ClearBond => return true,
        }
    }
}

/// Runs the gateway until it goes to deep sleep. This is the `power_task`.
pub async fn run(spawner: Spawner, hardware: Hardware) -> ! {
    let button = Input::new(hardware.button, InputConfig::default().with_pull(Pull::Up));
    // Let the pull-up charge the line before the first reading.
    Timer::after_millis(1).await;
    let clear_bond = bond_reset_requested(&button).await;

    // A new epoch.
    let mut storage = Storage::open(hardware.flash);
    storage.settings.boot_id = storage.settings.boot_id.wrapping_add(1);
    if clear_bond {
        info!("bond cleared by button hold");
        storage.settings.bond = None;
    }
    storage.save();
    let boot_id = storage.settings.boot_id;

    let mac = mac_address();
    let core: &'static Core = CORE.take();
    core.borrow_mut().start(
        GatewayConfig {
            topology: board::TOPOLOGY,
            stick_id: STICK_ID,
            mac,
            fw_version: FW_VERSION,
            battery_sense: board::BATTERY_FITTED,
            i2c_switch: board::SWITCH_ADDRESS.is_some(),
        },
        &storage.settings,
        now_us(),
    );
    if storage.settings.bond.is_none() && !clear_bond {
        core.borrow_mut().set_pairing_open(false);
    }
    static STORAGE: StaticCell<RefCell<Storage>> = StaticCell::new();
    let storage: &'static RefCell<Storage> = STORAGE.init(RefCell::new(storage));
    info!("gateway boot {} stick {}", boot_id, STICK_ID);

    spawner.spawn(sensors::imu_task(hardware.bus).expect("one instance"));
    spawner.spawn(sensors::mag_task(hardware.bus).expect("one instance"));
    spawner.spawn(button_task(button).expect("one instance"));
    spawner.spawn(tx_buffer_task(core).expect("one instance"));
    spawner.spawn(battery_task(core, hardware.adc, hardware.battery).expect("one instance"));
    // Wi-Fi first: coexistence is configured before Bluetooth starts.
    #[cfg(feature = "espnow")]
    super::radio::start_master(spawner, hardware.wifi, core);
    let connector = BleConnector::new(hardware.bluetooth, Default::default())
        .expect("the BLE controller starts");
    spawner.spawn(
        ble::ble_task(
            connector,
            core,
            storage,
            device_name(STICK_ID),
            mac,
            clear_bond,
        )
        .expect("one instance"),
    );
    shared::start_watchdog(hardware.watchdog);

    SLEEP_DUE.wait().await;
    info!("no motion, going to sleep");
    shared::stop_watchdog();
    // PowerNotice first, while everything still works.
    ble::announce_sleep(Duration::from_millis(POWER_NOTICE_TIMEOUT_MS)).await;
    #[cfg(feature = "espnow")]
    super::radio::announce_sleep().await;
    shared::request_stop(false);
    // A hung bus must not keep the board awake.
    let _ = with_timeout(Duration::from_secs(2), async {
        STOPPED.receive().await;
        STOPPED.receive().await;
    })
    .await;
    // Sleeping with the button held would wake at once.
    let button = BUTTON_PIN.wait().await;
    sleep::until_button(hardware.low_power, button)
}

#[embassy_executor::task]
async fn button_task(mut button: Input<'static>) {
    let mut debouncer = Debouncer::new(DEBOUNCE_US, button.is_low());
    loop {
        if let Some(event) = debouncer.update(button.is_low(), now_us())
            && EVENTS.try_send(event).is_err()
        {
            count_dropped();
        }
        if stop_requested().is_some() && button.is_high() && debouncer.deadline_us().is_none() {
            break;
        }
        // The periodic wake covers an edge missed between reading and waiting.
        let fallback = Instant::now() + Duration::from_millis(20);
        let wake = debouncer
            .deadline_us()
            .map_or(fallback, |at| Instant::from_micros(at).min(fallback));
        select(button.wait_for_any_edge(), Timer::at(wake)).await;
    }
    BUTTON_PIN.signal(button);
}

/// Owns the flow into the ring buffers and the periodic gateway work.
#[embassy_executor::task]
async fn tx_buffer_task(core: &'static Core) {
    let mut ticker = Ticker::every(Duration::from_millis(50));
    let mut sleeping = false;
    loop {
        let next = select3(PACKETS.receive(), EVENTS.receive(), ticker.next()).await;
        {
            let mut core = core.borrow_mut();
            match next {
                Either3::First(message) => match message {
                    SensorMsg::Imu(batch) => core.imu(&batch, now_us()),
                    SensorMsg::Mag(batch) => core.mag(&batch),
                    SensorMsg::ImuState {
                        end,
                        who_am_i,
                        bus_errors,
                        overruns,
                    } => {
                        core.set_imu(end, who_am_i);
                        core.set_imu_counters(end, bus_errors, overruns);
                    }
                    SensorMsg::MagState {
                        end,
                        info,
                        bus_errors,
                        skipped,
                        overflows,
                    } => {
                        core.set_mag(end, info);
                        core.set_mag_counters(end, bus_errors, skipped, overflows);
                    }
                },
                Either3::Second(event) => core.button(event, now_us()),
                Either3::Third(()) => {}
            }
            core.count_dropped(shared::take_dropped());
            if core.tick(now_us()) && !sleeping {
                sleeping = true;
                SLEEP_DUE.signal(());
            }
            set_batch_sizes(core.batch_sizes());
        }
        shared::beat(beats::TX);
    }
}

#[embassy_executor::task]
async fn battery_task(core: &'static Core, adc: ADC1<'static>, pin: board::BatteryPin) {
    let mut config = AdcConfig::new();
    // eFuse-calibrated readings in millivolts.
    let mut pin =
        config.enable_pin_with_cal::<_, AdcCalCurve<ADC1<'static>>>(pin, Attenuation::_11dB);
    let mut adc = Adc::new(adc, config).into_async();
    loop {
        let mut samples = [0u16; BATTERY_SAMPLES];
        for sample in &mut samples {
            *sample = adc.read_oneshot(&mut pin).await;
        }
        core.borrow_mut().battery(cell_mv(&samples));
        match select(Timer::after_micros(BATTERY_INTERVAL_US), BATTERY_NOW.wait()).await {
            Either::First(()) | Either::Second(()) => {}
        }
    }
}
