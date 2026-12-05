//! Firmware logic that does not touch hardware.
//!
//! Everything here takes time as a `u64` microsecond argument and does no I/O,
//! so it runs unchanged in the host tests and on the ESP32-C3. The crate is
//! topology-agnostic: build-time topology features live in the firmware binary.
#![cfg_attr(not(test), no_std)]

pub mod backoff;
pub mod battery;
pub mod button;
pub mod control;
pub mod follower;
pub mod health;
pub mod packetizer;
pub mod power;
pub mod ring;
pub mod store;
pub mod sync;
pub mod timestamp;
pub mod txqueue;

/// Microseconds per millisecond.
pub const US_PER_MS: u64 = 1_000;
/// Microseconds per second.
pub const US_PER_S: u64 = 1_000_000;
