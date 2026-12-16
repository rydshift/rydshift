//! Calls: the callee is resolved to a function of the crate or to a std item.

mod accumulation;
mod adapted;
mod arguments;
mod called;
mod caller;
mod cells;
mod clone_into;
mod collection;
mod contexts;
mod enclosed;
mod function_uses;
mod impls;
pub(in crate::resolve) mod instances;
mod iterator;
mod layouts;
mod library_impls;
mod library_sites;
mod manual_drops;
mod non_zero;
mod option_deref;
mod pin_maps;
mod pinned_pointers;
mod pointers;
mod proofs;
mod provided;
pub(in crate::resolve) mod proxied;
pub(in crate::resolve) mod reference_pointers;
pub(in crate::resolve) mod relayed;
mod resolved;
mod site;
mod slices;
mod std_methods;
mod std_traits;
mod string_impls;
mod struct_callables;
mod templates;
mod thir_parts;
mod threads;
mod tried;
mod type_names;
mod unchecked_casts;
mod unchecked_gets;
mod uninit_slots;
pub(in crate::resolve) mod unmade;
mod values;
mod wrapped;
mod zeroed;

use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, TraitRef as RustTraitRef, TyKind};
use rustc_span::Span;
use rydshift_ir::call::std_methods::StdTraitMethod;
use rydshift_ir::call::{Call, CallItem, TraitId, TraitMethodId};
use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind};
use rydshift_ir::need::Need;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::special::SpecialCall;
use rydshift_ir::types::Type;

use super::body::{BodyResolver, FnTrait};
use super::classify::crossing::proxies::adapters::makes_function_pointer;
use super::host::{AppleItem, HostItem, WebItem};
use super::layouts::DemandKind;
use super::paths::std_key;
pub(in crate::resolve) use function_uses::called_kind;
pub(in crate::resolve) use site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub fn call(&mut self, id: ExprId, fun: ExprId, args: &[ExprId], fn_span: Span) -> Expression {
        let thir = self.thir;
        let span = thir[id].span;
        let TyKind::FnDef(def_id, generic_args) = thir[fun].ty.kind() else {
            return Expression {
                kind: ExpressionKind::CallValue {
                    callee: Box::new(self.expr(fun)),
                    arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
                    receiver: CallReceiver::Borrowed,
                    caller: None,
                    trait_caller: None,
                },
                ty: self.ty(thir[id].ty, span),
                span: self.resolver.span(span),
            };
        };
        let generic_args = generic_args.skip_binder();
        if let Some((runtime, at, fields)) = self.selected_at_runtime(*def_id, args) {
            let site = self.thir_call_site(id, &fields, fn_span);
            return self.call_item(&site, runtime, at, CallOperands::Thir(&fields));
        }
        if !self.resolver.is_user(*def_id)
            && SpecialCall::parse(&std_key(self.resolver.tcx, *def_id))
                == Some(SpecialCall::ClosureCall)
            && !self.calls_program_impl(*def_id, generic_args)
        {
            let through = self
                .resolver
                .tcx
                .trait_of_assoc(*def_id)
                .and_then(|trait_id| self.fn_trait(trait_id));
            let receiver = match through {
                Some(FnTrait::FnOnce) => CallReceiver::Consumed,
                Some(FnTrait::Fn | FnTrait::FnMut) | None => CallReceiver::Borrowed,
            };
            return self.call_function_value(id, args, receiver, through);
        }
        if !self.resolver.is_user(*def_id) {
            self.note_std_called(*def_id, args);
        } else if makes_function_pointer(self.resolver.tcx, *def_id)
            && let Some(closure) = args.first().copied()
        {
            return self.function_pointer(id, closure);
        }
        let site = self.thir_call_site(id, args, fn_span);
        let made = self.call_item(&site, *def_id, generic_args, CallOperands::Thir(args));
        // A back end finds the framings by the span of the call it writes.
        let mut called = None;
        rydshift_ir::walk_ref::visit_expression(&made, &mut |expression| {
            if matches!(expression.kind, ExpressionKind::Call { .. }) {
                called = Some(expression.span);
            }
        });
        if let Some(called) = called {
            self.note_framings((span, called), *def_id, generic_args);
        }
        made
    }

    /// What a call of `const_eval_select`, `def_id` with `args`, calls as the program runs: the
    /// function it is handed for then, with the values of the tuple it is handed.
    fn selected_at_runtime(
        &self,
        def_id: DefId,
        args: &[ExprId],
    ) -> Option<(DefId, GenericArgsRef<'tcx>, Vec<ExprId>)> {
        let tcx = self.resolver.tcx;
        if !is_const_eval_select(tcx, def_id) {
            return None;
        }
        let [arguments, _, runtime] = args else {
            return None;
        };
        let TyKind::FnDef(runtime, at) = self.thir[*runtime].ty.kind() else {
            return None;
        };
        let ExprKind::Tuple { fields } = &self.thir[self.strip_scopes(*arguments)].kind else {
            return None;
        };
        Some((*runtime, at.skip_binder(), fields.to_vec()))
    }

    /// The call of `def_id` at `generic_args` made at `site` with `operands`.
    pub(in crate::resolve) fn call_item(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'_>,
    ) -> Expression {
        // `try_collect` is `collect` through `&mut self` into what it gives, as the standard
        // library's is: the collection of the outputs, stopped at the first residual.
        // Through a bound, it reaches the impl's own where the impl writes one.
        if let Some((collect, collected)) =
            self.collected_by_try_collect(site, def_id, generic_args)
        {
            let mut made = self.call_item(site, collect, collected, operands);
            if let ExpressionKind::Call { call, arguments } = &mut made.kind {
                call.provided = self.provided_call(def_id, generic_args, arguments, site.span);
            }
            return made;
        }
        let operands = match self.pinned_pointer_call(site, def_id, generic_args, operands) {
            Ok(made) => return made,
            Err(operands) => operands,
        };
        let span = site.span;
        let operands = self.pointer_functions(def_id, generic_args, operands);
        let external_path =
            (!self.resolver.is_user(def_id)).then(|| std_key(self.resolver.tcx, def_id));
        let resolved_trait_method = self.resolved_trait_method(def_id, generic_args);
        let caller = match resolved_trait_method {
            Some((_, target, selected)) => self.call_caller(target, selected, site.fn_span),
            None => self.call_caller(def_id, generic_args, site.fn_span),
        };
        // A host binding is the operation on the platform, whether it is called by its name or
        // as the method of an impl a trait call selects.
        let (callee, callee_args) = match &resolved_trait_method {
            Some((_, target, selected)) => (*target, *selected),
            None => (def_id, generic_args),
        };
        let operands = match self.unmade_call(site, callee, operands) {
            Ok(unreached) => return unreached,
            Err(operands) => operands,
        };
        let operands = match self.unchecked_float_cast(site, callee, operands) {
            Ok(cast) => return cast,
            Err(operands) => operands,
        };
        let operands = match self.unchecked_get(site, callee, callee_args, operands) {
            Ok(got) => return got,
            Err(operands) => operands,
        };
        let operands = match self.named_type(site, callee, callee_args, operands) {
            Ok(named) => return named,
            Err(operands) => operands,
        };
        let operands = match self.mapped_pin(site, callee, operands) {
            Ok(mapped) => return mapped,
            Err(operands) => operands,
        };
        let operands = match self.slot_call(site, callee, operands) {
            Ok(made) => return made,
            Err(operands) => operands,
        };
        match self.resolver.host_item(callee) {
            Some(HostItem::Web(WebItem::Binding(binding))) => {
                return self.host_call(site, callee, callee_args, binding, operands);
            }
            Some(HostItem::Apple(AppleItem::Binding(binding))) => {
                return self.apple_call(site, callee, callee_args, binding, operands);
            }
            Some(HostItem::Apple(AppleItem::Adapting(adapting))) => {
                return self.adapting_call(site, callee, callee_args, adapting, operands);
            }
            Some(HostItem::Web(_) | HostItem::Apple(_) | HostItem::Rejected) | None => {}
        }
        let kind = if let Some((symbol, target, selected_args)) = resolved_trait_method {
            ExpressionKind::Call {
                call: Call {
                    item: CallItem::Function(symbol),
                    type_arguments: selected_args.types().map(|ty| self.ty(ty, span)).collect(),
                    selected_self_ty: Some(self.ty(
                        RustTraitRef::from_assoc(self.resolver.tcx, def_id, generic_args).self_ty(),
                        span,
                    )),
                    const_arguments: self.resolver.const_arguments(selected_args, span),
                    proofs: self.call_proofs(target, selected_args, span),
                    // What the impl's method or the default needs, then what any call of the
                    // trait's method hands the member that meets it.
                    layouts: Some(self.resolver.layout_site(
                        self.owner,
                        span,
                        DemandKind::Member {
                            implementation: self.resolver.tcx.parent(target),
                            callee: target,
                            arguments: selected_args,
                            method: def_id,
                            method_arguments: generic_args,
                        },
                    )),
                    caller: None,
                    site: None,
                    provided: None,
                },
                arguments: self.resolved_operands(operands),
            }
        } else if self.resolver.is_user(def_id)
            && let Some(trait_def) = self.resolver.tcx.trait_of_assoc(def_id)
            && let (Some(trait_symbol), Some(method_symbol)) = (
                self.resolver.symbol_of(trait_def),
                self.resolver.symbol_of(def_id),
            )
        {
            ExpressionKind::Call {
                call: Call {
                    item: CallItem::TraitMethod {
                        trait_id: TraitId::User(trait_symbol),
                        method: TraitMethodId::User(method_symbol),
                    },
                    type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
                    selected_self_ty: None,
                    const_arguments: self
                        .resolver
                        .own_const_arguments(def_id, generic_args, span),
                    // The proof of the trait, then of each bound the method declares itself, then,
                    // on a trait object, of the trait's function-trait bounds of its parameters.
                    proofs: std::iter::once(self.selected_proof(
                        RustTraitRef::from_assoc(self.resolver.tcx, trait_def, generic_args),
                        span,
                    ))
                    .chain(self.own_proofs(def_id, generic_args, span))
                    .chain(self.object_callable_proofs(trait_def, generic_args, span))
                    .collect(),
                    // What the method's own type parameters build, which the impl that meets it
                    // may sort by.
                    layouts: Some(self.resolver.layout_site(
                        self.owner,
                        span,
                        DemandKind::Requirement {
                            method: def_id,
                            arguments: generic_args,
                        },
                    )),
                    caller: None,
                    site: None,
                    provided: None,
                },
                arguments: self.resolved_operands(operands),
            }
        } else if self.resolver.is_user(def_id) {
            match self.resolver.symbol_of(def_id) {
                Some(symbol) => ExpressionKind::Call {
                    call: self.function_call(symbol, def_id, generic_args, span),
                    arguments: self.resolved_operands(operands),
                },
                None => return self.unsupported_call(site, "a call to an unresolved item"),
            }
        } else {
            let path = external_path.unwrap_or_else(|| std_key(self.resolver.tcx, def_id));
            // What the back end expresses is resolved as any call is; any other need was set
            // aside or rejected before resolution.
            if let Some(need) = Need::of_std_function(&path)
                && !self.resolver.expresses(need)
            {
                self.resolver.need(span, need);
                return self.unsupported_value(site);
            }
            if SpecialCall::parse(&path) == Some(SpecialCall::FormatArguments) {
                let template = match operands {
                    CallOperands::Thir(args) => self.format_arguments(args),
                    CallOperands::Resolved(_) => None,
                };
                match template {
                    Some(kind) => kind,
                    None => return self.unsupported_call(site, "this format template"),
                }
            } else if let Some(method) = StdTraitMethod::parse(&path)
                && !self.writes_to_std_writer(method, generic_args)
            {
                match self.std_trait_method_call(method, def_id, generic_args, site, operands) {
                    Ok(kind) => kind,
                    Err(unsupported) => return *unsupported,
                }
            } else {
                match StdItem::parse(&path)
                    .map(|item| self.of_static(item))
                    .or_else(|| self.io_write_item(&path, generic_args))
                {
                    // An operator the standard library implements for a `NonZero` is its
                    // integer's, applied to what each `NonZero` holds.
                    Some(item)
                        if let Some(operation) = self.non_zero_operation(item, generic_args) =>
                    {
                        return self.non_zero_operated(
                            operation,
                            def_id,
                            generic_args,
                            site,
                            operands,
                        );
                    }
                    Some(item)
                        if let Some(call) =
                            self.recorded_accumulation(item, generic_args, site) =>
                    {
                        // The impl is handed what it takes as it is, and makes it an iterator
                        // itself, if ever.
                        ExpressionKind::Call {
                            call,
                            arguments: self.resolved_operands(operands),
                        }
                    }
                    Some(StdItem::Iter(
                        general @ (IterFunction::TryFold
                        | IterFunction::TryForEach
                        | IterFunction::TryRfold
                        | IterFunction::TryFind
                        | IterFunction::TryReduce),
                    )) => {
                        // Each by what its closure gives: a `ControlFlow` is held as a `Result`
                        // is, `Continue` first.
                        let (option, result) = if general == IterFunction::TryFold {
                            (IterFunction::TryFoldOption, IterFunction::TryFoldResult)
                        } else if general == IterFunction::TryRfold {
                            (IterFunction::TryRfoldOption, IterFunction::TryRfoldResult)
                        } else if general == IterFunction::TryFind {
                            (IterFunction::TryFindOption, IterFunction::TryFindResult)
                        } else if general == IterFunction::TryReduce {
                            (IterFunction::TryReduceOption, IterFunction::TryReduceResult)
                        } else {
                            (
                                IterFunction::TryForEachOption,
                                IterFunction::TryForEachResult,
                            )
                        };
                        let function = match self.ty(site.output, span).peel_references() {
                            Type::Std(StdType::Option, _) => option,
                            Type::Std(StdType::Result | StdType::ControlFlow, _) => result,
                            Type::Unit
                            | Type::Never
                            | Type::Bool
                            | Type::Char
                            | Type::Str
                            | Type::Int(_)
                            | Type::Float(_)
                            | Type::Reference { .. }
                            | Type::RawPointer { .. }
                            | Type::Tuple(_)
                            | Type::Array { .. }
                            | Type::Slice(_)
                            | Type::Function { .. }
                            | Type::TraitObject(_)
                            | Type::Host(_)
                            | Type::Adt(..)
                            | Type::Std(_, _)
                            | Type::Parameter(_)
                            | Type::Projection { .. } => {
                                self.resolver.error(
                                    span,
                                    "rydshift: a short-circuiting iterator method supports Option, Result and ControlFlow residuals",
                                );
                                general
                            }
                        };
                        let item = StdItem::Iter(function);
                        ExpressionKind::Call {
                            call: Call {
                                item: CallItem::Std(item),
                                type_arguments: Vec::new(),
                                selected_self_ty: None,
                                const_arguments: Vec::new(),
                                proofs: self.std_impls(item, def_id, generic_args, site),
                                layouts: self.requirement_site(def_id, generic_args, span),
                                caller: None,
                                site: None,
                                provided: None,
                            },
                            arguments: self.std_arguments(def_id, generic_args, site, operands),
                        }
                    }
                    // A fuse keeps a fused iterator once it ends, and drops any other: `fuse`'s,
                    // and the one `flatten` and `flat_map` hold what they flatten through.
                    Some(StdItem::Iter(
                        function @ (IterFunction::Fuse
                        | IterFunction::Flatten
                        | IterFunction::FlatMap),
                    )) => {
                        let item = StdItem::Iter(
                            if generic_args
                                .types()
                                .next()
                                .is_some_and(|iterator| self.is_fused(iterator))
                            {
                                function.of_fused()
                            } else {
                                function
                            },
                        );
                        ExpressionKind::Call {
                            call: Call {
                                item: CallItem::Std(item),
                                type_arguments: Vec::new(),
                                selected_self_ty: None,
                                const_arguments: Vec::new(),
                                proofs: self.std_impls(item, def_id, generic_args, site),
                                layouts: None,
                                caller: None,
                                site: None,
                                provided: None,
                            },
                            arguments: self.std_arguments(def_id, generic_args, site, operands),
                        }
                    }
                    // A value whose type ends in an unsized one inside others is measured by
                    // its tail.
                    Some(item)
                        if let Some(measured) = enclosed::Measured::of(item)
                            && let Some(pointee) = generic_args.types().next() =>
                    {
                        match self.enclosed(pointee) {
                            Ok(Some(enclosed)) => match self.enclosed_layout(
                                measured,
                                enclosed,
                                (def_id, generic_args),
                                site,
                                operands,
                            ) {
                                Ok(kind) => kind,
                                Err(refused) => return *refused,
                            },
                            Ok(None) => self.std_call(item, def_id, generic_args, site, operands),
                            Err(what) => return self.unsupported_call(site, what),
                        }
                    }
                    Some(item) => self.std_call(item, def_id, generic_args, site, operands),
                    None => {
                        self.resolver.error(
                            span,
                            format!(
                                "rydshift: `{}` is not supported",
                                self.resolver.tcx.def_path_str(def_id)
                            ),
                        );
                        return self.unsupported_value(site);
                    }
                }
            }
        };
        let mut kind = kind;
        if let ExpressionKind::Call { call, arguments } = &mut kind {
            call.caller = caller;
            // A site the call was made with is where the library calls the impl from, as
            // `collect` calls `from_iter`; any other call is handed its own.
            call.site = call.site.or(Some(self.caller(site.fn_span)));
            // A standard call through a bound reaches an impl's own of the method where the
            // bound's impl writes one.
            if matches!(
                call.item,
                CallItem::Std(_)
                    | CallItem::TraitMethod {
                        trait_id: TraitId::Std(_),
                        ..
                    }
            ) {
                call.provided = self.provided_call(def_id, generic_args, arguments, span);
            }
            if matches!(call.item, CallItem::Std(_)) {
                self.struct_callables(def_id, generic_args, site, arguments);
            } else {
                let handed = (&mut call.type_arguments[..], &mut arguments[..]);
                self.lent_closures(def_id, generic_args, site, handed);
            }
        }
        let expression = Expression {
            kind,
            ty: self.ty(site.output, span),
            span: self.resolver.span(span),
        };
        self.resolver.crossing_integers(expression, def_id)
    }
}
