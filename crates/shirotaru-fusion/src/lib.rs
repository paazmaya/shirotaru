//! Shirotaru sensor fusion and analysis (plan.md Phase 2).
//!
//! The crate turns the raw frames of `shirotaru-proto` into calibrated,
//! fused and scored data: magnetic calibration, the two-end combination, an
//! attitude filter with gates, drift detection, per-plane error and margins,
//! the Kata time warp, chart downsampling and the session formats (`.sbo`,
//! CSV v1/v2, ZIP). It is `std`, has no platform dependencies and compiles
//! for `wasm32-unknown-unknown`.

pub mod bias;
pub mod button;
pub mod calib;
pub mod combine;
pub mod csvfmt;
pub mod downsample;
pub mod drift;
pub mod exchange;
pub mod filter;
pub mod floorzero;
pub mod fuse;
pub mod ingest;
pub mod link;
pub mod magnetics;
pub mod plane;
pub mod resample;
pub mod sbo;
pub mod session;
pub mod synth;
pub mod timewarp;
pub mod tracker;
pub mod units;
