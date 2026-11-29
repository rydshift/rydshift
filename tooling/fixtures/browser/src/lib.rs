//! The browser's bindings, in a spread of what a page does with them. Nothing here runs: the
//! runner compiles each module and type-checks what it generates against the platform's
//! declarations, since what the modules call is only there in a browser.

pub mod adapted_workers;
pub mod associated_workers;
pub mod callback_dictionaries;
pub mod canvas;
pub mod chars;
pub mod declared_workers;
pub mod dom;
pub mod events;
pub mod features;
pub mod fetching;
pub mod nested_arguments;
pub mod recursive_values;
pub mod scheduling;
pub mod token_codecs;
pub mod tuples_and_bigints;
pub mod union_fallback;
pub mod workers;
