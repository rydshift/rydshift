//! A library handed on to the crates that link it, which are analysed after it: its IR, and what
//! its functions keep of shared references, which those crates hand them as it keeps them. A
//! published translation keeps what its entry says. A dependency generated in the build is
//! generated after the crates that link it, so what it keeps is found here, of the crate whole,
//! and its generation later starts from it (`Crate::addressed`).

use std::path::Path;

use rustc_middle::ty::TyCtxt;
use rydshift_ir::Origin;
use rydshift_ir::backend::{Codegen, Diagnostics, Items};
use rydshift_ir::link::{write_addressed, write_library};
use rydshift_ir::places::{Addressed, PublishedAddressed};
use rydshift_ir::symbol::SpanId;

use super::back_end::Plugin;
use super::dependencies::crates::assemble_crate;
use super::published_addresses::keep_imported;
use crate::pipeline::Resolved;
use crate::resolve::local_crate_key;

/// What the crate is to the crates that link it.
pub(super) enum Handed<'role> {
    /// A crate of the package, generated in its session.
    Package,
    /// A dependency, with what its published translation's entry says its functions keep, which is
    /// empty for one generated in the build.
    Dependency(&'role PublishedAddressed),
}

/// Keeps the library `resolved` in `links`, with what its functions keep of shared references
/// as `back_end` generates them.
pub(super) fn hand_on(
    tcx: TyCtxt<'_>,
    links: &Path,
    resolved: &mut Resolved<'_>,
    back_end: &Plugin,
    handed: Handed<'_>,
) -> Result<(), String> {
    let key = local_crate_key(tcx);
    let bodies = resolved.take_bodies();
    let locations = resolved.locations();
    let library = resolved.library(&locations);
    write_library(links, key, &library, bodies)
        .map_err(|message| format!("rydshift: {message}"))?;
    let Handed::Dependency(published) = handed else {
        return Ok(());
    };
    let name = back_end.validated_capabilities()?.name;
    // A published translation's functions keep what its entry says, which the crates that link
    // it read as this build numbers its items.
    if !published.is_empty() {
        keep_imported(tcx, links, &library, &name, published)?;
    }
    if !matches!(library.origin, Origin::Dependency { .. }) {
        return Ok(());
    }
    // Where neither it nor a crate it links makes a pointer, nothing reads an address.
    let addressed = if library.makes_addresses {
        let (krate, _, _) = assemble_crate(links, key)?;
        back_end
            .transpile_crate(krate, &Unreported, &Items::All)?
            .addressed
    } else {
        Addressed::default()
    };
    write_addressed(links, key, &name, &addressed)
}

/// What generating a dependency whole reports: nothing the build is told, as the build reports
/// only what it reaches of a dependency, which the generation that follows generates.
struct Unreported;

impl Diagnostics for Unreported {
    fn error(&self, _span: SpanId, _message: String) {}

    fn error_unplaced(&self, _message: String) {}

    fn note(&self, _span: SpanId, _message: String) {}
}
