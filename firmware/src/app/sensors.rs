//! `imu_poll_task` and `mag_poll_task`.

use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_time::{Delay, Duration, Ticker};
use heapless::Vec;
use shirotaru_firmware::bus::MuxedI2c;
use shirotaru_firmware::config::{IMU_POLL_US, MAG_POLL_US, beat as beats};
use shirotaru_firmware::lsm6ds3::Lsm6ds3;
use shirotaru_firmware::mag::Magnetometer;
use shirotaru_firmware::poll::{ImuChannel, MagChannel};
use shirotaru_proto::{End, MagInfo};

use super::i2c::{EspBus, SharedBus};
use super::shared::{
    PACKETS, STOPPED, SensorMsg, Uptime, batch_sizes, beat, publish, stop_requested,
};
use crate::board;

type Wire = MuxedI2c<'static, NoopRawMutex, EspBus>;
/// Last reported `WHO_AM_I`, bus errors and FIFO overruns.
type ImuState = Option<(u8, u32, u32)>;

/// Reports a state change; kept pending while the channel is full.
fn report<T: PartialEq + Copy>(last: &mut Option<T>, now: T, message: impl FnOnce(T) -> SensorMsg) {
    if *last != Some(now) && PACKETS.try_send(message(now)).is_ok() {
        *last = Some(now);
    }
}

#[embassy_executor::task]
pub async fn imu_task(bus: &'static SharedBus) {
    type Imu = ImuChannel<Lsm6ds3<Wire, Delay>>;
    let mut imus: Vec<(End, Imu, ImuState), 2> = Vec::new();
    for &(end, switch_channel) in board::ENDS {
        let driver = Lsm6ds3::new(MuxedI2c::new(bus, switch_channel), Delay);
        let _ = imus.push((end, ImuChannel::new(end, driver), None));
    }

    let mut ticker = Ticker::every(Duration::from_micros(IMU_POLL_US));
    loop {
        if let Some(keep_wake) = stop_requested() {
            for (end, imu, _) in &mut imus {
                imu.shutdown(keep_wake && *end == End::Blue).await;
            }
            STOPPED.send(()).await;
            return;
        }
        let batch = batch_sizes().imu;
        for (end, imu, last) in &mut imus {
            let end = *end;
            imu.poll(&Uptime, batch, |batch| publish(SensorMsg::Imu(batch)))
                .await;
            let (bus_errors, overruns) = imu.counters();
            report(
                last,
                (imu.who_am_i(), bus_errors, overruns),
                |(who_am_i, bus_errors, overruns)| SensorMsg::ImuState {
                    end,
                    who_am_i,
                    bus_errors,
                    overruns,
                },
            );
        }
        beat(beats::IMU);
        ticker.next().await;
    }
}

#[embassy_executor::task]
pub async fn mag_task(bus: &'static SharedBus) {
    type Mag = MagChannel<Magnetometer<Wire, Delay>>;
    type State = (MagInfo, (u32, u32, u32));
    let mut mags: Vec<(End, Mag, Option<State>), 2> = Vec::new();
    for &(end, switch_channel) in board::ENDS {
        let driver = Magnetometer::new(MuxedI2c::new(bus, switch_channel), Delay);
        let mut mag = MagChannel::new(end, driver);
        mag.detect().await;
        let _ = mags.push((end, mag, None));
    }

    let mut ticker = Ticker::every(Duration::from_micros(MAG_POLL_US));
    loop {
        if stop_requested().is_some() {
            for (_, mag, _) in &mut mags {
                mag.shutdown().await;
            }
            STOPPED.send(()).await;
            return;
        }
        let packet_ms = batch_sizes().packet_ms;
        for (end, mag, last) in &mut mags {
            let end = *end;
            if let Some(batch) = mag.poll(&Uptime, packet_ms).await {
                publish(SensorMsg::Mag(batch));
            }
            report(
                last,
                (mag.info(), mag.counters()),
                |(info, (bus_errors, skipped, overflows))| SensorMsg::MagState {
                    end,
                    info,
                    bus_errors,
                    skipped,
                    overflows,
                },
            );
        }
        beat(beats::MAG);
        ticker.next().await;
    }
}
