//! Shirotaru bo stick firmware for the ESP32-C3.
//!
//! This binary only wires the hardware to the portable library. On the host it
//! is an empty program, so that `cargo` commands covering all targets work.
#![cfg_attr(target_arch = "riscv32", no_std, no_main)]
#![cfg_attr(target_arch = "riscv32", allow(async_fn_in_trait))]

#[cfg(all(
    target_arch = "riscv32",
    not(any(
        feature = "topology-single",
        feature = "topology-paired-master",
        feature = "topology-paired-follower"
    ))
))]
compile_error!(
    "select a topology: --features topology-single, topology-paired-master or \
     topology-paired-follower"
);

#[cfg(any(
    all(feature = "topology-single", feature = "topology-paired-master"),
    all(feature = "topology-single", feature = "topology-paired-follower"),
    all(
        feature = "topology-paired-master",
        feature = "topology-paired-follower"
    )
))]
compile_error!("select exactly one topology feature");

// `build.rs` sets `one_topology`, so that a wrong feature selection reports
// only the errors above.
#[cfg(all(target_arch = "riscv32", one_topology))]
mod app;
#[cfg(all(target_arch = "riscv32", one_topology))]
mod board;

// The panic handler and allocator are needed even when the build is about to
// fail.
#[cfg(target_arch = "riscv32")]
use esp_alloc as _;
#[cfg(target_arch = "riscv32")]
use esp_backtrace as _;

#[cfg(not(target_arch = "riscv32"))]
fn main() {}
