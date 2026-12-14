//! Closure types: what they hold and how a clone of one is made, memoized per closure `DefId`, and
//! the async ones, which are functions that give a future, as a callable bounded by an async
//! function trait is.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, Ty, TyKind, TypingEnv};
use rustc_span::Span;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{CallerTracking, Captures, Cloning, Ty as IrTy, Type, Tys};

use crate::resolve::Resolver;

/// The types of what `closure`, a closure or an async one of `arguments`, captured.
pub(in crate::resolve) fn upvars<'tcx>(
    closure: Ty<'tcx>,
    arguments: GenericArgsRef<'tcx>,
) -> Vec<Ty<'tcx>> {
    if matches!(closure.kind(), TyKind::CoroutineClosure(..)) {
        arguments
            .as_coroutine_closure()
            .upvar_tys()
            .iter()
            .collect()
    } else {
        arguments.as_closure().upvar_tys().iter().collect()
    }
}

impl<'tcx> Resolver<'tcx> {
    /// How a clone of the closure `definition` is made: from clones of what it holds where it
    /// is `Clone` and holds what a clone must copy, because it is not `Copy` or the closure may
    /// change it; and as the closure itself otherwise.
    pub(super) fn closure_cloning(&self, definition: DefId, span: Span) -> Cloning {
        if let Some(cached) = self
            .caches
            .closure_cloning
            .borrow()
            .get(&definition)
            .copied()
        {
            return cached;
        }
        let reported_before = self.reported.get();
        let tcx = self.tcx;
        let typing_env = TypingEnv::post_analysis(tcx, tcx.typeck_root_def_id(definition));
        let ty = tcx
            .type_of(definition)
            .instantiate_identity()
            .skip_normalization();
        let (held, kind) = match ty.kind() {
            TyKind::Closure(_, arguments) => {
                let closure = arguments.as_closure();
                (closure.upvar_tys(), closure.kind())
            }
            TyKind::CoroutineClosure(_, arguments) => {
                let closure = arguments.as_coroutine_closure();
                (closure.upvar_tys(), closure.kind())
            }
            _ => {
                self.error(
                    span,
                    format!("rydshift: the closure `{ty}` is not a closure where it is made"),
                );
                return Cloning::Shares;
            }
        };
        let cloned = tcx.lang_items().clone_trait().is_some_and(|clone| {
            self.select_impl(typing_env, ty::TraitRef::new(tcx, clone, [ty]))
                .is_some()
        });
        let copied = held.iter().all(|held| {
            tcx.type_is_copy_modulo_regions(typing_env, held) && held.is_freeze(tcx, typing_env)
        });
        let unchanged = match definition.as_local() {
            Some(local) => tcx
                .closure_captures(local)
                .iter()
                .all(|capture| !capture.mutability.is_mut()),
            None => kind == ty::ClosureKind::Fn,
        };
        let cloning = if cloned && !(copied && unchanged) {
            Cloning::Remakes
        } else {
            Cloning::Shares
        };
        if self.reported.get() == reported_before {
            self.caches
                .closure_cloning
                .borrow_mut()
                .insert(definition, cloning);
        }
        cloning
    }

    /// What a closure that captured values of the types `captured` owns: those with a
    /// destructor, its own to drop.
    pub(super) fn owned_captures(
        &self,
        captured: &'tcx ty::List<Ty<'tcx>>,
        span: Span,
    ) -> Captures {
        let typing_env = self.typing_env();
        let owned: Vec<Type> = captured
            .iter()
            .filter(|captured| captured.needs_drop(self.tcx, typing_env))
            .map(|captured| self.resolve_type(captured, span))
            .collect();
        if owned.is_empty() {
            Captures::None
        } else {
            Captures::Owned(Tys::new(owned))
        }
    }

    /// The async closure `definition`: the function of its parameters that gives the future of
    /// what its body returns.
    pub(super) fn async_closure_type(
        &self,
        definition: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Type {
        let closure = arguments.as_coroutine_closure();
        let signature = self
            .tcx
            .instantiate_bound_regions_with_erased(closure.coroutine_closure_sig());
        let params =
            signature
                .tupled_inputs_ty
                .opt_tuple_fields()
                .map_or_else(Vec::new, |fields| {
                    fields
                        .iter()
                        .map(|field| self.resolve_type(field, span))
                        .collect()
                });
        Type::Function {
            params: Tys::new(params),
            output: IrTy::new(self.called_future_of(signature.return_ty, span)),
            captures: self.owned_captures(closure.upvar_tys(), span),
            cloning: self.closure_cloning(definition, span),
            caller: self.caller_tracking(definition),
        }
    }

    /// The future of `output` that a callable whose body is not known gives: what it holds, only
    /// it knows.
    fn called_future_of(&self, output: Ty<'tcx>, span: Span) -> Type {
        let held = Type::Function {
            params: Tys::new(Vec::new()),
            output: IrTy::new(Type::Unit),
            captures: Captures::Unknown,
            cloning: Cloning::Shares,
            caller: CallerTracking::Own,
        };
        Type::Std(
            StdType::Future,
            Tys::new(vec![self.resolve_type(output, span), held]),
        )
    }

    /// The future `alias` is, where it is what a call through an async function trait gives.
    pub(super) fn called_future(&self, alias: &ty::AliasTy<'tcx>, span: Span) -> Option<Type> {
        let tcx = self.tcx;
        let lang = tcx.lang_items();
        let associated = alias.kind.try_to_projection()?;
        if ![lang.call_ref_future(), lang.call_once_future()].contains(&Some(associated)) {
            return None;
        }
        let projected = Ty::new_projection(
            tcx,
            ty::IsRigid::No,
            lang.async_fn_once_output()?,
            alias.args.iter().take(2),
        );
        let output = tcx
            .try_normalize_erasing_regions(self.typing_env(), ty::Unnormalized::new_wip(projected))
            .unwrap_or(projected);
        Some(self.called_future_of(output, span))
    }

    /// What a bound says the associated type `projected` is, `value`: an async function trait's
    /// output is what the future its call gives resolves to.
    pub(in crate::resolve) fn equal_value(
        &self,
        projected: DefId,
        value: Ty<'tcx>,
        span: Span,
    ) -> Type {
        if self.tcx.lang_items().async_fn_once_output() == Some(projected) {
            self.called_future_of(value, span)
        } else {
            self.resolve_type(value, span)
        }
    }
}
