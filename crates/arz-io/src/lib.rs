//! Every effect of agent-releasez, behind capability types.
//!
//! Git, the files arz reads and writes, the Backlog.md board, the pinned tools it runs
//! (git-cliff, oasdiff) and, for the optional writer step, a model engine all live here. Each
//! effect is reached only through a value that grants it, so a function that is not handed the
//! capability cannot perform the effect. The pure decisions live in `arz-core`.
//!
//! The crate is empty until the first task that needs an effect adds its capability.
