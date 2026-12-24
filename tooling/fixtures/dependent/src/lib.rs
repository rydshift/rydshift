// Fixture modules that reach into crates the package depends on.

#![feature(closure_track_caller, stmt_expr_attributes)]

pub mod across_associated;
pub mod across_crates;
pub mod awaited;
pub mod boxes_across;
pub mod deps;
pub mod held_across;
pub mod placed_across;
pub mod portable_layouts;
pub mod private_glue;
pub mod projected_across;
pub mod published_forms;
pub mod reexported_paths;
pub mod references_across;
pub mod references_published;
pub mod relayed_across;
pub mod sealed_across;
pub mod sorted_callbacks;
pub mod tracked_impl;
