//! The platforms, for Rust that rydshift translates: each a module behind a feature of its own.
//! `web` is the browser's, and `apple` is Apple's.

#[cfg(feature = "apple")]
pub mod apple;
#[cfg(feature = "web")]
pub mod web;
