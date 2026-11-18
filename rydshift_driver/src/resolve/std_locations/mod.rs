//! The locations of panics raised inside the standard library rather than at a tracked caller.
//!
//! Each is a constant of the toolchain (`rydshift_ir::std_sites::location`, which `pixi run
//! generate:locations` writes from the location oracle). Code compiled with the standard library
//! is named as rustc's build named it; code the program instantiates is named from where this
//! session reads the library's source, which the session's own source map says, and which the
//! crate carries.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::CRATE_DEF_ID;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::RemapPathScopeComponents;
use rydshift_ir::call::{PayloadIdentities, TypeIdentity};
use rydshift_ir::std_sites::COMMIT;

use super::Resolver;

/// The file of `core::panicking::panic`, whose name says where the session reads the source.
const PANICKING: &str = "library/core/src/panicking.rs";

/// Where the session reads the standard library's source, which the file of each of its panics
/// the program instantiates is below, when the table was written for this rustc.
pub(super) fn resolve(resolver: &Resolver<'_>) -> Option<String> {
    let tcx = resolver.tcx;
    let crate_span = tcx.def_span(CRATE_DEF_ID);
    let version = rustc_interface::util::rustc_version_str().unwrap_or_default();
    if !COMMIT.get(..9).is_some_and(|short| version.contains(short)) {
        resolver.error(
            crate_span,
            format!(
                "rydshift: the standard library's panic locations were written for rustc {COMMIT}, not {version}: run `pixi run generate:locations`"
            ),
        );
        return None;
    }
    let base = source_base(tcx);
    if base.is_none() {
        resolver.error(
            crate_span,
            "rydshift: the session names no source of the standard library's panic locations",
        );
    }
    base
}

/// rustc's identities of `&'static str` and `String`, the types the runtime makes a panic's
/// payload of, where the crate reaches `String`.
pub(super) fn payload_identities(tcx: TyCtxt<'_>) -> Option<PayloadIdentities> {
    let string = tcx.lang_items().get(LangItem::String)?;
    let string = tcx
        .type_of(string)
        .instantiate_identity()
        .skip_normalization();
    Some(PayloadIdentities {
        static_str: TypeIdentity(tcx.type_id_hash(Ty::new_static_str(tcx)).as_u128()),
        string: TypeIdentity(tcx.type_id_hash(string).as_u128()),
    })
}

/// What the session names the standard library's source by: the path of `core::panicking`'s
/// file without the file, which rustc maps to the source installed with the toolchain where it is.
fn source_base(tcx: TyCtxt<'_>) -> Option<String> {
    let panic = tcx.lang_items().get(LangItem::Panic)?;
    let file = tcx
        .sess
        .source_map()
        .lookup_char_pos(tcx.def_span(panic).lo())
        .file;
    let named = file
        .name
        .display(RemapPathScopeComponents::MACRO)
        .to_string_lossy()
        .into_owned();
    named.strip_suffix(PANICKING).map(str::to_owned)
}
