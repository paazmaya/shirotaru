//! Deep sleep with the wake source of each role. Never returns: waking is a
//! reset, which starts a new epoch.
//!
//! A pin wakes the chip only while it is listening, and the GPIO interrupt
//! handler stops a pin from listening. Arming and sleeping therefore happen with
//! interrupts masked, so that a level that is already active cannot disarm it.

use esp_hal::gpio::{Event, Input, WakeupConfig};
use esp_hal::peripherals::LPWR;
use esp_hal::rtc_cntl::sleep::{LowPower, RtcSleepConfig};

fn arm(pin: &mut Input<'static>, level: Event) {
    pin.listen(level);
    // Panicking resets the board, which is better than sleeping forever.
    pin.apply_wakeup_config(&WakeupConfig::default().with_low_power_path(true))
        .expect("wake pins are in GPIO0-5");
}

/// Gateway: wake on a button press only.
#[cfg(feature = "gateway")]
pub fn until_button(low_power: LPWR<'static>, mut button: Input<'static>) -> ! {
    let mut low_power = LowPower::new(low_power);
    critical_section::with(|_| {
        arm(&mut button, Event::LowLevel);
        low_power.sleep_deep(RtcSleepConfig::deep())
    })
}

/// Follower: wake on motion, or on a timer without an INT1 line.
#[cfg(feature = "topology-paired-follower")]
pub fn until_motion(low_power: LPWR<'static>, int1: Option<Input<'static>>) -> ! {
    use shirotaru_firmware::config::FOLLOWER_TIMER_WAKE_US;

    let mut low_power = LowPower::new(low_power);
    critical_section::with(|_| {
        // The pin must stay configured until the chip sleeps.
        let _armed = match int1 {
            Some(mut pin) => {
                arm(&mut pin, Event::HighLevel);
                Some(pin)
            }
            None => {
                low_power.set_wakeup_deadline(
                    esp_hal::time::Instant::now()
                        + esp_hal::time::Duration::from_micros(FOLLOWER_TIMER_WAKE_US),
                );
                None
            }
        };
        low_power.sleep_deep(RtcSleepConfig::deep())
    })
}
