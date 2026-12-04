//! The pure core of agent-releasez.
//!
//! Everything that decides lives here as a function over plain values: resolving a ref range,
//! assembling release facts, rendering a note from templates and checking that every line cites
//! its evidence. This crate has no file system, process, environment, network, clock or model
//! access; its `clippy.toml` bans them, so effects cannot creep in. `arz-io` performs the effects
//! and the `arz` binary wires the two together.
//!
//! Values that combine do so through a named algebraic structure whose laws are tested beside
//! it; `docs/algebra.md` lists them.

mod contract;
mod delivery;
#[cfg(test)]
mod laws;

pub use contract::Impact;
pub use delivery::Delivery;
