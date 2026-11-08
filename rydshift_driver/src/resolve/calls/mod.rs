//! Calls: the callee is resolved to a function of the crate or to a std item.

mod accumulation;
mod arguments;
mod caller;
mod cells;
mod collection;
mod function_uses;
mod held_objects;
mod impls;
mod iterator;
mod layouts;
mod non_zero;
mod option_deref;
mod proofs;
mod site;
mod slices;
mod std_methods;
mod std_traits;
mod templates;
mod threads;
mod values;
mod wrapped;

use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{
    GenericArgsRef, Instance, InstanceKind, TraitRef as RustTraitRef, Ty, TyKind,
};
use rustc_span::Span;
use rydshift_ir::call::{Call, CallItem, StdTraitMethod, TraitId, TraitMethodId};
use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind, Literal};
use rydshift_ir::need::Need;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::special::SpecialCall;
use rydshift_ir::std_item::{StdItem, StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite, SymbolId};
use rydshift_ir::types::Type;

use super::body::{BodyResolver, FnTrait};
use super::host::{AppleItem, HostItem, WebItem};
use super::layouts::DemandKind;
use super::paths::std_key;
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
        if !self.resolver.is_user(*def_id)
            && SpecialCall::parse(&std_key(self.resolver.tcx, *def_id))
                == Some(SpecialCall::ClosureCall)
        {
            let receiver = if self.resolver.tcx.lang_items().fn_once_trait()
                == self.resolver.tcx.trait_of_assoc(*def_id)
            {
                CallReceiver::Consumed
            } else {
                CallReceiver::Borrowed
            };
            let through = self
                .resolver
                .tcx
                .trait_of_assoc(*def_id)
                .and_then(|trait_id| self.fn_trait(trait_id));
            return self.call_function_value(id, args, receiver, through);
        }
        let site = self.thir_call_site(id, args, fn_span);
        self.call_item(&site, *def_id, generic_args, CallOperands::Thir(args))
    }

    /// The call of `def_id` at `generic_args` made at `site` with `operands`.
    pub(in crate::resolve) fn call_item(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'_>,
    ) -> Expression {
        let span = site.span;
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
        if !self.requirement_reached(
            def_id,
            resolved_trait_method.map(|(_, target, _)| target),
            span,
        ) {
            return self.unsupported_value(site);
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
                    // The proof of the trait, then of each bound the method declares itself.
                    proofs: std::iter::once(self.selected_proof(
                        RustTraitRef::from_assoc(self.resolver.tcx, trait_def, generic_args),
                        span,
                    ))
                    .chain(self.own_proofs(def_id, generic_args, span))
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
                match StdItem::parse(&path) {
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
                        general @ (IterFunction::TryFold | IterFunction::TryForEach),
                    )) => {
                        let folds = general == IterFunction::TryFold;
                        let function = match self.ty(site.output, span).peel_references() {
                            Type::Std(StdType::Option, _) if folds => IterFunction::TryFoldOption,
                            Type::Std(StdType::Result, _) if folds => IterFunction::TryFoldResult,
                            Type::Std(StdType::Option, _) => IterFunction::TryForEachOption,
                            Type::Std(StdType::Result, _) => IterFunction::TryForEachResult,
                            Type::Unit
                            | Type::Never
                            | Type::Bool
                            | Type::Char
                            | Type::Str
                            | Type::Int(_)
                            | Type::Float(_)
                            | Type::Reference { .. }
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
                                    "rydshift: Iterator::try_fold and try_for_each support Option and Result residuals",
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
                                layouts: None,
                                caller: None,
                                site: None,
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
                            },
                            arguments: self.std_arguments(def_id, generic_args, site, operands),
                        }
                    }
                    Some(item) => ExpressionKind::Call {
                        call: Call {
                            item: CallItem::Std(item),
                            type_arguments: Vec::new(),
                            selected_self_ty: None,
                            const_arguments: Vec::new(),
                            proofs: self.std_impls(item, def_id, generic_args, site),
                            layouts: self.std_layouts(item, generic_args, span),
                            caller: None,
                            site: None,
                        },
                        arguments: self.std_arguments(def_id, generic_args, site, operands),
                    },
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
        if let ExpressionKind::Call { call, .. } = &mut kind {
            call.caller = caller;
            call.site = Some(self.caller(site.fn_span));
        }
        let expression = Expression {
            kind,
            ty: self.ty(site.output, span),
            span: self.resolver.span(span),
        };
        self.resolver.crossing_integers(expression, def_id)
    }

    /// Resolves static dispatch through a trait to the selected local impl method.
    fn resolved_trait_method(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<(SymbolId, DefId, GenericArgsRef<'tcx>)> {
        self.resolver.tcx.trait_of_assoc(def_id)?;
        let instance =
            Instance::try_resolve(self.resolver.tcx, self.typing_env, def_id, generic_args)
                .ok()??;
        let InstanceKind::Item(target) = instance.def else {
            return None;
        };
        if self.resolver.tcx.def_span(target).from_expansion()
            && self
                .resolver
                .tcx
                .trait_of_assoc(target)
                .or_else(|| {
                    self.resolver
                        .tcx
                        .impl_of_assoc(target)
                        .and_then(|impl_id| self.resolver.tcx.impl_opt_trait_ref(impl_id))
                        .map(|trait_ref| trait_ref.skip_binder().def_id)
                })
                .is_some_and(|trait_id| {
                    let path = super::paths::std_path(self.resolver.tcx, trait_id);
                    matches!(
                        StdTrait::parse(&path),
                        Some(
                            StdTrait::Fmt(FmtTrait::Debug)
                                | StdTrait::Clone
                                | StdTrait::Hash
                                | StdTrait::Default
                        )
                    )
                })
        {
            return None;
        }
        // The poll of a future of what Swift awaits is the runtime's own, called as the standard
        // library's.
        if self
            .resolver
            .tcx
            .impl_of_assoc(target)
            .is_some_and(|impl_id| self.resolver.is_pending_impl(impl_id))
        {
            return None;
        }
        self.resolver
            .symbol_of(target)
            .map(|symbol| (symbol, target, instance.args))
    }

    pub(in crate::resolve) fn unresolved_expression(&self, id: ExprId) -> Expression {
        let expression = &self.thir[id];
        Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty: self.ty(expression.ty, expression.span),
            span: self.resolver.span(expression.span),
        }
    }

    fn call_function_value(
        &mut self,
        id: ExprId,
        args: &[ExprId],
        receiver: CallReceiver,
        through: Option<FnTrait>,
    ) -> Expression {
        let span = self.thir[id].span;
        let (Some(callee), Some(tuple)) = (args.first(), args.get(1)) else {
            return self.unresolved(id, "a malformed closure call");
        };
        let tuple = self.strip_scopes(*tuple);
        let ExprKind::Tuple { fields } = &self.thir[tuple].kind else {
            return self.unresolved(id, "a closure call with a dynamic argument tuple");
        };
        // A `#[track_caller]` closure is handed where it is called: as itself, through generic
        // code or an opaque type; through a `dyn`, by its vtable's shim, which hands the line of
        // the trait's method. Any other callable takes no location and ignores it.
        let callee_ty = self.thir[*callee].ty.peel_refs();
        let held = callee_ty.boxed_ty().unwrap_or(callee_ty);
        let caller = match held.kind() {
            TyKind::Closure(definition, _) if self.resolver.tracks(*definition) => {
                Some(self.caller(span))
            }
            TyKind::FnDef(definition, arguments)
                if self.requires_caller(*definition, arguments.skip_binder()) =>
            {
                through.map(|through| {
                    CallerLocation::Std(StdPanicSite::Library(match through {
                        FnTrait::Fn => LibrarySite::FnCall,
                        FnTrait::FnMut => LibrarySite::FnMutCallMut,
                        FnTrait::FnOnce => LibrarySite::FnOnceCallOnce,
                    }))
                })
            }
            TyKind::Param(_) | TyKind::Alias(..) => Some(self.caller(span)),
            TyKind::Dynamic(..) => through.map(|through| {
                CallerLocation::Std(StdPanicSite::Library(match through {
                    FnTrait::Fn => LibrarySite::FnCall,
                    FnTrait::FnMut => LibrarySite::FnMutCallMut,
                    FnTrait::FnOnce => LibrarySite::FnOnceCallOnce,
                }))
            }),
            _ => None,
        };
        let trait_caller = through.map(|through| {
            CallerLocation::Std(StdPanicSite::Library(match through {
                FnTrait::Fn => LibrarySite::FnCall,
                FnTrait::FnMut => LibrarySite::FnMutCallMut,
                FnTrait::FnOnce => LibrarySite::FnOnceCallOnce,
            }))
        });
        Expression {
            kind: ExpressionKind::CallValue {
                callee: Box::new(self.expr(*callee)),
                arguments: fields.iter().map(|field| self.expr(*field)).collect(),
                receiver,
                caller,
                trait_caller,
            },
            ty: self.ty(self.thir[id].ty, span),
            span: self.resolver.span(span),
        }
    }

    pub(in crate::resolve) fn strip_scopes(&self, mut id: ExprId) -> ExprId {
        while let ExprKind::Scope { value, .. } = &self.thir[id].kind {
            id = *value;
        }
        id
    }

    /// The type of the call's receiver, under the borrows and coercions around it.
    fn call_argument_source_type(&self, site: &CallSite<'tcx>) -> Option<Ty<'tcx>> {
        site.underlying.first().copied()
    }

    fn container_element(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        match ty.peel_refs().kind() {
            TyKind::Adt(_, arguments) => arguments.types().next(),
            _ => None,
        }
    }
}
