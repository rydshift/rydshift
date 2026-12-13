//! A dereference of a pin, and the pin of what its pointer reaches: each the pointer's own
//! `Deref` or `DerefMut`, as the standard library writes it; and a shared pointer made pinned,
//! which is the pointer's `new`. The back ends hold a pin as its pointer, and know what one of a
//! reference or of a box reaches.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Mutability, Ty, TyKind};
use rustc_span::sym;

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::future::FutureFunction;

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::pin_maps::pin_call;
use super::site::{CallOperands, CallSite};

/// A dereference of the pointer of a pin.
struct PinnedDeref<'tcx> {
    /// `Deref::deref` or `DerefMut::deref_mut`.
    method: DefId,
    pointer: Ty<'tcx>,
    mutability: Mutability,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The pointer `pin` pins, where it is a pin.
    fn pinned_pointer(&self, pin: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Adt(adt, arguments) = pin.kind() else {
            return None;
        };
        (self.resolver.tcx.lang_items().pin_type() == Some(adt.did()))
            .then(|| arguments.types().next())
            .flatten()
    }

    /// The call at `site` of `def_id` at `generic_args` as one of the pointer a pin holds, where it
    /// is one, or `operands` again.
    pub(super) fn pinned_pointer_call<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        if self.resolver.is_user(def_id) {
            return Err(operands);
        }
        if let Some(dereferenced) = self.pinned_deref(site, def_id, generic_args) {
            return Ok(self.pinned_deref_call(site, &dereferenced, operands));
        }
        let Some(pointer) = self.pinned_pointer(site.output) else {
            return Err(operands);
        };
        let Some(new) = self.shared_new(def_id) else {
            return Err(operands);
        };
        let pointed = CallSite {
            output: pointer,
            ..site.clone()
        };
        let made = self.call_item(&pointed, new, generic_args, operands);
        Ok(Expression {
            ty: self.ty(site.output, site.span),
            ..made
        })
    }

    /// The `new` of the shared pointer whose `pin` is `def_id`.
    fn shared_new(&self, def_id: DefId) -> Option<DefId> {
        let tcx = self.resolver.tcx;
        if !matches!(
            std_key(tcx, def_id).as_str(),
            "alloc::rcs::rc::Rc::pin" | "alloc::rcs::arc::Arc::pin"
        ) {
            return None;
        }
        tcx.associated_items(tcx.parent(def_id))
            .filter_by_name_unhygienic(sym::new)
            .next()
            .map(|item| item.def_id)
    }

    /// The dereference of its pointer a call of `def_id` at `generic_args` is: `Deref` and
    /// `DerefMut` of a pin, and `Pin::as_ref` and `as_mut`.
    fn pinned_deref(
        &self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<PinnedDeref<'tcx>> {
        let tcx = self.resolver.tcx;
        let lang = tcx.lang_items();
        let first = generic_args.types().next()?;
        let of_trait = tcx.trait_of_assoc(def_id);
        let (pointer, mutability) = if of_trait.is_some() && of_trait == lang.deref_trait() {
            (self.pinned_pointer(first)?, Mutability::Not)
        } else if of_trait.is_some() && of_trait == lang.deref_mut_trait() {
            (self.pinned_pointer(first)?, Mutability::Mut)
        } else {
            self.pinned_pointer(site.output)?;
            match std_key(tcx, def_id).as_str() {
                "core::pin::Pin::as_ref" => (first, Mutability::Not),
                "core::pin::Pin::as_mut" => (first, Mutability::Mut),
                _ => return None,
            }
        };
        if pointer.is_ref() || pointer.is_box() {
            return None;
        }
        let dereferencing = match mutability {
            Mutability::Not => lang.deref_trait(),
            Mutability::Mut => lang.deref_mut_trait(),
        }?;
        let method = tcx
            .associated_items(dereferencing)
            .in_definition_order()
            .find(|item| item.is_fn())?
            .def_id;
        Some(PinnedDeref {
            method,
            pointer,
            mutability,
        })
    }

    /// The call at `site`, handed a borrow of the pin, as `dereferenced` of its pointer.
    fn pinned_deref_call(
        &mut self,
        site: &CallSite<'tcx>,
        dereferenced: &PinnedDeref<'tcx>,
        operands: CallOperands<'_>,
    ) -> Expression {
        let tcx = self.resolver.tcx;
        let borrowed = Ty::new_ref(
            tcx,
            tcx.lifetimes.re_erased,
            dereferenced.pointer,
            dereferenced.mutability,
        );
        let ty = self.ty(borrowed, site.span);
        let operands = self
            .resolved_operands(operands)
            .into_iter()
            .map(|operand| Expression {
                ty: ty.clone(),
                ..operand
            })
            .collect();
        let pinned = self.pinned_pointer(site.output);
        let pointer = CallSite {
            span: site.span,
            fn_span: site.fn_span,
            output: pinned.unwrap_or(site.output),
            operands: vec![borrowed],
            underlying: vec![dereferenced.pointer],
            thir: None,
        };
        let made = self.call_item(
            &pointer,
            dereferenced.method,
            tcx.mk_args(&[dereferenced.pointer.into()]),
            CallOperands::Resolved(operands),
        );
        if pinned.is_none() {
            return made;
        }
        pin_call(
            FutureFunction::PinNewUnchecked,
            made,
            self.ty(site.output, site.span),
            self.resolver.span(site.span),
        )
    }
}
