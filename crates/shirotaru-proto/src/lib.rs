//! Shirotaru wire protocol (plan.md §3).
//!
//! Every BLE and ESP-NOW payload is one frame:
//!
//! ```text
//! [proto_major: u8][proto_minor: u8][payload: postcard(Message)][crc16: u16 LE]
//! ```
//!
//! The same crate is used by the firmware, the host tests and (through the
//! fusion core) the app.
#![cfg_attr(not(test), no_std)]

mod consts;
mod frame;
mod message;
mod samples;

pub use consts::*;
pub use frame::{FrameError, Version, crc16, decode, encode};
pub use message::*;
