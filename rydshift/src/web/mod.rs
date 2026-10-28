//! The web, for Rust that rydshift translates to TypeScript.
//!
//! Every item is ordinary Rust. What it is on the platform is an attribute only rydshift reads,
//! `#[cfg_attr(rydshift, rydshift_tool::web(..))]`, and a call of it becomes the platform's own
//! operation in the generated code. Built without rydshift there is no platform: `global()` and
//! `window()` are `None`, and no value of the platform's types exists, so nothing reached from
//! one runs.
//!
//! `sys`, with its `features`, is written by `tooling/browser/` from webref's WebIDL.

pub mod console;
pub mod events;
pub mod host;
pub mod net;
pub mod render;
pub mod storage;
pub mod sys;
pub mod task;
pub mod timers;
pub mod worker;

use std::fmt;

use host::JsError;
use sys::{Document, DomException, Global, Window};

/// The global object of the scope the program runs in, a window's or a worker's: `None`
/// without a browser.
#[cfg_attr(rydshift, rydshift_tool::web(global = "globalThis"))]
pub fn global() -> Option<Global> {
    None
}

/// The window the program runs in: `None` in a worker, and without a browser.
#[cfg_attr(rydshift, rydshift_tool::web(global = "window"))]
pub fn window() -> Option<Window> {
    None
}

/// The document of the window the program runs in.
pub fn document() -> Option<Document> {
    window().map(|window| window.document())
}

/// What the platform throws, as one type: what `?` makes of every exception a binding gives.
pub enum Error {
    /// A `DOMException`, by its name.
    Dom(DomException),
    /// Anything else the platform threw.
    Js(JsError),
}

impl From<JsError> for Error {
    fn from(error: JsError) -> Self {
        Error::Js(error)
    }
}

impl fmt::Display for Error {
    /// `name: message`, as the platform reports an error.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Dom(exception) => {
                write!(formatter, "{}: {}", exception.name(), exception.message())
            }
            Error::Js(error) => formatter.write_str(&error.describe()),
        }
    }
}
