//! A `#[track_caller]` function used as a value: through a function pointer Rust's shim reports
//! its definition; any other call of the value hands it the line of the `Fn` trait's method it
//! goes through (`CallerLocation::Handed`). A function's value holds nothing, so each use of a
//! local holding one is the function again, made for that use, and reified there if it is.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{
    AdtDef, ClosureKind, GenericArgs, TraitRef as RustTraitRef, Ty, TyCtxt, TyKind,
};
use rustc_span::Span;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::host::web::workers::WorkerEntry;
use rydshift_ir::symbol::CallerLocation;
use rydshift_ir::types::{CallerTracking, Type};

use super::super::Resolver;
use super::super::body::{BodyResolver, FnTrait};
use super::CallSite;

/// How a call through `trait_id` takes what it calls, where it is one of the function traits or
/// of the async ones.
pub(in crate::resolve) fn called_kind(tcx: TyCtxt<'_>, trait_id: DefId) -> Option<ClosureKind> {
    tcx.fn_trait_kind_from_def_id(trait_id)
        .or_else(|| tcx.async_fn_trait_kind_from_def_id(trait_id))
}

impl Resolver<'_> {
    /// Which of the three function traits `trait_id` is, where it is one.
    pub(in crate::resolve) fn fn_trait(&self, trait_id: DefId) -> Option<FnTrait> {
        called_kind(self.tcx, trait_id).map(|kind| match kind {
            ClosureKind::Fn => FnTrait::Fn,
            ClosureKind::FnMut => FnTrait::FnMut,
            ClosureKind::FnOnce => FnTrait::FnOnce,
        })
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The trait of the `Fn` family `trait_id` is, where it is one.
    pub(in crate::resolve) fn fn_trait(&self, trait_id: DefId) -> Option<FnTrait> {
        self.resolver.fn_trait(trait_id)
    }

    /// Whether `ty` is a function that takes its caller's location, as a value of which a use
    /// reports where its context says.
    pub(in crate::resolve) fn tracked_function(&self, ty: Ty<'tcx>) -> bool {
        match ty.kind() {
            TyKind::FnDef(def_id, arguments) => {
                self.resolver
                    .requires_caller(*def_id, arguments.skip_binder(), self.typing_env)
            }
            _ => false,
        }
    }

    /// The function pointer the module of island values makes of `closure`, which may hold a
    /// function of the island's: no function pointer of Rust's does, and one of either output
    /// language does.
    pub(in crate::resolve) fn function_pointer(
        &mut self,
        id: ExprId,
        closure: ExprId,
    ) -> Expression {
        let (pointer, span) = (self.thir[id].ty, self.thir[id].span);
        let kind = CoercionKind::ClosureFunctionPointer {
            worker: self.reified_worker(pointer, closure, span),
        };
        Expression {
            kind: ExpressionKind::Coerce {
                kind,
                operand: Box::new(self.closure_pointer_operand(closure, pointer, span)),
            },
            ty: self.ty(pointer, span),
            span: self.resolver.span(span),
        }
    }

    /// The closure `source` is, made the function pointer `pointer`: where it is one a worker
    /// is spawned with and `source` reads a binding of a closure, that closure, which takes
    /// nothing, so the module written for the worker is written of it.
    pub(in crate::resolve) fn closure_pointer_operand(
        &mut self,
        source: ExprId,
        pointer: Ty<'tcx>,
        span: Span,
    ) -> Expression {
        let value = self.strip_scopes(source);
        if let ExprKind::VarRef { id } = &self.thir[value].kind
            && let Some(initializer) = self.binding_initializer(*id)
            && let ExprKind::Closure(_) = &self.thir[self.strip_scopes(initializer)].kind
            && WorkerEntry::messages(&self.ty(pointer, span)).is_some()
        {
            return self.expr(initializer);
        }
        self.expr(source)
    }

    pub(in crate::resolve) fn note_reified(&mut self, source: ExprId) {
        let value = self.strip_scopes(source);
        self.reified.insert(value);
    }

    /// Notes each function value of `args` that the standard library's `def_id` calls through
    /// a bound of the `Fn` family, which reports the line of that trait's method.
    pub(in crate::resolve) fn note_std_called(&mut self, def_id: DefId, args: &[ExprId]) {
        for (index, argument) in args.iter().enumerate() {
            if let TyKind::FnDef(..) = self.thir[*argument].ty.kind()
                && let Some(through) = self.std_parameter_fn_trait(def_id, index)
            {
                let value = self.strip_scopes(*argument);
                self.std_called.insert(value, through);
            }
        }
    }

    /// The trait of the `Fn` family the parameter `index` of `def_id` is bounded by, where its
    /// type is one of the function's generic parameters.
    fn std_parameter_fn_trait(&self, def_id: DefId, index: usize) -> Option<FnTrait> {
        let tcx = self.resolver.tcx;
        let signature = tcx.fn_sig(def_id).instantiate_identity().skip_binder();
        let TyKind::Param(parameter) = signature.inputs().get(index)?.kind() else {
            return None;
        };
        let identity = GenericArgs::identity_for_item(tcx, def_id);
        self.resolver
            .clauses(def_id, identity)
            .into_iter()
            .find_map(|clause| {
                let trait_clause = clause.as_trait_clause()?;
                let TyKind::Param(bounded) = trait_clause.self_ty().skip_binder().kind() else {
                    return None;
                };
                (bounded.index == parameter.index)
                    .then(|| self.fn_trait(trait_clause.def_id()))
                    .flatten()
            })
    }

    /// The function `ty` names, as a value made where `id` is: its context says where a
    /// `#[track_caller]` function reports a panic.
    pub(in crate::resolve) fn function_item(
        &mut self,
        id: ExprId,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Expression {
        // The span is the value's once, which what is recorded of it is found by.
        let at = self.resolver.span(span);
        let mark = self.pending_mark();
        if let TyKind::FnDef(def_id, _) = ty.kind() {
            self.resolver.record_function_value(self.owner, ty, span);
            if self.resolver.is_user(*def_id) {
                self.record_value_referents(id, ty, (span, at));
                self.record_value_rows(*def_id, ty, span);
            }
        }
        self.claim_pending(mark, Some(at));
        let kind = self.function_named(id, ty, span);
        let mut written = self.ty(ty, span);
        // One made where its context fixes what it reports is handed no location.
        if let TyKind::FnDef(def_id, arguments) = ty.kind()
            && let Type::Function { caller, .. } = &mut written
            && self.value_caller(id, *def_id, arguments.skip_binder())
                != Some(CallerLocation::Handed)
        {
            *caller = CallerTracking::Own;
        }
        Expression {
            kind,
            ty: written,
            span: at,
        }
    }

    /// Records how the elements lie that a call of the function `def_id`, made a value of `ty` at
    /// `span`, hands it, as a call written there would.
    fn record_value_rows(&mut self, def_id: DefId, ty: Ty<'tcx>, span: Span) {
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(ty.fn_sig(tcx));
        let signature = tcx
            .try_normalize_erasing_regions(
                self.typing_env,
                rustc_middle::ty::Unnormalized::new_wip(signature),
            )
            .unwrap_or(signature);
        let operands = signature.inputs().to_vec();
        self.record_operand_rows(
            def_id,
            &CallSite {
                span,
                fn_span: span,
                output: signature.output(),
                underlying: operands.clone(),
                operands,
                thir: None,
            },
        );
    }

    /// The function `ty` names, as `function_item` makes it a value.
    pub(in crate::resolve) fn function_named(
        &mut self,
        id: ExprId,
        ty: Ty<'tcx>,
        span: Span,
    ) -> ExpressionKind {
        match ty.kind() {
            // A constructor of a type of the program's, or of a crate it links, builds its value.
            // A linked crate names the type, never its constructor, so it is found by its type.
            TyKind::FnDef(def_id, arguments)
                if let Some(adt) = self.constructed_user_adt(*def_id) =>
            {
                // What stands for the value once its refusal is reported.
                if self.resolver.reject_linked_fields(adt.did(), span) {
                    return ExpressionKind::Literal(Literal::Unit);
                }
                let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
                    return self.unresolved(id, "a local constructor value").kind;
                };
                ExpressionKind::Constructor {
                    symbol,
                    variant: adt.variant_index_with_ctor_id(*def_id).as_usize(),
                    destructor: self.destructor(adt.did(), arguments.skip_binder(), span),
                }
            }
            TyKind::FnDef(def_id, arguments) if self.resolver.is_user(*def_id) => {
                match self.resolver.symbol_of(*def_id) {
                    // A method of a trait is the method of the impl its arguments select.
                    Some(symbol)
                        if let Some(trait_def) = self.resolver.tcx.trait_of_assoc(*def_id) =>
                    {
                        let arguments = arguments.skip_binder();
                        ExpressionKind::TraitFunction {
                            method: symbol,
                            proof: Box::new(self.selected_proof(
                                RustTraitRef::from_assoc(self.resolver.tcx, trait_def, arguments),
                                span,
                            )),
                            own: self.method_arguments(*def_id, arguments, span),
                            caller: self.value_caller(id, *def_id, arguments),
                        }
                    }
                    // A generic function carries the arguments that choose what it is
                    // handed: its dictionaries and the drop glue of its type arguments.
                    Some(symbol)
                        if arguments
                            .skip_binder()
                            .non_erasable_generics()
                            .next()
                            .is_some() =>
                    {
                        let arguments = arguments.skip_binder();
                        ExpressionKind::Function(
                            self.reified_function_call(id, symbol, *def_id, arguments, span),
                        )
                    }
                    Some(symbol)
                        if self.resolver.requires_caller(
                            *def_id,
                            arguments.skip_binder(),
                            self.typing_env,
                        ) =>
                    {
                        ExpressionKind::Function(self.reified_function_call(
                            id,
                            symbol,
                            *def_id,
                            arguments.skip_binder(),
                            span,
                        ))
                    }
                    Some(symbol) => ExpressionKind::Item(symbol),
                    None => self.unresolved(id, "a local function value").kind,
                }
            }
            // A constructor of the standard library's builds its value; any other function
            // is a closure that calls it.
            TyKind::FnDef(def_id, arguments) if !self.resolver.is_user(*def_id) => {
                match self.constructor_function(*def_id, ty, span) {
                    Some(constructor) => constructor,
                    None => self.function_value(id, *def_id, arguments.skip_binder()),
                }
            }
            // THIR represents a unit struct's value as the same zero-sized literal node it uses
            // for a function item. It is the constructed value, not its constructor function.
            TyKind::Adt(adt, arguments)
                if self.resolver.is_user(adt.did()) && adt.non_enum_variant().fields.is_empty() =>
            {
                let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
                    return self.unresolved(id, "a local unit struct value").kind;
                };
                ExpressionKind::Adt {
                    symbol,
                    variant: 0,
                    destructor: self.destructor(adt.did(), arguments, span),
                    fields: Vec::new(),
                    base: None,
                    copied_base_fields: Vec::new(),
                    bound_parts: Vec::new(),
                    proofs: self.call_proofs(adt.did(), arguments, span),
                }
            }
            _ => self.unresolved(id, "this zero-sized value").kind,
        }
    }

    /// The type of the program's, or of a crate it links, that `function` constructs, where it
    /// is a constructor of one.
    fn constructed_user_adt(&self, function: DefId) -> Option<AdtDef<'tcx>> {
        let tcx = self.resolver.tcx;
        if !matches!(tcx.def_kind(function), DefKind::Ctor(..)) {
            return None;
        }
        let output = tcx
            .fn_sig(function)
            .instantiate_identity()
            .skip_binder()
            .output();
        let TyKind::Adt(adt, _) = output.kind() else {
            return None;
        };
        self.resolver.is_user(adt.did()).then_some(*adt)
    }
}
