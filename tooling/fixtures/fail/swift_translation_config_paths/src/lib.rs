//@ backend: swift
//! A table of `[translation.modules]` names a module of the crate, and decides nothing the
//! whole program decides. A path that names no module, or a function, and a table that decides
//! the platform are errors with no place in the source.
//~? ERROR rydshift: `[translation.modules."swift_translation_config_paths::nowhere"]` names no module of the crate
//~? ERROR rydshift: `[translation.modules."swift_translation_config_paths::money::cents"]` names no module of the crate
//~? ERROR rydshift: `platform = "ios"` is the program's to decide, which every crate of it shares: it is set in `[translation]` alone (`[translation.modules."swift_translation_config_paths::money"]`)

pub mod money {
    pub fn cents(euros: u32) -> u32 {
        euros * 100
    }
}
