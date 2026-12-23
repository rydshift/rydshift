//! Parity fixtures for threads: functions that run threads are set aside for an island
//! compiled for them, whose threads share its memory, each in a worker of its own. Each
//! `pub mod` is a fixture module, as in `fixtures`.

#![feature(closure_track_caller, thread_id_value)]

pub mod threads_channels_generic;
pub mod threads_closure_cleanup;
pub mod threads_crossings;
pub mod threads_derived_witnesses;
pub mod threads_local_drops;
pub mod threads_output;
pub mod threads_panics;
pub mod threads_parallelism;
pub mod threads_payloads;
pub mod threads_poisoned_futures;
pub mod threads_shared;
pub mod threads_spawned;
pub mod threads_tracked;
