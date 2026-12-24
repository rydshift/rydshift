//! The parity suite's cases that reach into crates the package depends on: two crates one of
//! which depends on the other, a derive that runs on the host, a crate from crates.io beside a
//! later version of it, and two crates of one name and version from different sources.

#![feature(closure_track_caller, stmt_expr_attributes)]

pub mod associated_beside;
pub mod boxes_beside;
pub mod deps_beside;
pub mod glued_beside;
pub mod held_across_beside;
pub mod placed_beside;
pub mod reached;
pub mod reexports_beside;
pub mod relays_beside;
