//! A table of `[translation.modules]` names a module of the crate. A path that names no
//! module, or a function, is an error with no place in the source.
//~? ERROR rydshift: `[translation.modules."translation_config_paths::nowhere"]` names no module of the crate
//~? ERROR rydshift: `[translation.modules."translation_config_paths::money::cents"]` names no module of the crate

pub mod money {
    pub fn cents(euros: u32) -> u32 {
        euros * 100
    }
}
