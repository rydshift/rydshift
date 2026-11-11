//! The C# back end, a stub: it answers the driver with what it is, so a build can name it,
//! and refuses each crate, island and package it is asked for, as it writes no C# yet.

use std::collections::BTreeSet;

use rydshift_ir::Crate;
use rydshift_ir::backend::{
    BuiltIsland, Capabilities, Codegen, Described, Diagnostics, GeneratedCrate, IslandSupport,
    Items, LayoutHanding, OptInHint, Package,
};
use rydshift_ir::plugin::IR_VERSION;

/// The C# output language.
pub struct CSharp;

/// The conventions generated code is named and called by, of which there are none yet.
const CONVENTIONS: u32 = 0;

impl Codegen for CSharp {
    /// C# expresses no need of its own yet, hosts no islands and calls no platform.
    fn capabilities(&self) -> Result<Capabilities, String> {
        Ok(Capabilities {
            name: "csharp".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            ir_version: IR_VERSION.to_owned(),
            conventions: CONVENTIONS,
            expresses: BTreeSet::new(),
            layouts: LayoutHanding::Whole,
            islands: IslandSupport::OptIn(OptInHint {
                error: "rydshift: the C# back end cannot translate this Rust ({need}) and \
                        hosts no islands yet"
                    .to_owned(),
                help: "build with another back end".to_owned(),
            }),
            hosts: BTreeSet::new(),
            decisions: Vec::new(),
        })
    }

    fn transpile_crate(
        &self,
        krate: Crate,
        _diagnostics: &dyn Diagnostics,
        _items: &Items,
    ) -> Result<GeneratedCrate, String> {
        Err(format!(
            "rydshift: the C# back end generates no code yet, and the build asked it for \
             the crate `{}`: build with another back end",
            krate.name
        ))
    }

    fn check_island(&self, _island: &BuiltIsland<'_>) -> Result<(), String> {
        Err("rydshift: the C# back end hosts no islands, and was asked to check one".to_owned())
    }

    fn package(&self, _package: &Package<'_>) -> Result<Described, String> {
        Err("rydshift: the C# back end writes no NuGet package yet".to_owned())
    }
}
