//! A table of `[translation.modules]` names a module of a crate of the package.
//~? ERROR rydshift: `[translation.modules."elsewhere::money"]` names a module of `elsewhere`, and the package `translation_config_crate` has no such crate

pub fn cents(euros: u32) -> u32 {
    euros * 100
}
