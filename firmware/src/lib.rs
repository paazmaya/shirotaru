//! Portable part of the Shirotaru firmware.
//!
//! Sensor drivers, the I²C switch wrapper, the poll pipelines and the gateway
//! and follower cores. Nothing here depends on `esp-hal`, so it is unit tested
//! on the host. The binary (`main.rs`) binds it to the hardware.
//!
//! Async functions in the traits are used only by single-core executors, so no
//! `Send` bound is needed.
#![cfg_attr(not(test), no_std)]
#![allow(async_fn_in_trait)]

pub mod bus;
pub mod config;
pub mod follower;
pub mod gateway;
pub mod hal;
pub mod lsm6ds3;
pub mod mag;
pub mod poll;

#[cfg(test)]
mod testkit;
