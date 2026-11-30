//! The locations of panics raised inside the standard library rather than at a tracked caller.
//!
//! Each is a constant of the toolchain (`rydshift_ir::std_sites::location`, which `pixi run
//! generate:locations` writes from the location oracle). Code compiled with the standard library
//! is named as rustc's build named it; code the program instantiates is named from where this
//! session reads the library's source, which the session's own source map says, and which the
//! crate carries.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::CRATE_DEF_ID;
use rustc_middle::ty::{Ty, TyCtxt, TypingEnv};
use rustc_span::{DUMMY_SP, RemapPathScopeComponents};
use rydshift_ir::StdSource;
use rydshift_ir::call::{PayloadIdentities, TypeIdentity};
use rydshift_ir::std_sites::COMMIT;

use super::Resolver;
use super::deferred::Errors;

/// The file of `core::panicking::panic`, whose name says where the session reads the source.
const PANICKING: &str = "library/core/src/panicking.rs";

/// Where the standard library's source is, which the file of each of its panics the program
/// instantiates is below, when the table was written for this rustc. A crate that keeps what it
/// cannot translate is a dependency or packaged to publish, and places no program's panics.
pub(super) fn resolve(resolver: &Resolver<'_>) -> Option<StdSource> {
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
    if resolver.errors == Errors::Deferred {
        return Some(StdSource::Package(format!("/rustc/{COMMIT}/")));
    }
    let base = source_base(tcx);
    if base.is_none() {
        resolver.error(
            crate_span,
            "rydshift: the session names no source of the standard library's panic locations",
        );
    }
    base.map(StdSource::Program)
}

/// rustc's identities of `&'static str` and `String`, the types the runtime makes a panic's
/// payload of, where the crate reaches `String`, and their layouts on the target.
pub(super) fn payload_identities(resolver: &Resolver<'_>) -> Option<PayloadIdentities> {
    let tcx = resolver.tcx;
    let string = tcx.lang_items().get(LangItem::String)?;
    let string = tcx
        .type_of(string)
        .instantiate_identity()
        .skip_normalization();
    let static_str = Ty::new_static_str(tcx);
    let laid_out = |ty| {
        resolver.type_layout(
            CRATE_DEF_ID.to_def_id(),
            TypingEnv::fully_monomorphized(),
            ty,
            DUMMY_SP,
        )
    };
    Some(PayloadIdentities {
        static_str: TypeIdentity(tcx.type_id_hash(static_str).as_u128()),
        string: TypeIdentity(tcx.type_id_hash(string).as_u128()),
        static_str_layout: laid_out(static_str)?,
        string_layout: laid_out(string)?,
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
