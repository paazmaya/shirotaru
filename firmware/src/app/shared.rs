//! Channels, flags and the watchdog shared between tasks.
//!
//! One core runs one thread-mode executor; the critical-section mutexes only
//! exist so that these can be `static`s.

use core::cell::{Cell, RefCell};

use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_time::Instant;
use esp_hal::peripherals::TIMG1;
use esp_hal::timer::timg::{MwdtStage, Wdt};
use shirotaru_firmware::config::{WATCHDOG_TIMEOUT_MS, beat as beats};
use shirotaru_firmware::hal::Clock;
use shirotaru_fw_logic::control::BatchSizes;
use shirotaru_fw_logic::health::Heartbeat;
use shirotaru_fw_logic::packetizer::{ImuBatch, MagBatch};
use shirotaru_proto::{End, IMU_BATCH_STANDARD, MagInfo, PACKET_MS_STANDARD};

type Shared<T> = Mutex<CriticalSectionRawMutex, T>;

/// Microseconds since boot.
pub fn now_us() -> u64 {
    Instant::now().as_micros()
}

/// [`Clock`] over the system timer.
pub struct Uptime;

impl Clock for Uptime {
    fn now_us(&self) -> u64 {
        now_us()
    }
}

/// What the sensor tasks tell the buffer task.
// The follower has only one end, so it ignores the `end` of the state reports.
#[cfg_attr(feature = "topology-paired-follower", allow(dead_code))]
pub enum SensorMsg {
    /// A full IMU batch.
    Imu(ImuBatch),
    /// A full magnetometer batch.
    Mag(MagBatch),
    /// The IMU identity or its counters changed.
    ImuState {
        end: End,
        who_am_i: u8,
        bus_errors: u32,
        overruns: u32,
    },
    /// The magnetometer identity or its counters changed.
    MagState {
        end: End,
        info: MagInfo,
        bus_errors: u32,
        skipped: u32,
        overflows: u32,
    },
}

/// `PACKET_CH` of the plan.
pub static PACKETS: Channel<CriticalSectionRawMutex, SensorMsg, 8> = Channel::new();

static BATCH: Shared<Cell<BatchSizes>> = Mutex::new(Cell::new(BatchSizes {
    imu: IMU_BATCH_STANDARD,
    packet_ms: PACKET_MS_STANDARD,
}));

/// Packet sizes the sensor tasks must use now.
pub fn batch_sizes() -> BatchSizes {
    BATCH.lock(Cell::get)
}

/// Changes the packet sizes.
pub fn set_batch_sizes(sizes: BatchSizes) {
    BATCH.lock(|cell| cell.set(sizes));
}

static DROPPED: Shared<Cell<u32>> = Mutex::new(Cell::new(0));

/// Counts a message lost because a channel was full.
pub fn count_dropped() {
    DROPPED.lock(|cell| cell.set(cell.get().saturating_add(1)));
}

/// Losses since the last call.
pub fn take_dropped() -> u32 {
    DROPPED.lock(|cell| cell.replace(0))
}

/// Queues a sample batch without ever blocking the sensor.
pub fn publish(message: SensorMsg) {
    if PACKETS.try_send(message).is_err() {
        count_dropped();
    }
}

static STOP: Shared<Cell<Option<bool>>> = Mutex::new(Cell::new(None));

/// Tells the sensor tasks to shut down before deep sleep. With `keep_wake`
/// the blue IMU stays armed for motion wake.
pub fn request_stop(keep_wake: bool) {
    STOP.lock(|cell| cell.set(Some(keep_wake)));
}

/// `Some(keep_wake)` once shutting down.
pub fn stop_requested() -> Option<bool> {
    STOP.lock(Cell::get)
}

/// One message per sensor task that has shut its sensors down.
pub static STOPPED: Channel<CriticalSectionRawMutex, (), 2> = Channel::new();

struct Watchdog {
    timer: Wdt<TIMG1<'static>>,
    heartbeat: Heartbeat,
}

static WATCHDOG: Shared<RefCell<Option<Watchdog>>> = Mutex::new(RefCell::new(None));

/// Enables the hardware watchdog; every task in [`beats::ALL`] must check in.
pub fn start_watchdog(mut timer: Wdt<TIMG1<'static>>) {
    timer.set_timeout(
        MwdtStage::Stage0,
        esp_hal::time::Duration::from_millis(WATCHDOG_TIMEOUT_MS),
    );
    timer.enable();
    timer.feed();
    WATCHDOG.lock(|cell| {
        cell.replace(Some(Watchdog {
            timer,
            heartbeat: Heartbeat::new(beats::ALL),
        }));
    });
}

/// A task is alive.
pub fn beat(task: u8) {
    WATCHDOG.lock(|cell| {
        if let Some(watchdog) = cell.borrow_mut().as_mut()
            && watchdog.heartbeat.beat(task)
        {
            watchdog.timer.feed();
        }
    });
}

/// Disables the watchdog for the shutdown sequence.
pub fn stop_watchdog() {
    WATCHDOG.lock(|cell| {
        if let Some(mut watchdog) = cell.take() {
            watchdog.timer.disable();
        }
    });
}
