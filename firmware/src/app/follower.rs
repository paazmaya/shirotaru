//! The `paired` follower role: sample, synchronise, forward over ESP-NOW and
//! sleep when the master says so or goes silent.

use defmt::{info, warn};
use embassy_executor::Spawner;
use embassy_futures::select::{Either3, select3};
use embassy_time::{Duration, Timer, with_timeout};
use esp_hal::gpio::{Input, InputConfig, Pull};
use esp_hal::peripherals::{LPWR, TIMG1, WIFI};
use esp_hal::rtc_cntl::{WakeupSource, wakeup_cause};
use esp_hal::timer::timg::Wdt;
use esp_radio::esp_now::{EspNowSender, EspNowWifiInterface, PeerInfo};
use shirotaru_firmware::config::{FOLLOWER_LISTEN_US, beat as beats};
use shirotaru_firmware::follower::{FollowerConfig, FollowerCore};
use shirotaru_firmware::hal::RadioSend;
use shirotaru_fw_logic::sync::LOST_AFTER_US;
use shirotaru_fw_logic::txqueue::RING_BYTES_PER_END;
use shirotaru_proto::{EndDiagnostics, MagInfo};
use static_cell::ConstStaticCell;

use super::i2c::SharedBus;
use super::shared::{self, PACKETS, STOPPED, SensorMsg, now_us, set_batch_sizes};
use super::{FW_VERSION, STICK_ID, mac_address, radio, sensors, sleep};
use crate::board;

type Core = FollowerCore<RING_BYTES_PER_END>;

static CORE: ConstStaticCell<Core> = ConstStaticCell::new(FollowerCore::new());

/// The peripherals of this role.
pub struct Hardware {
    pub bus: &'static SharedBus,
    pub watchdog: Wdt<TIMG1<'static>>,
    pub int1: board::Int1Pin,
    pub wifi: WIFI<'static>,
    pub low_power: LPWR<'static>,
}

struct Sender(EspNowSender);

impl RadioSend for Sender {
    async fn send(&mut self, peer: [u8; 6], frame: &[u8]) -> bool {
        self.0.send_async(&peer, frame).await.is_ok()
    }
}

/// The local sensor state, as reported to the master.
#[derive(Default)]
struct Sensors {
    who_am_i: u8,
    mag: MagInfo,
    counters: EndDiagnostics,
}

impl Sensors {
    fn apply(&mut self, message: SensorMsg, core: &mut Core) {
        match message {
            SensorMsg::Imu(batch) => core.imu(&batch, now_us()),
            SensorMsg::Mag(batch) => core.mag(&batch),
            SensorMsg::ImuState {
                who_am_i,
                bus_errors,
                overruns,
                ..
            } => {
                self.who_am_i = who_am_i;
                self.counters.imu_bus_errors = bus_errors;
                self.counters.fifo_overruns = overruns;
                core.set_sensors(self.who_am_i, self.mag);
                core.set_counters(self.counters);
            }
            SensorMsg::MagState {
                info,
                bus_errors,
                skipped,
                overflows,
                ..
            } => {
                self.mag = info;
                self.counters.mag_bus_errors = bus_errors;
                self.counters.mag_skipped = skipped;
                self.counters.mag_overflow = overflows;
                core.set_sensors(self.who_am_i, self.mag);
                core.set_counters(self.counters);
            }
        }
    }
}

/// Runs the follower until it goes to deep sleep.
pub async fn run(spawner: Spawner, hardware: Hardware) -> ! {
    // A timer wake only listens briefly for the master.
    let first_wait_us = if wakeup_cause().contains(WakeupSource::Timer) {
        FOLLOWER_LISTEN_US
    } else {
        LOST_AFTER_US
    };

    let core = CORE.take();
    core.start(
        FollowerConfig {
            stick_id: STICK_ID,
            mac: mac_address(),
            fw_version: FW_VERSION,
            wake_pin_fitted: board::INT1_FITTED,
        },
        first_wait_us,
        now_us(),
    );
    info!("follower of stick {}", STICK_ID);

    spawner.spawn(sensors::imu_task(hardware.bus).expect("one instance"));
    spawner.spawn(sensors::mag_task(hardware.bus).expect("one instance"));

    // The controller must stay alive for as long as the radio is used.
    let radio::EspNowRadio {
        controller: _controller,
        manager,
        sender,
        mut receiver,
    } = radio::start(hardware.wifi);
    let mut sender = Sender(sender);
    let mut sensors = Sensors::default();
    shared::start_watchdog(hardware.watchdog);

    while !core.should_sleep(now_us()) {
        match select3(
            receiver.receive_async(),
            PACKETS.receive(),
            Timer::after_millis(5),
        )
        .await
        {
            Either3::First(frame) => {
                let source = frame.info.src_address;
                if let Some(master) = core.receive(source, frame.data(), now_us())
                    && !manager.peer_exists(&master)
                    && manager
                        .add_peer(PeerInfo {
                            interface: EspNowWifiInterface::Station,
                            peer_address: master,
                            lmk: None,
                            channel: None,
                            encrypt: false,
                        })
                        .is_err()
                {
                    warn!("adding the master as a peer failed");
                }
                set_batch_sizes(core.batch_sizes());
            }
            Either3::Second(message) => sensors.apply(message, core),
            Either3::Third(()) => {}
        }
        core.count_dropped(shared::take_dropped());
        core.pump(&mut sender, now_us()).await;
        // The follower has no battery or button task; this loop is its
        // buffer task.
        shared::beat(beats::TX);
    }

    info!("going to sleep");
    shared::stop_watchdog();
    shared::request_stop(board::INT1_FITTED);
    let _ = with_timeout(Duration::from_secs(2), async {
        STOPPED.receive().await;
        STOPPED.receive().await;
    })
    .await;
    let int1 = board::INT1_FITTED
        .then(|| Input::new(hardware.int1, InputConfig::default().with_pull(Pull::Down)));
    sleep::until_motion(hardware.low_power, int1)
}
