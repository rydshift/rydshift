//! Calls: the callee is resolved to a function of the crate or to a std item.

mod cells;
mod collection;
mod impls;
mod iterator;
mod layouts;
mod option_deref;
mod proofs;
mod site;
mod slices;
mod std_traits;
mod values;

use rustc_ast::LitKind;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{
    GenericArgsRef, Instance, InstanceKind, IsRigid, TraitRef as RustTraitRef, Ty, TyKind,
    TypingEnv, Unnormalized,
};
use rustc_span::sym;

use super::body::BodyResolver;
use super::format::decode;
use super::layouts::DemandKind;
use super::paths::std_key;
use crate::ir::call::{
    Call, CallItem, ProofSource, StdTraitMethod, StdTraitMethodName, TraitId, TraitMethodId,
};
use crate::ir::expression::{CallReceiver, Expression, ExpressionKind, Literal};
use crate::ir::generics::TraitRef;
use crate::ir::need::Need;
use crate::ir::std_item::collection::CollectionFunction;
use crate::ir::std_item::fmt::FmtTrait;
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::special::SpecialCall;
use crate::ir::std_item::{StdItem, StdTrait, StdType};
use crate::ir::symbol::SymbolId;
use crate::ir::types::Type;
use site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub fn call(&mut self, id: ExprId, fun: ExprId, args: &[ExprId]) -> Expression {
        let thir = self.thir;
        let span = thir[id].span;
        let TyKind::FnDef(def_id, generic_args) = thir[fun].ty.kind() else {
            return Expression {
                kind: ExpressionKind::CallValue {
                    callee: Box::new(self.expr(fun)),
                    arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
                    receiver: CallReceiver::Borrowed,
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
            return self.call_function_value(id, args, receiver);
        }
        let site = self.thir_call_site(id, args);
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
        let kind = if let Some((symbol, target, selected_args)) = resolved_trait_method {
            ExpressionKind::Call {
                call: Call {
                    item: CallItem::Function(symbol),
                    type_arguments: selected_args.types().map(|ty| self.ty(ty, span)).collect(),
                    const_arguments: self.resolver.const_arguments(selected_args, span),
                    proofs: self.call_proofs(target, selected_args, span),
                    layouts: Some(self.resolver.layout_site(
                        self.owner,
                        span,
                        DemandKind::Function {
                            callee: target,
                            arguments: selected_args,
                        },
                    )),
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
                    const_arguments: self.resolver.const_arguments(generic_args, span),
                    // The proof of the trait, then of each bound the method declares itself.
                    proofs: std::iter::once(self.selected_proof(
                        RustTraitRef::from_assoc(self.resolver.tcx, trait_def, generic_args),
                        span,
                    ))
                    .chain(self.own_proofs(def_id, generic_args, span))
                    .collect(),
                    layouts: None,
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
            if let Some(need) = Need::of_std_function(&path) {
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
            } else if let Some(method) = StdTraitMethod::parse(&path) {
                let mut types = generic_args.types();
                let Some(self_ty) = types.next() else {
                    return self.unsupported_call(site, "a standard trait call without Self");
                };
                let self_ty = match method.method {
                    StdTraitMethodName::From | StdTraitMethodName::FromIterator => {
                        self.ty(site.output, span)
                    }
                    StdTraitMethodName::Into
                    | StdTraitMethodName::Deref
                    | StdTraitMethodName::IntoIterator
                    | StdTraitMethodName::Index
                    | StdTraitMethodName::Hash
                    | StdTraitMethodName::FromStr
                    | StdTraitMethodName::Format(_) => self.ty(self_ty, span),
                };
                let trait_ref = TraitRef {
                    trait_id: TraitId::Std(method.trait_id),
                    self_ty,
                    arguments: types.map(|ty| self.ty(ty, span)).collect(),
                };
                let Some(trait_def) = self.resolver.tcx.trait_of_assoc(def_id) else {
                    return self.unsupported_call(site, "a trait method without its trait");
                };
                let trait_arguments = self.resolver.tcx.mk_args_from_iter(
                    generic_args
                        .iter()
                        .take(self.resolver.tcx.generics_of(trait_def).count()),
                );
                let selected = RustTraitRef::new(self.resolver.tcx, trait_def, trait_arguments);
                let mut proof = self.selected_proof(selected, span);
                // `Iterator::collect` is proved for the iterator it is called on. An iterator
                // of this crate, or one behind a bound, keeps that proof: it says how the
                // iterator yields. The collection it is gathered into is a standard one.
                let yields = (self.resolver.tcx.get_diagnostic_item(sym::Iterator)
                    == Some(trait_def)
                    && !matches!(proof.source, ProofSource::Standard | ProofSource::Builtin))
                .then(|| proof.clone());
                if yields.is_some() {
                    proof.source = ProofSource::Standard;
                }
                proof.trait_ref = trait_ref.clone();
                // A collection built from values is handed what it builds itself with, and a
                // map or a set of the tree the layout it sorts them by.
                let built = self.built_collection(method.method, site.output, span);
                let layouts = built
                    .and_then(|(kind, collection)| self.collection_layouts(kind, collection, span));
                match (method.method, built) {
                    (StdTraitMethodName::FromIterator, Some((kind, collection))) => {
                        proof.nested = self.collection_impls(
                            CollectionFunction::Collect(kind),
                            collection,
                            span,
                        );
                    }
                    (StdTraitMethodName::FromIterator, None) => proof.nested = Vec::new(),
                    (StdTraitMethodName::From, Some((kind, collection))) => {
                        proof.nested =
                            self.collection_impls(CollectionFunction::From(kind), collection, span);
                    }
                    // `Into` is the `From` it holds.
                    (StdTraitMethodName::Into, Some((kind, collection))) => {
                        let nested =
                            self.collection_impls(CollectionFunction::From(kind), collection, span);
                        for from in &mut proof.nested {
                            if from.trait_ref.trait_id == TraitId::Std(StdTrait::From) {
                                from.nested.clone_from(&nested);
                            }
                        }
                    }
                    (
                        StdTraitMethodName::From
                        | StdTraitMethodName::Into
                        | StdTraitMethodName::Deref
                        | StdTraitMethodName::IntoIterator
                        | StdTraitMethodName::Index
                        | StdTraitMethodName::Hash
                        | StdTraitMethodName::FromStr
                        | StdTraitMethodName::Format(_),
                        _,
                    ) => {}
                }
                ExpressionKind::Call {
                    call: Call {
                        item: CallItem::TraitMethod {
                            trait_id: trait_ref.trait_id,
                            method: TraitMethodId::Std(method),
                        },
                        type_arguments: std::iter::once(trait_ref.self_ty.clone())
                            .chain(trait_ref.arguments.iter().cloned())
                            .collect(),
                        const_arguments: self.resolver.const_arguments(generic_args, span),
                        proofs: std::iter::once(proof).chain(yields).collect(),
                        layouts,
                    },
                    arguments: self.std_arguments(def_id, site, operands),
                }
            } else {
                match StdItem::parse(&path) {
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
                            | Type::Adt(_, _)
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
                                const_arguments: Vec::new(),
                                proofs: self.std_impls(item, def_id, generic_args, site),
                                layouts: None,
                            },
                            arguments: self.std_arguments(def_id, site, operands),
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
                                const_arguments: Vec::new(),
                                proofs: self.std_impls(item, def_id, generic_args, site),
                                layouts: None,
                            },
                            arguments: self.std_arguments(def_id, site, operands),
                        }
                    }
                    Some(item) => ExpressionKind::Call {
                        call: Call {
                            item: CallItem::Std(item),
                            type_arguments: Vec::new(),
                            const_arguments: Vec::new(),
                            proofs: self.std_impls(item, def_id, generic_args, site),
                            layouts: self.std_layouts(item, generic_args, span),
                        },
                        arguments: self.std_arguments(def_id, site, operands),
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
        Expression {
            kind,
            ty: self.ty(site.output, span),
            span: self.resolver.span(span),
        }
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
    ) -> Expression {
        let span = self.thir[id].span;
        let (Some(callee), Some(tuple)) = (args.first(), args.get(1)) else {
            return self.unresolved(id, "a malformed closure call");
        };
        let tuple = self.strip_scopes(*tuple);
        let ExprKind::Tuple { fields } = &self.thir[tuple].kind else {
            return self.unresolved(id, "a closure call with a dynamic argument tuple");
        };
        Expression {
            kind: ExpressionKind::CallValue {
                callee: Box::new(self.expr(*callee)),
                arguments: fields.iter().map(|field| self.expr(*field)).collect(),
                receiver,
            },
            ty: self.ty(self.thir[id].ty, span),
            span: self.resolver.span(span),
        }
    }

    fn strip_scopes(&self, mut id: ExprId) -> ExprId {
        while let ExprKind::Scope { value, .. } = &self.thir[id].kind {
            id = *value;
        }
        id
    }

    /// The type of the call's receiver, under the borrows and coercions around it.
    fn call_argument_source_type(&self, site: &CallSite<'tcx>) -> Option<Ty<'tcx>> {
        site.underlying.first().copied()
    }

    fn iterator_item_source_type(&self, site: &CallSite<'tcx>) -> Option<Ty<'tcx>> {
        let self_ty = self.call_argument_source_type(site)?.peel_refs();
        let tcx = self.resolver.tcx;
        let iterator_trait = tcx.get_diagnostic_item(sym::Iterator)?;
        let item = tcx
            .associated_items(iterator_trait)
            .in_definition_order()
            .find(|item| item.name() == sym::Item)?;
        let projection = Ty::new_projection(tcx, IsRigid::No, item.def_id, [self_ty]);
        tcx.try_normalize_erasing_regions(
            TypingEnv::fully_monomorphized(),
            Unnormalized::new_wip(projection),
        )
        .ok()
    }

    fn container_element(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        match ty.peel_refs().kind() {
            TyKind::Adt(_, arguments) => arguments.types().next(),
            _ => None,
        }
    }

    /// `Arguments::new(template, &[arguments])` with its template decoded.
    fn format_arguments(&mut self, args: &[ExprId]) -> Option<ExpressionKind> {
        let (template, arguments) = match args {
            [template, arguments] => (*template, *arguments),
            _ => return None,
        };
        let template = decode(&self.byte_string(template)?)?;
        Some(ExpressionKind::FormatArguments {
            template,
            arguments: Box::new(self.expr(arguments)),
        })
    }

    /// The bytes of a byte-string literal, through scopes, borrows and derefs.
    fn byte_string(&self, id: ExprId) -> Option<Vec<u8>> {
        match &self.thir[id].kind {
            ExprKind::Scope { value, .. }
            | ExprKind::Borrow { arg: value, .. }
            | ExprKind::Deref { arg: value } => self.byte_string(*value),
            ExprKind::Literal { lit, .. } => match &lit.node {
                LitKind::ByteStr(bytes, _) => Some(bytes.as_byte_str().to_vec()),
                _ => None,
            },
            _ => None,
        }
    }
}
