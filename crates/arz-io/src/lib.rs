//! Every effect of agent-releasez, behind capability types.
//!
//! Git, the files arz reads and writes, the Backlog.md board, the pinned tools it runs
//! (git-cliff, oasdiff) and, for the optional writer step, a model engine all live here. Each
//! effect is reached only through a value that grants it, so a function that is not handed the
//! capability cannot perform the effect. The pure decisions live in `arz-core`.

pub mod added;
pub mod board;
mod cliff;
pub mod clock;
pub mod commits;
mod env;
mod files;
mod git;
mod oasdiff;
mod process;
pub mod range;
pub mod write;

pub use cliff::Cliff;
pub use env::EnvSnapshot;
pub use files::{Workspace, write_file};
pub use git::{Git, TagRecord};
pub use oasdiff::{At, Oasdiff};
