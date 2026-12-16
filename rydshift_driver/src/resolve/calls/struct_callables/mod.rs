//! A callable the standard library's functions are not handed as it is: the closure that owns it
//! and calls it, which the library calls and drops as it would the callable. One is a value of a
//! struct of the program's that implements a function trait, whose impl the closure calls; the
//! other a `#[track_caller]` closure, which is handed where the library calls it. Any other
//! callable is handed as it is, a `&mut` of one as a shared borrow of it, and a borrow of a function
//! pointer as the function it holds.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::expression::{CallReceiver, Capture, ClosureKind, Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::CallerLocation;
use rydshift_ir::types::Ty as IrTy;
use rydshift_ir::types::{CallerTracking, Captures, Cloning, Type, Tys};

use super::super::body::{BodyResolver, FnTrait};
use super::super::selection::select_impl;
use super::called::trait_site;
use super::each_call::tracking;
use super::library_sites::{CalledAt, Handing};
use super::site::{CallOperands, CallSite};

pub(super) mod lent;

use lent::{lend_called, located, reach_inner_borrow, unit_at};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Each of `arguments`, the operands of `site`, a call of the standard item `def_id` at
    /// `generic_args`, that a function-trait bound of the item takes as a struct of the program's
    /// that implements it, as a `#[track_caller]` closure, or as a borrow of either, made the
    /// closure that owns it and calls it.
    pub(super) fn struct_callables(
        &mut self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        arguments: &mut [Expression],
    ) {
        let tcx = self.resolver.tcx;
        // The operands are as the call's signature normalizes them, which the bounds are not.
        let typing_env = self.typing_env;
        let normalized = |ty: Ty<'tcx>| {
            tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(ty))
                .unwrap_or(ty)
        };
        let bounds: Vec<(FnTrait, Ty<'tcx>, Ty<'tcx>)> = self
            .resolver
            .clauses(def_id, generic_args)
            .into_iter()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .filter_map(|bound| {
                let through = self.fn_trait(bound.def_id)?;
                Some((through, bound.self_ty(), bound.args.type_at(1)))
            })
            .collect();
        let operands = site.operands.iter().zip(arguments.iter_mut());
        for (position, (operand, argument)) in operands.enumerate() {
            let erased = tcx.erase_and_anonymize_regions(normalized(*operand));
            let Some((through, _, taken)) = bounds.iter().find(|(_, bounded, _)| {
                tcx.erase_and_anonymize_regions(normalized(*bounded)) == erased
            }) else {
                continue;
            };
            // A borrow of a borrow calls what the inner one does.
            let mut operand = *operand;
            while let TyKind::Ref(_, inner, _) = operand.kind()
                && inner.is_ref()
            {
                operand = *inner;
            }
            let (held, borrowed) = match operand.kind() {
                TyKind::Ref(_, held, mutability) => (*held, Some(*mutability)),
                _ => (operand, None),
            };
            let program = held
                .ty_adt_def()
                .is_some_and(|adt| !adt.is_box() && self.resolver.is_user(adt.did()));
            // An opaque type is the closure it hides.
            let revealed = normalized(held);
            let tracked = matches!(
                revealed.kind(),
                TyKind::Closure(definition, _) | TyKind::CoroutineClosure(definition, _)
                    if self.resolver.tracks(*definition)
            );
            // A type parameter may stand for such a closure, by what the crate calls this with.
            let relayed = match revealed.kind() {
                TyKind::Param(_) => self.resolver.relayed_place(site.fn_span, position),
                _ => None,
            };
            if borrowed.is_some() {
                reach_inner_borrow(argument);
            }
            if !program && !tracked && relayed.is_none() {
                if let Some(mutability) = borrowed {
                    lend_called(argument, mutability);
                }
                // A trait object of a function trait calls the closure it holds through its
                // vtable, whose shim is handed the line of the object trait's method.
                let object = match revealed.kind() {
                    TyKind::Adt(adt, boxed) if adt.is_box() => boxed.type_at(0),
                    _ => revealed,
                };
                if let TyKind::Dynamic(predicates, ..) = object.kind()
                    && let Some(kind) = predicates
                        .principal_def_id()
                        .and_then(|principal| self.fn_trait(principal))
                {
                    located(argument, trait_site(kind), kind);
                    continue;
                }
                // A callable of a type parameter may be a closure that tracks its caller, which
                // another crate hands this code: it is told the line the library calls it from.
                if matches!(revealed.kind(), TyKind::Param(_)) {
                    let handing = Handing {
                        function: (def_id, generic_args),
                        operand: normalized(operand),
                        bound: (*through, *taken),
                        from: self.caller(site.fn_span),
                    };
                    match self.resolver.library_call_of(revealed, handing, typing_env) {
                        Some(CalledAt::EachCall) => tracking(argument),
                        Some(CalledAt::Place(caller)) => located(argument, caller, *through),
                        // A crate that hands this code such a closure refuses it.
                        None => {}
                    }
                }
                continue;
            }
            let called_at = if tracked {
                let from = self.caller(site.fn_span);
                let revealed_args = tcx
                    .try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(generic_args))
                    .unwrap_or(generic_args);
                let handing = Handing {
                    function: (def_id, revealed_args),
                    operand: normalized(operand),
                    bound: (*through, *taken),
                    from,
                };
                let Some(called_at) = self.resolver.library_call_of(revealed, handing, typing_env)
                else {
                    self.resolver.error(
                        site.span,
                        "rydshift: the standard library calls this `#[track_caller]` closure from no one place",
                    );
                    continue;
                };
                // The closure takes where each call says itself.
                if called_at == CalledAt::EachCall {
                    if let Some(mutability) = borrowed {
                        lend_called(argument, mutability);
                    }
                    tracking(argument);
                    continue;
                }
                Some(called_at)
            } else {
                relayed
            };
            let value = std::mem::replace(argument, unit_at(argument.span));
            *argument = self.struct_closure(
                value,
                operand,
                held,
                borrowed,
                (*through, *taken, called_at),
                site.span,
            );
            if called_at == Some(CalledAt::EachCall) {
                tracking(argument);
            }
        }
    }

    /// Each of `arguments`, the operands of `site`, a call of the program's generic function
    /// `def_id` at `generic_args`, that is a `#[track_caller]` closure, or a borrow of one, the
    /// function cannot tell where it is called, made the closure that calls it there, which the
    /// call is then generic at in `type_arguments`.
    pub(super) fn lent_closures(
        &mut self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        (type_arguments, arguments): (&mut [Type], &mut [Expression]),
    ) {
        self.resolver.refuse_relayed(site.fn_span, site.span);
        for (position, argument) in arguments.iter_mut().enumerate() {
            let Some(called_at) = self.resolver.relayed_place(site.fn_span, position) else {
                continue;
            };
            let Some(operand) = site.operands.get(position).copied() else {
                continue;
            };
            let (held, borrowed) = match operand.kind() {
                TyKind::Ref(_, held, mutability) => (*held, Some(*mutability)),
                _ => (operand, None),
            };
            let erased = self.resolver.tcx.erase_and_anonymize_regions(operand);
            let Some((through, taken)) =
                self.resolver
                    .callable_bound(def_id, generic_args, erased, self.typing_env)
            else {
                continue;
            };
            let value = std::mem::replace(argument, unit_at(argument.span));
            *argument = self.struct_closure(
                value,
                operand,
                held,
                borrowed,
                (through, taken, Some(called_at)),
                site.span,
            );
            // A method's own type arguments are the last, whichever of the trait's and the
            // impl's are before them.
            let tcx = self.resolver.tcx;
            let given: Vec<Ty<'tcx>> = generic_args.types().collect();
            for (given, named) in given.iter().rev().zip(type_arguments.iter_mut().rev()) {
                if tcx.erase_and_anonymize_regions(*given) == erased {
                    *named = argument.ty.clone();
                }
            }
        }
    }

    /// The closure that owns `value`, of `operand`, a callable `held` or a borrow of it, and calls
    /// it as a call by `through` of what `taken` holds does: a closure handed the location the
    /// library calls it at, and a struct's impl of the function trait otherwise.
    fn struct_closure(
        &mut self,
        value: Expression,
        operand: Ty<'tcx>,
        held: Ty<'tcx>,
        borrowed: Option<ty::Mutability>,
        (through, taken, called_at): (FnTrait, Ty<'tcx>, Option<CalledAt>),
        span: Span,
    ) -> Expression {
        let tcx = self.resolver.tcx;
        let at = value.span;
        // A borrow calls the impl its own impl forwards to: `&F` the `Fn`, `&mut F` the
        // `FnMut`, whichever trait the bound names.
        let called = match borrowed {
            Some(ty::Mutability::Not) => FnTrait::Fn,
            Some(ty::Mutability::Mut) => FnTrait::FnMut,
            None => through,
        };
        let lang = tcx.lang_items();
        let (trait_def, name) = match called {
            FnTrait::Fn => (lang.fn_trait(), "call"),
            FnTrait::FnMut => (lang.fn_mut_trait(), "call_mut"),
            FnTrait::FnOnce => (lang.fn_once_trait(), "call_once"),
        };
        let method = trait_def.and_then(|trait_def| {
            tcx.associated_item_def_ids(trait_def)
                .iter()
                .copied()
                .find(|item| tcx.item_name(*item).as_str() == name)
        });
        let Some(method) = method else {
            self.resolver.error(
                span,
                "rydshift: a function trait without its method; this is a bug in rydshift",
            );
            return value;
        };
        let method_args = tcx.mk_args(&[held.into(), taken.into()]);
        let normalized = |ty| {
            tcx.try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
                .unwrap_or(ty)
        };
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(method)
                .instantiate(tcx, method_args)
                .skip_normalization(),
        );
        let inputs: Vec<Ty<'tcx>> = signature
            .inputs()
            .iter()
            .map(|input| normalized(*input))
            .collect();
        let output = normalized(signature.output());
        let taken = normalized(taken);
        let parts: Vec<Ty<'tcx>> = taken.tuple_fields().iter().collect();
        let operand_ty = self.ty(operand, span);
        let mutable = borrowed.is_none() && called == FnTrait::FnMut;
        let callable = self.declare(None, "callable", operand_ty.clone(), mutable, span);
        let mut params = Vec::new();
        let mut handed = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            let ty = self.ty(*part, span);
            let local = self.declare(None, &format!("argument{index}"), ty.clone(), false, span);
            handed.push(Expression {
                kind: ExpressionKind::Local(local),
                ty: ty.clone(),
                span: at,
            });
            params.push(Param {
                local,
                ty,
                span: at,
                pattern: None,
            });
        }
        let local = Expression {
            kind: ExpressionKind::Local(callable),
            ty: operand_ty.clone(),
            span: at,
        };
        let held_ty = self.ty(held, span);
        let borrow = |mutable: bool, place: Expression| Expression {
            kind: ExpressionKind::Borrow {
                mutable,
                place: Box::new(place),
            },
            ty: Type::Reference {
                mutable,
                pointee: IrTy::new(held_ty.clone()),
            },
            span: at,
        };
        let receiver = match (borrowed, called) {
            (None, FnTrait::FnOnce) => local,
            (None, FnTrait::Fn) => borrow(false, local),
            (None, FnTrait::FnMut) => borrow(true, local),
            // What a mutable borrow lends is lent again for each call.
            (Some(ty::Mutability::Mut), _) => borrow(
                true,
                Expression {
                    kind: ExpressionKind::Deref(Box::new(local)),
                    ty: held_ty.clone(),
                    span: at,
                },
            ),
            (Some(ty::Mutability::Not), _) => local,
        };
        let place = called_at.map(|called_at| match called_at {
            CalledAt::Place(place) => place,
            CalledAt::EachCall => CallerLocation::Inherited,
        });
        let body = if let Some(place) = place {
            Expression {
                kind: ExpressionKind::CallValue {
                    callee: Box::new(receiver),
                    arguments: handed,
                    receiver: match (borrowed, called) {
                        (None, FnTrait::FnOnce) => CallReceiver::Consumed,
                        (Some(_), _) | (None, FnTrait::Fn | FnTrait::FnMut) => {
                            CallReceiver::Borrowed
                        }
                    },
                    caller: Some(place),
                    trait_caller: Some(trait_site(called)),
                },
                ty: self.ty(output, span),
                span: at,
            }
        } else {
            let tuple = Expression {
                kind: ExpressionKind::Tuple(handed),
                ty: self.ty(taken, span),
                span: at,
            };
            let call_site = CallSite {
                span,
                fn_span: tcx.def_span(method),
                output,
                operands: inputs.clone(),
                underlying: inputs,
                thir: None,
            };
            self.call_item(
                &call_site,
                method,
                method_args,
                CallOperands::Resolved(vec![receiver, tuple]),
            )
        };
        let typing_env = self.typing_env;
        let cloned = borrowed.is_none()
            && lang.clone_trait().is_some_and(|clone| {
                select_impl(tcx, typing_env, ty::TraitRef::new(tcx, clone, [operand])).is_some()
            });
        let ty = Type::Function {
            params: params.iter().map(|param| param.ty.clone()).collect(),
            output: IrTy::new(self.ty(output, span)),
            captures: if operand.needs_drop(tcx, typing_env) {
                Captures::Owned(Tys::new(vec![operand_ty]))
            } else {
                Captures::None
            },
            cloning: if cloned {
                Cloning::Remakes
            } else {
                Cloning::Shares
            },
            // One that is told where each call is, or what trait it is called through, takes the
            // locations itself.
            caller: match called_at {
                Some(
                    CalledAt::EachCall | CalledAt::Place(CallerLocation::Forwarded { .. }),
                ) => CallerTracking::Tracked,
                Some(CalledAt::Place(
                    CallerLocation::At(_)
                    | CallerLocation::Inherited
                    | CallerLocation::Handed
                    | CallerLocation::Std(_)
                    | CallerLocation::Unlocated { .. },
                ))
                | None => CallerTracking::Own,
            },
        };
        Expression {
            kind: ExpressionKind::Closure {
                kind: ClosureKind::Function,
                params,
                body: Box::new(body),
                captures: vec![Capture {
                    local: callable,
                    value,
                }],
                lent: Vec::new(),
                borrowed: Vec::new(),
                clone: cloned.then(|| vec![self.prove(StdTrait::Clone, operand, &[], span)]),
            },
            ty,
            span: at,
        }
    }
}
