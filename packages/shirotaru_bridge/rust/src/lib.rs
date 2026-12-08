//! `flutter_rust_bridge` crate of the Shirotaru apps (plan.md Phase 2, "FFI
//! bridge contract").
//!
//! It wraps `shirotaru-fusion` behind two opaque handles so large series stay
//! in Rust memory: [`api::live::LiveSessionHandle`] for the connection in
//! progress and [`api::analysis::AnalyzedSessionHandle`] for a stored or
//! imported session.

pub mod api;
mod convert;
pub mod error;
mod frb_generated;
mod series;
#[cfg(test)]
mod testkit;
