//! A dereference of a pin, and the pin of what its pointer reaches: each the pointer's own
//! `Deref` or `DerefMut`, as the standard library writes it, called from the line the library
//! calls it from; a pin's `set`, which assigns through one; and a shared pointer made pinned,
//! which is the pointer's `new`. The back ends hold a pin as its pointer, and know what one of a
//! reference or of a box reaches.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Mutability, Ty, TyKind};
use rustc_span::sym;

use rydshift_ir::body::{Block, Statement};
use rydshift_ir::call::CallItem;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::types::Type;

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
            let mut made = self.pinned_deref_call(site, &dereferenced, operands);
            self.dereferenced_at(site, (def_id, generic_args), &dereferenced, &mut made);
            return Ok(made);
        }
        match std_key(self.resolver.tcx, def_id).as_str() {
            "core::pin::Pin::as_deref_mut" => {
                return self.nested_pin(site, def_id, generic_args, operands);
            }
            "core::pin::Pin::set" => return self.pinned_set(site, def_id, generic_args, operands),
            _ => {}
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

    /// `made`, the call of the pointer's own `deref` or `deref_mut` that the standard library's
    /// `called` makes, located where the library makes it.
    fn dereferenced_at(
        &self,
        site: &CallSite<'tcx>,
        called: (DefId, GenericArgsRef<'tcx>),
        dereferenced: &PinnedDeref<'tcx>,
        made: &mut Expression,
    ) {
        let call = match &mut made.kind {
            ExpressionKind::Call { call, arguments } => match (&call.item, arguments.first_mut()) {
                // The pin made of what the pointer gives.
                (
                    CallItem::Std(StdItem::Future(FutureFunction::PinNewUnchecked)),
                    Some(Expression {
                        kind: ExpressionKind::Call { call, .. },
                        ..
                    }),
                ) => call,
                _ => call,
            },
            _ => return,
        };
        let places = self.resolver.library_calls_of(
            dereferenced.pointer,
            called,
            self.caller(site.fn_span),
            self.typing_env,
            &|method| method == dereferenced.method,
        );
        if let [place] = places.as_slice() {
            call.caller = call.caller.map(|_| *place);
            call.site = Some(*place);
        }
    }

    /// `Pin::as_deref_mut`: `as_mut` of the pin the pin at `site` holds a `&mut` of.
    fn nested_pin<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let tcx = self.resolver.tcx;
        let as_mut = tcx
            .associated_items(tcx.parent(def_id))
            .in_definition_order()
            .find(|item| std_key(tcx, item.def_id) == "core::pin::Pin::as_mut");
        let pin = site
            .operands
            .first()
            .and_then(|pin| self.pinned_pointer(*pin));
        let (Some(as_mut), Some(pin)) = (as_mut, pin) else {
            return Err(operands);
        };
        let ty = self.ty(pin, site.span);
        let operands = self
            .resolved_operands(operands)
            .into_iter()
            .map(|operand| Expression {
                ty: ty.clone(),
                ..operand
            })
            .collect();
        let nested = CallSite {
            operands: vec![pin],
            underlying: vec![pin.peel_refs()],
            thir: None,
            ..site.clone()
        };
        Ok(self.call_item(
            &nested,
            as_mut.def_id,
            generic_args,
            CallOperands::Resolved(operands),
        ))
    }

    /// `Pin::set`: the value assigned to the place the pinned pointer's `deref_mut` gives, once
    /// the pin and the value are evaluated in turn.
    fn pinned_set<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let tcx = self.resolver.tcx;
        let (Some(borrowed), Some(target)) = (
            site.operands.first().copied(),
            site.operands.get(1).copied(),
        ) else {
            return Err(operands);
        };
        let pointer = generic_args.type_at(0);
        let Some(method) = tcx.lang_items().deref_mut_trait().and_then(|deref_mut| {
            tcx.associated_items(deref_mut)
                .in_definition_order()
                .find(|item| item.is_fn())
        }) else {
            return Err(operands);
        };
        let mut values = self.resolved_operands(operands).into_iter();
        let (Some(mut pin), Some(mut value)) = (values.next(), values.next()) else {
            self.resolver.error(
                site.span,
                "rydshift: a pin's `set` without its pin and value",
            );
            return Ok(self.unsupported_value(site));
        };
        let span = self.resolver.span(site.span);
        let mut statements = Vec::new();
        if !plain(&pin) {
            pin = self.bound("pin", pin, site.span, &mut statements);
            value = self.bound("value", value, site.span, &mut statements);
        }
        let lent = Ty::new_mut_ref(tcx, tcx.lifetimes.re_erased, target);
        let lent_ty = self.ty(lent, site.span);
        let place = if pointer.is_ref() || pointer.is_box() {
            pin_call(FutureFunction::PinAsMut, pin, lent_ty, span)
        } else {
            let dereferenced = PinnedDeref {
                method: method.def_id,
                pointer,
                mutability: Mutability::Mut,
            };
            let reached = CallSite {
                output: lent,
                operands: vec![borrowed],
                underlying: vec![borrowed.peel_refs()],
                thir: None,
                ..site.clone()
            };
            let mut made =
                self.pinned_deref_call(&reached, &dereferenced, CallOperands::Resolved(vec![pin]));
            self.dereferenced_at(site, (def_id, generic_args), &dereferenced, &mut made);
            made
        };
        let target = Expression {
            kind: ExpressionKind::Deref(Box::new(place)),
            ty: self.ty(target, site.span),
            span,
        };
        let assigned = Expression {
            kind: ExpressionKind::Assign {
                target: Box::new(target),
                value: Box::new(value),
            },
            ty: Type::Unit,
            span,
        };
        if statements.is_empty() {
            return Ok(assigned);
        }
        statements.push(Statement::Expression(assigned));
        Ok(Expression {
            kind: ExpressionKind::Block(Block {
                statements,
                tail: None,
            }),
            ty: Type::Unit,
            span,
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
        // The pin is the reference it is made of, which keeps the place that one does. The call it
        // is made of is at the span of the whole.
        let span = self.resolver.span(site.fn_span);
        self.generic_operands.push((span, vec![0]));
        pin_call(
            FutureFunction::PinNewUnchecked,
            made,
            self.ty(site.output, site.span),
            span,
        )
    }
}

/// Whether evaluating `expression` before or after another value's code is the same: a local, what
/// one reaches, and a borrow of either.
fn plain(expression: &Expression) -> bool {
    match &expression.kind {
        ExpressionKind::Local(_) => true,
        ExpressionKind::Borrow { place, .. } => plain(place),
        ExpressionKind::Deref(reached) => plain(reached),
        _ => false,
    }
}
