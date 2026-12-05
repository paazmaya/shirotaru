//! Stick ownership, shared settings and the timeout policy
//! (plan.md §3.5, decisions D48–D50, D16).

use shirotaru_proto::{
    Ack, Activity, ClientKind, Command, CommandResult, ConfigReport, IMU_BATCH_SMALL,
    IMU_BATCH_STANDARD, Owner, PACKET_MS_LOW_LATENCY, PACKET_MS_STANDARD, StreamProfile,
    TIMEOUT_DEFAULT_S, TIMEOUT_MAX_S, TIMEOUT_MIN_S,
};

use crate::US_PER_S;

/// How long the activity survives a disconnect, counted from the last
/// acknowledged data progress.
pub const ACTIVITY_RETENTION_US: u64 = 30 * US_PER_S;

/// Packet sizes in force.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchSizes {
    /// IMU samples per packet.
    pub imu: u8,
    /// Magnetometer packet duration in milliseconds.
    pub packet_ms: u16,
}

/// Batch sizes for a profile and the negotiated ATT MTU (`None` before the
/// exchange).
pub fn batch_sizes(profile: StreamProfile, small_mtu: bool) -> BatchSizes {
    match profile {
        StreamProfile::Standard => BatchSizes {
            imu: if small_mtu {
                IMU_BATCH_SMALL
            } else {
                IMU_BATCH_STANDARD
            },
            packet_ms: PACKET_MS_STANDARD,
        },
        StreamProfile::LowLatency => BatchSizes {
            imu: IMU_BATCH_SMALL,
            packet_ms: PACKET_MS_LOW_LATENCY,
        },
    }
}

/// What a command changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// Result reported to the app.
    pub result: CommandResult,
    /// The timeouts changed and must be persisted.
    pub persist: bool,
    /// Ownership ended with `Release`.
    pub released: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Session {
    client: ClientKind,
    nonce: u32,
}

/// Ownership and settings state of the gateway.
#[derive(Debug, Clone)]
pub struct Control {
    owner: Option<Session>,
    last_client: Option<ClientKind>,
    idle_s: u16,
    active_s: u16,
    activity: Activity,
    profile: StreamProfile,
    last_result: CommandResult,
    connected: bool,
    last_progress_us: u64,
}

fn valid_timeout(seconds: u16) -> bool {
    (TIMEOUT_MIN_S..=TIMEOUT_MAX_S).contains(&seconds)
}

impl Default for Control {
    fn default() -> Self {
        Self::new()
    }
}

impl Control {
    /// Unowned, default timeouts.
    pub const fn new() -> Self {
        Self {
            owner: None,
            last_client: None,
            idle_s: TIMEOUT_DEFAULT_S,
            active_s: TIMEOUT_DEFAULT_S,
            activity: Activity::Idle,
            profile: StreamProfile::Standard,
            last_result: CommandResult::Ok,
            connected: false,
            last_progress_us: 0,
        }
    }

    /// Restores persisted timeouts; invalid values keep the default.
    pub fn load_timeouts(&mut self, idle_s: u16, active_s: u16) {
        if valid_timeout(idle_s) {
            self.idle_s = idle_s;
        }
        if valid_timeout(active_s) {
            self.active_s = active_s;
        }
    }

    /// Idle and active timeouts in seconds.
    pub const fn timeouts(&self) -> (u16, u16) {
        (self.idle_s, self.active_s)
    }

    fn owns(&self, nonce: u32) -> bool {
        self.owner.is_some_and(|s| s.nonce == nonce)
    }

    /// `true` while an app holds the stick.
    pub const fn is_owned(&self) -> bool {
        self.owner.is_some()
    }

    /// Applies one command.
    pub fn handle(&mut self, command: Command, now_us: u64) -> Outcome {
        self.expire(now_us);
        let mut persist = false;
        let mut released = false;
        let result = match command {
            Command::Claim { client, nonce } => {
                if self.owner.is_some() {
                    CommandResult::Busy
                } else {
                    self.owner = Some(Session { client, nonce });
                    // Only the same app may resume a retained recording.
                    if self.last_client != Some(client) {
                        self.activity = Activity::Idle;
                    }
                    self.last_client = Some(client);
                    self.profile = StreamProfile::Standard;
                    CommandResult::Ok
                }
            }
            Command::Release { nonce } if self.owns(nonce) => {
                self.owner = None;
                self.activity = Activity::Idle;
                self.profile = StreamProfile::Standard;
                released = true;
                CommandResult::Ok
            }
            Command::SetTimeouts {
                nonce,
                idle_s,
                active_s,
            } if self.owns(nonce) => {
                if valid_timeout(idle_s) && valid_timeout(active_s) {
                    persist = (idle_s, active_s) != self.timeouts();
                    self.idle_s = idle_s;
                    self.active_s = active_s;
                    CommandResult::Ok
                } else {
                    CommandResult::OutOfRange
                }
            }
            Command::SetActivity { nonce, activity } if self.owns(nonce) => {
                self.activity = activity;
                CommandResult::Ok
            }
            Command::SetStreamProfile { nonce, profile } if self.owns(nonce) => {
                self.profile = profile;
                CommandResult::Ok
            }
            _ => CommandResult::NotOwner,
        };
        self.last_result = result;
        Outcome {
            result,
            persist,
            released,
        }
    }

    /// A central connected.
    pub fn connect(&mut self, now_us: u64) {
        self.expire(now_us);
        self.connected = true;
    }

    /// The central disconnected: ownership ends, activity is retained.
    pub fn disconnect(&mut self) {
        self.connected = false;
        self.owner = None;
        self.profile = StreamProfile::Standard;
    }

    /// Data was acknowledged.
    pub fn progress(&mut self, now_us: u64) {
        self.last_progress_us = now_us;
    }

    /// Falls back to idle once the retention window has passed.
    pub fn expire(&mut self, now_us: u64) {
        if !self.connected && now_us.saturating_sub(self.last_progress_us) > ACTIVITY_RETENTION_US {
            self.activity = Activity::Idle;
        }
    }

    /// `true` if the acknowledgement is from the current owner and boot.
    pub fn accepts_ack(&self, ack: &Ack, boot_id: u32) -> bool {
        ack.boot_id == boot_id && self.owns(ack.nonce)
    }

    /// Current activity.
    pub const fn activity(&self) -> Activity {
        self.activity
    }

    /// Current stream profile.
    pub const fn profile(&self) -> StreamProfile {
        self.profile
    }

    /// Stillness timeout that applies now.
    pub fn timeout_us(&self) -> u64 {
        let seconds = match self.activity {
            Activity::Idle => self.idle_s,
            Activity::Active => self.active_s,
        };
        u64::from(seconds) * US_PER_S
    }

    /// The `Config` characteristic value.
    pub fn report(&self) -> ConfigReport {
        ConfigReport {
            owner: match self.owner {
                None => Owner::None,
                Some(Session {
                    client: ClientKind::Trainer,
                    ..
                }) => Owner::Trainer,
                Some(Session {
                    client: ClientKind::Game,
                    ..
                }) => Owner::Game,
            },
            idle_timeout_s: self.idle_s,
            active_timeout_s: self.active_s,
            activity: self.activity,
            profile: self.profile,
            last_result: self.last_result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLAIM: Command = Command::Claim {
        client: ClientKind::Trainer,
        nonce: 7,
    };

    fn owned() -> Control {
        let mut c = Control::default();
        c.connect(0);
        assert_eq!(c.handle(CLAIM, 0).result, CommandResult::Ok);
        c
    }

    #[test]
    fn first_app_wins() {
        let mut c = owned();
        let other = Command::Claim {
            client: ClientKind::Game,
            nonce: 8,
        };
        assert_eq!(c.handle(other, 1).result, CommandResult::Busy);
        assert_eq!(c.report().owner, Owner::Trainer);
        assert_eq!(c.report().last_result, CommandResult::Busy);
        assert_eq!(
            c.handle(Command::Release { nonce: 8 }, 2).result,
            CommandResult::NotOwner
        );
        let outcome = c.handle(Command::Release { nonce: 7 }, 3);
        assert!(outcome.released);
        assert!(!c.is_owned());
        assert_eq!(c.handle(other, 4).result, CommandResult::Ok);
        assert_eq!(c.report().owner, Owner::Game);
    }

    #[test]
    fn every_command_except_claim_needs_the_nonce() {
        let mut c = owned();
        for command in [
            Command::SetTimeouts {
                nonce: 1,
                idle_s: 60,
                active_s: 60,
            },
            Command::SetActivity {
                nonce: 1,
                activity: Activity::Active,
            },
            Command::SetStreamProfile {
                nonce: 1,
                profile: StreamProfile::LowLatency,
            },
        ] {
            assert_eq!(c.handle(command, 0).result, CommandResult::NotOwner);
        }
        assert_eq!(c.activity(), Activity::Idle);
    }

    #[test]
    fn timeouts_are_range_checked_and_persisted() {
        let mut c = owned();
        let set = |idle_s, active_s| Command::SetTimeouts {
            nonce: 7,
            idle_s,
            active_s,
        };
        for (idle, active) in [(9, 60), (60, 3601)] {
            let o = c.handle(set(idle, active), 0);
            assert_eq!((o.result, o.persist), (CommandResult::OutOfRange, false));
        }
        assert!(c.handle(set(10, 3600), 0).persist);
        assert!(!c.handle(set(10, 3600), 0).persist, "unchanged");
        assert_eq!(c.timeouts(), (10, 3600));
        assert_eq!(c.timeout_us(), 10 * US_PER_S);
        c.load_timeouts(0, 120);
        assert_eq!(c.timeouts(), (10, 120));
        c.load_timeouts(30, 5000);
        assert_eq!(c.timeouts(), (30, 120));
    }

    #[test]
    fn activity_is_retained_for_30_s_after_the_last_progress() {
        let mut c = owned();
        let active = Command::SetActivity {
            nonce: 7,
            activity: Activity::Active,
        };
        c.handle(active, 0);
        c.progress(100 * US_PER_S);
        c.disconnect();
        c.expire(130 * US_PER_S);
        assert_eq!(c.activity(), Activity::Active);
        c.connect(130 * US_PER_S);
        c.handle(CLAIM, 130 * US_PER_S);
        assert_eq!(c.activity(), Activity::Active, "same app resumes");
        c.disconnect();
        c.expire(131 * US_PER_S);
        assert_eq!(c.activity(), Activity::Idle);
    }

    #[test]
    fn another_app_does_not_inherit_the_activity() {
        let mut c = owned();
        c.handle(
            Command::SetActivity {
                nonce: 7,
                activity: Activity::Active,
            },
            0,
        );
        c.disconnect();
        c.connect(1);
        c.handle(
            Command::Claim {
                client: ClientKind::Game,
                nonce: 2,
            },
            1,
        );
        assert_eq!(c.activity(), Activity::Idle);
    }

    #[test]
    fn profile_resets_and_acks_are_checked() {
        let mut c = owned();
        c.handle(
            Command::SetStreamProfile {
                nonce: 7,
                profile: StreamProfile::LowLatency,
            },
            0,
        );
        assert_eq!(c.profile(), StreamProfile::LowLatency);
        let ack = Ack {
            nonce: 7,
            boot_id: 3,
            red: None,
            blue: None,
        };
        assert!(c.accepts_ack(&ack, 3));
        assert!(!c.accepts_ack(&ack, 4));
        assert!(!c.accepts_ack(&Ack { nonce: 1, ..ack }, 3));
        c.disconnect();
        assert_eq!(c.profile(), StreamProfile::Standard);
        assert!(!c.accepts_ack(&ack, 3));
    }

    #[test]
    fn batch_sizes_per_profile() {
        let standard = batch_sizes(StreamProfile::Standard, false);
        assert_eq!((standard.imu, standard.packet_ms), (10, 100));
        assert_eq!(batch_sizes(StreamProfile::Standard, true).imu, 5);
        let fast = batch_sizes(StreamProfile::LowLatency, false);
        assert_eq!((fast.imu, fast.packet_ms), (5, 50));
    }
}
