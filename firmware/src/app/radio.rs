//! `espnow_task` set-up, and the master's side of the board-to-board link.

use esp_hal::peripherals::WIFI;
use esp_radio::esp_now::{EspNowManager, EspNowReceiver, EspNowSender};
#[cfg(feature = "topology-paired-master")]
use esp_radio::wifi::PowerSaveMode;
use esp_radio::wifi::{ControllerConfig, WifiController};

#[cfg(feature = "topology-paired-master")]
pub use master::{announce_sleep, start_master};

use super::ESPNOW_CHANNEL;

/// The radio halves, plus the controller that keeps Wi-Fi running.
// The master only holds the controller and manager to keep them alive.
#[cfg_attr(feature = "topology-paired-master", allow(dead_code))]
pub struct EspNowRadio {
    pub controller: WifiController<'static>,
    pub manager: EspNowManager,
    pub sender: EspNowSender,
    pub receiver: EspNowReceiver,
}

/// Starts Wi-Fi on the fixed channel and ESP-NOW on top of it. On the master
/// this must happen before the Bluetooth controller starts.
pub fn start(wifi: WIFI<'static>) -> EspNowRadio {
    // The station never joins a network; it must not power down for that.
    let config = ControllerConfig::default().with_sta_disconnected_pm(false);
    #[allow(unused_mut)] // Only the master changes the power saving mode.
    let mut controller = WifiController::new(wifi, config).expect("the Wi-Fi radio starts");
    // ESP-IDF coexistence requires modem sleep while Bluetooth is running.
    #[cfg(feature = "topology-paired-master")]
    controller
        .set_power_saving(PowerSaveMode::Minimum)
        .expect("modem sleep can be set");
    let (manager, sender, receiver) = controller.esp_now().split();
    manager
        .set_channel(ESPNOW_CHANNEL)
        .expect("the channel was checked at build time");
    EspNowRadio {
        controller,
        manager,
        sender,
        receiver,
    }
}

#[cfg(feature = "topology-paired-master")]
mod master {
    use embassy_executor::Spawner;
    use embassy_futures::select::{Either3, select3};
    use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
    use embassy_sync::signal::Signal;
    use embassy_time::{Duration, Ticker, Timer, with_timeout};
    use esp_hal::peripherals::WIFI;
    use esp_radio::esp_now::BROADCAST_ADDRESS;
    use shirotaru_firmware::config::{BEACON_INTERVAL_US, SLEEP_BEACONS};
    use shirotaru_proto::MAX_FRAME_LEN;

    use super::EspNowRadio;
    use crate::app::gateway::Core;
    use crate::app::shared::now_us;

    static SLEEP: Signal<CriticalSectionRawMutex, ()> = Signal::new();
    static SLEEP_SENT: Signal<CriticalSectionRawMutex, ()> = Signal::new();

    /// Starts the radio and its task.
    pub fn start_master(spawner: Spawner, wifi: WIFI<'static>, core: &'static Core) {
        let radio = super::start(wifi);
        spawner.spawn(master_task(radio, core).expect("one instance"));
    }

    /// Tells the follower to sleep and waits until the beacons are out.
    pub async fn announce_sleep() {
        SLEEP.signal(());
        let _ = with_timeout(Duration::from_millis(500), SLEEP_SENT.wait()).await;
    }

    async fn beacon(radio: &mut EspNowRadio, core: &'static Core, sleep: bool) {
        let mut buf = [0; MAX_FRAME_LEN];
        let len = core.borrow_mut().beacon_frame(now_us(), sleep, &mut buf);
        // A lost beacon is covered by the next one.
        let _ = radio
            .sender
            .send_async(&BROADCAST_ADDRESS, &buf[..len])
            .await;
    }

    #[embassy_executor::task]
    async fn master_task(mut radio: EspNowRadio, core: &'static Core) {
        let mut ticker = Ticker::every(Duration::from_micros(BEACON_INTERVAL_US));
        loop {
            match select3(radio.receiver.receive_async(), ticker.next(), SLEEP.wait()).await {
                Either3::First(frame) => {
                    core.borrow_mut()
                        .follower_frame(frame.info.src_address, frame.data(), now_us())
                }
                Either3::Second(()) => beacon(&mut radio, core, false).await,
                Either3::Third(()) => {
                    for _ in 0..SLEEP_BEACONS {
                        beacon(&mut radio, core, true).await;
                        Timer::after_millis(20).await;
                    }
                    SLEEP_SENT.signal(());
                    // Keep the Wi-Fi controller alive until deep sleep.
                    core::future::pending::<()>().await;
                }
            }
        }
    }
}
