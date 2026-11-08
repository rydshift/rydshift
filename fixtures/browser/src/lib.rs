//! The browser's bindings, in a spread of what a page does with them. Nothing here runs: the
//! runner compiles each module and type-checks what it generates against the platform's
//! declarations, since what the modules call is only there in a browser.

pub mod canvas;
pub mod chars;
pub mod dom;
pub mod events;
pub mod features;
pub mod fetching;
pub mod scheduling;
pub mod workers;
