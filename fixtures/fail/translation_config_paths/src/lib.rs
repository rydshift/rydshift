//! A table of `[translation.modules]` names a module of the crate, and decides nothing of how
//! values are held. A path that names no module, or a function, and a table that decides how
//! values are held are errors with no place in the source.
//~? ERROR rydshift: `[translation.modules."translation_config_paths::nowhere"]` names no module of the crate
//~? ERROR rydshift: `[translation.modules."translation_config_paths::money::cents"]` names no module of the crate
//~? ERROR rydshift: `integers = "bigint"` decides how values are held, which every crate of the program shares: it is set in `[translation]` alone (`[translation.modules."translation_config_paths::money"]`)

pub mod money {
    pub fn cents(euros: u32) -> u32 {
        euros * 100
    }
}
