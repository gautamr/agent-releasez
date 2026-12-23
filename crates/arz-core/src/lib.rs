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

#[cfg(test)]
mod arbitrary;
pub mod board;
pub mod check;
pub mod citable;
pub mod cliff;
pub mod component;
pub mod config;
pub mod consumers;
pub mod contract;
pub mod conventional;
mod delivery;
pub mod deploy;
pub mod fact_set;
pub mod facts;
pub mod git_output;
#[cfg(test)]
mod laws;
pub mod markdown;
mod object_id;
pub mod path_glob;
pub mod problem;
pub mod prompt;
pub mod range;
pub mod render;
pub mod result;
pub mod tag_glob;
mod text;
mod time;
pub mod version;
mod yaml;

pub use component::PathPrefix;
pub use config::Config;
pub use contract::Impact;
pub use delivery::Delivery;
pub use object_id::ObjectId;
pub use problem::{Code, Outcome, Problem, Severity};
pub use text::{clean, untrusted_text};
pub use time::rfc3339_utc;
