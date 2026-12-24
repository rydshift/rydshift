//! Islands: what a back end cannot express is set aside, compiled by rustc for a target of
//! the back end's choosing, and reached through generated bindings. This is the part that
//! knows neither rustc nor any output language: what classification reports, and what is
//! selected from it.

pub mod adapters;
pub mod classification;
pub mod home;
pub mod lent_layouts;
pub mod manifest;
pub mod numbering;
pub mod path;
pub mod payloads;
mod placed;
pub mod reaching;
pub mod renamed;
pub mod select;
pub mod shared;
pub mod shim;
