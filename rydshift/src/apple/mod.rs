//! Apple's platforms, for Rust that rydshift translates to Swift.
//!
//! Every item is ordinary Rust. What it is on the platform is an attribute only rydshift reads,
//! `#[cfg_attr(rydshift, rydshift_tool::apple(..))]`, and a call of it becomes Swift's own call in
//! the generated code. Built without rydshift there is no platform: `Platform::detect()` and
//! `MainThread::detect()` are `None`, and no value of the platform's types exists, so nothing
//! reached from one runs.

#[cfg(any(feature = "appkit", feature = "uikit"))]
pub mod actions;
#[cfg(feature = "appkit")]
pub mod appkit;
#[cfg(feature = "uikit")]
pub mod application;
pub mod available;
#[cfg(feature = "core_graphics")]
pub mod core_graphics;
#[cfg(feature = "swiftui")]
pub mod either;
#[cfg(feature = "foundation")]
pub mod foundation;
pub mod host;
#[cfg(all(feature = "swiftui", any(feature = "appkit", feature = "uikit")))]
pub mod hosted;
#[cfg(feature = "swiftui")]
pub mod keyed;
#[cfg(feature = "foundation")]
pub mod notifications;
#[cfg(feature = "swiftui")]
pub mod swiftui;
pub mod task;
#[cfg(feature = "swiftui")]
pub mod tasked;
#[cfg(feature = "foundation")]
pub mod timers;
#[cfg(feature = "uikit")]
pub mod uikit;
