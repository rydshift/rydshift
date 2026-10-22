//! Parity fixtures for threads: functions that run threads are set aside for an island
//! compiled for them, whose threads share its memory, each in a worker of its own. Each
//! `pub mod` is a fixture module, as in `fixtures`.

pub mod threads_output;
pub mod threads_panics;
pub mod threads_shared;
pub mod threads_spawned;
