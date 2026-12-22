//! An `Rc`, an `Arc` or a weak reference to what either holds, whose value crosses as bytes: one
//! allocation the program and the island share, by a link either side names it by, each side with
//! a copy of the value and the island holding a phantom reference for each the program holds
//! (`wire/shared.rs` of the island's codec). A value changes only through its one strong reference,
//! so a side that holds one holds the value as it is. The cells in it are the island's copy's, and
//! so are the references it holds. Of a value the island keeps by itself, the allocation is made
//! where the value is kept.

use rustc_middle::ty::{GenericArg, GenericArgsRef, Ty, TyKind, TypingEnv};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::std_item::StdType;

use super::lending::Behind;
use super::proxies::adapters::objects::shares_object;
use super::{Crosser, Refused, Walked, is_global_allocator};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Checks that `ty`, a reference of `arguments` to a shared allocation, crosses as one the
    /// program and the island share.
    pub(super) fn shared(
        &mut self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        let mut types = arguments.types();
        let Some(held) = types.next() else {
            return Err(Refused::of(ty, None));
        };
        if types
            .next()
            .is_some_and(|allocator| !is_global_allocator(tcx, allocator))
        {
            return Err(Refused::of(ty, None));
        }
        // What an `Rc` or an `Arc` borrows of the calls that gave it is kept until its value is
        // dropped, on whichever thread that is (`wire/kept.rs`); a weak reference keeps none of it.
        let borrows = |part: GenericArg<'tcx>| part.as_region().is_some_and(|one| !one.is_static());
        if self.std_type(ty) != Some(StdType::Rc)
            && self.holds_kept(held)
            && held.walk().any(borrows)
        {
            return Err(Refused::of(held, Some(Why::BorrowsLent)));
        }
        if self.handle(held, &mut Walked::default()) {
            return match held.kind() {
                TyKind::Adt(adt, _) if held.is_sized(tcx, TypingEnv::fully_monomorphized()) => {
                    self.kept_codec(held, *adt, walked)
                }
                _ => Err(Refused::of(ty, Some(Why::Held))),
            };
        }
        // A trait object crosses as the program's entry or the island's, which the crate is
        // analysed with the proxy and the island value of.
        if matches!(held.kind(), TyKind::Dynamic(..)) {
            return if shares_object(tcx, held) {
                Ok(())
            } else {
                Err(Refused::of(ty, None))
            };
        }
        // Each side reads the value as the other first shares it, so it crosses both ways,
        // whichever way the allocation does.
        self.where_it_is(Behind::Shared, |crosser| match held.kind() {
            TyKind::Str => Ok(()),
            TyKind::Slice(element) => crosser.value(*element, walked, Ways::Both),
            _ => crosser.value(held, walked, Ways::Both),
        })
    }
}
