//! Whether a value may borrow what does not live for the rest of the run, at any depth of what it
//! holds.

use rustc_middle::ty::{GenericArgKind, Ty, TyCtxt, TyKind};

use super::super::lived::run_lived;
use super::super::normalized::field_type;
use super::super::{Crosser, Walked, borrows, is_marker};
use super::STANDARD_CRATES;

impl<'tcx> Crosser<'_, 'tcx> {
    /// Whether a value of `ty` may borrow other than what lives for the rest of the run, which
    /// crosses as bytes (`holds_borrow`). A value the island keeps, of a type that names no
    /// lifetime, borrows only what lives for the run, and crosses by its handle, so it holds none.
    pub(in crate::resolve::classify::crossing) fn holds_borrow(&self, ty: Ty<'tcx>) -> bool {
        let kept = |part: Ty<'tcx>| match part.kind() {
            TyKind::Adt(adt, arguments) => {
                !arguments
                    .iter()
                    .any(|argument| argument.as_region().is_some())
                    && self
                        .resolver
                        .symbol_of(adt.did())
                        .is_some_and(|symbol| matches!(self.handles.get(&symbol), Some(Ok(_))))
            }
            _ => false,
        };
        holds_borrow(self.tcx(), ty, &mut Vec::new(), &kept)
    }

    /// Whether a value of `ty` may borrow as `holds_borrow` says, outside the values the island
    /// keeps in it, each of which crosses by its handle whatever it borrows.
    pub(in crate::resolve::classify::crossing) fn borrows_beside_kept(&self, ty: Ty<'tcx>) -> bool {
        holds_borrow(self.tcx(), ty, &mut Vec::new(), &|part| {
            self.handle(part, &mut Walked::default())
        })
    }
}

/// Whether a value of `ty` may borrow other than what lives for the rest of the run, which
/// crosses as bytes. A struct or an enum of no crate of the standard library borrows where a
/// field does, at any depth, whatever lifetimes it names; one of the standard library wherever
/// it names one; a marker never, nor what `kept` says crosses by a handle. `seen` is the structs
/// and enums looked into, each at its arguments: one met again holds a borrow only where the walk
/// that first met it found one, and that walk has answered already.
fn holds_borrow<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    seen: &mut Vec<Ty<'tcx>>,
    kept: &dyn Fn(Ty<'tcx>) -> bool,
) -> bool {
    match ty.kind() {
        _ if is_marker(ty) || run_lived(ty) || kept(ty) => false,
        TyKind::Ref(..) => true,
        TyKind::Adt(adt, arguments)
            if !STANDARD_CRATES.contains(&tcx.crate_name(adt.did().krate).as_str()) =>
        {
            if seen.contains(&ty) {
                return false;
            }
            seen.push(ty);
            adt.all_fields()
                .any(|field| holds_borrow(tcx, field_type(tcx, field, arguments), seen, kept))
        }
        TyKind::Adt(_, arguments) => arguments.iter().any(|argument| match argument.kind() {
            GenericArgKind::Lifetime(_) => true,
            GenericArgKind::Type(argument) => holds_borrow(tcx, argument, seen, kept),
            GenericArgKind::Const(_) => false,
        }),
        TyKind::Tuple(fields) => fields
            .iter()
            .any(|field| holds_borrow(tcx, field, seen, kept)),
        TyKind::Array(element, _) | TyKind::Slice(element) => {
            holds_borrow(tcx, *element, seen, kept)
        }
        _ => borrows(ty),
    }
}
