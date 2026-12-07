//! What a `&'static` borrows that the island keeps for the rest of the run.

use rustc_middle::ty::{Ty, TyKind};

/// Whether what a `&'static` borrows is what the island keeps for the rest of the run once it
/// reads it: text, or a slice of `&'static str`.
pub(super) fn lives_for_the_run(borrowed: Ty<'_>) -> bool {
    match borrowed.kind() {
        TyKind::Str => true,
        TyKind::Slice(element) => matches!(element.kind(),
            TyKind::Ref(region, text, mutability)
                if !mutability.is_mut() && region.is_static() && text.is_str()),
        _ => false,
    }
}

/// Whether `ty` is a `&'static` of what the island keeps for the rest of the run, which crosses
/// as its bytes both ways and borrows nothing the call holds.
pub(super) fn run_lived(ty: Ty<'_>) -> bool {
    matches!(ty.kind(), TyKind::Ref(region, borrowed, mutability)
        if !mutability.is_mut() && region.is_static() && lives_for_the_run(*borrowed))
}
