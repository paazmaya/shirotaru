//! Shirotaru game rules shared by the app and the build (game.md §2–§5).
//!
//! * [`selector`]: the elevation selector with hysteresis and the hold.
//! * [`pace`], [`judge`]: the pace rule and the round judge.
//! * [`freshness`], [`neutral`]: input gating and the neutral reference.
//! * [`rounds`], [`pack`]: the ten rounds and the versioned runtime pack.
//! * [`compile`], [`synthetic`], [`cli`]: the `shirotaru-pack` compiler.
//!
//! One implementation serves the live path and the build: reference takes
//! are segmented with exactly the rules used in play.

pub mod cli;
pub mod compile;
pub mod freshness;
pub mod judge;
pub mod neutral;
pub mod pace;
pub mod pack;
pub mod rounds;
pub mod selector;
pub mod synthetic;
