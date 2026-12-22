//! Canonical paths for external definitions.

use rustc_hir::Mutability;
use rustc_hir::def_id::{CrateNum, DefId};
use rustc_middle::ty::{Ty, TyCtxt, TyKind};
use rydshift_ir::std_item::StdType;

enum ErasedRuntimeType {
    Allocator,
    /// What searches a string for a pattern: the runtime finds the pieces another way.
    PatternSearcher,
}

impl ErasedRuntimeType {
    fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "alloc::alloc::Global" => Self::Allocator,
            "core::str::pattern::CharSearcher"
            | "core::str::pattern::StrSearcher"
            | "core::str::pattern::CharArraySearcher"
            | "core::str::pattern::CharArrayRefSearcher"
            | "core::str::pattern::CharSliceSearcher"
            | "core::str::pattern::CharPredicateSearcher"
            | "core::str::pattern::MultiCharEqSearcher" => Self::PatternSearcher,
            _ => return None,
        })
    }
}

/// A standard type that only wraps one value and stands for nothing of its own: in the IR it
/// is the value.
enum TransparentWrapper {
    /// What `pin!` keeps the pinned value in.
    PinMacroHelper,
}

impl TransparentWrapper {
    fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::pin::PinMacroHelper" => Self::PinMacroHelper,
            _ => return None,
        })
    }
}

/// `borrow::Cow`.
pub(super) fn is_cow(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    std_path(tcx, def_id) == COW_PATH
}

const COW_PATH: &str = "alloc::borrow::Cow";

pub(super) fn is_transparent_wrapper(tcx: TyCtxt<'_>, def_id: DefId) -> bool {
    TransparentWrapper::parse(&std_path(tcx, def_id)).is_some()
}

pub(in crate::resolve) fn is_erased_runtime_type(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    let TyKind::Adt(adt, _) = ty.kind() else {
        return false;
    };
    ErasedRuntimeType::parse(&std_path(tcx, adt.did())).is_some()
}

/// `crate::module::Name` from the canonical definition path, without generic arguments.
pub fn std_path(tcx: TyCtxt<'_>, def_id: DefId) -> String {
    super::caches::cached_std_path(def_id, || {
        let mut segments = vec![tcx.crate_name(def_id.krate).to_string()];
        for component in tcx.def_path(def_id).data {
            if let Some(name) = component.data.get_opt_name() {
                segments.push(name.to_string());
            }
        }
        segments.join("::")
    })
}

/// The lookup key of a std item. Trait methods use the trait path; inherent methods use the
/// receiver type path.
pub fn std_key(tcx: TyCtxt<'_>, def_id: DefId) -> String {
    super::caches::cached_std_key(def_id, || {
        let item_name = tcx
            .opt_item_name(def_id)
            .map(|name| name.to_string())
            .unwrap_or_default();
        if let Some(trait_id) = tcx.trait_of_assoc(def_id) {
            return format!("{}::{item_name}", std_path(tcx, trait_id));
        }
        if let Some(impl_id) = tcx.impl_of_assoc(def_id) {
            if let Some(trait_ref) = tcx.impl_opt_trait_ref(impl_id) {
                return format!(
                    "{}::{item_name}",
                    std_path(tcx, trait_ref.skip_binder().def_id)
                );
            }
            let self_ty = tcx
                .type_of(impl_id)
                .instantiate_identity()
                .skip_normalization();
            return format!("{}::{item_name}", self_type_key(tcx, self_ty));
        }
        std_path(tcx, def_id)
    })
}

fn self_type_key(tcx: TyCtxt<'_>, self_ty: Ty<'_>) -> String {
    match self_ty.kind() {
        // The impl of a `NonZero` or a `Saturating` of one integer names the integer, whose
        // methods its own may be.
        TyKind::Adt(adt, arguments) => {
            let path = std_path(tcx, adt.did());
            if let Some(held) = arguments.types().next()
                && held.is_integral()
                && matches!(
                    StdType::parse(&path),
                    Some(StdType::NonZero | StdType::Saturating)
                )
            {
                format!("{path}<{held}>")
            } else {
                path
            }
        }
        TyKind::Str => "core::str::str".to_string(),
        TyKind::Slice(_) => "core::slice::slice".to_string(),
        TyKind::Array(..) => "core::array::array".to_string(),
        TyKind::Char => "core::char::char".to_string(),
        TyKind::RawPtr(_, Mutability::Not) => "core::ptr::const_ptr".to_string(),
        TyKind::RawPtr(_, Mutability::Mut) => "core::ptr::mut_ptr".to_string(),
        TyKind::Bool => "core::bool::bool".to_string(),
        TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => format!("core::num::{self_ty}"),
        // A trait object by its trait, whatever auto traits it adds: an impl for each is one.
        TyKind::Dynamic(predicates, ..) => match predicates.principal_def_id() {
            Some(principal) => format!("dyn {}", std_path(tcx, principal)),
            None => self_ty.to_string(),
        },
        _ => self_ty.to_string(),
    }
}

/// Whether `krate` is one of the standard library's crates, `core`, `alloc` or `std`, which move
/// items between one another from release to release.
pub(in crate::resolve) fn in_standard_library(tcx: TyCtxt<'_>, krate: CrateNum) -> bool {
    [
        rustc_span::sym::core,
        rustc_span::sym::alloc,
        rustc_span::sym::std,
    ]
    .contains(&tcx.crate_name(krate))
}
