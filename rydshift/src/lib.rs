//! The platforms, for Rust that rydshift translates: each a module behind a feature of its own.
//! `web` is the browser's.

#[cfg(feature = "web")]
pub mod web;
