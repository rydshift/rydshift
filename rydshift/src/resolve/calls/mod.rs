//! Calls: the callee is resolved to a function of the crate or to a std item.

mod cells;
mod collection;
mod impls;
mod iterator;
mod std_traits;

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
use super::paths::std_key;
use crate::ir::call::{
    Call, CallItem, MethodArguments, Proof, ProofSource, StdTraitMethod, StdTraitMethodName,
    TraitId, TraitMethodId,
};
use crate::ir::expression::{CallReceiver, Expression, ExpressionKind, Literal};
use crate::ir::generics::TraitRef;
use crate::ir::std_item::collection::CollectionFunction;
use crate::ir::std_item::fmt::FmtTrait;
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::special::SpecialCall;
use crate::ir::std_item::{StdItem, StdTrait, StdType};
use crate::ir::symbol::SymbolId;
use crate::ir::types::Type;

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
        let external_path = (!def_id.is_local()).then(|| std_key(self.resolver.tcx, *def_id));
        if external_path.as_deref().and_then(SpecialCall::parse) == Some(SpecialCall::ClosureCall) {
            let receiver = if self.resolver.tcx.lang_items().fn_once_trait()
                == self.resolver.tcx.trait_of_assoc(*def_id)
            {
                CallReceiver::Consumed
            } else {
                CallReceiver::Borrowed
            };
            return self.call_function_value(id, args, receiver);
        }
        let resolved_trait_method = self.resolved_trait_method(*def_id, generic_args);
        let kind = if let Some((symbol, target, selected_args)) = resolved_trait_method {
            ExpressionKind::Call {
                call: Call {
                    item: CallItem::Function(symbol),
                    type_arguments: selected_args.types().map(|ty| self.ty(ty, span)).collect(),
                    const_arguments: self.resolver.const_arguments(target, selected_args, span),
                    proofs: self.call_proofs(target, selected_args, span),
                },
                arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
            }
        } else if def_id.is_local()
            && let Some(trait_def) = self.resolver.tcx.trait_of_assoc(*def_id)
            && let (Some(trait_symbol), Some(method_symbol)) = (
                self.resolver.symbol_of(trait_def),
                self.resolver.symbol_of(*def_id),
            )
        {
            ExpressionKind::Call {
                call: Call {
                    item: CallItem::TraitMethod {
                        trait_id: TraitId::User(trait_symbol),
                        method: TraitMethodId::User(method_symbol),
                    },
                    type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
                    const_arguments: self.resolver.const_arguments(*def_id, generic_args, span),
                    // The proof of the trait, then of each bound the method declares itself.
                    proofs: std::iter::once(self.selected_proof(
                        RustTraitRef::from_assoc(self.resolver.tcx, trait_def, generic_args),
                        span,
                    ))
                    .chain(self.own_proofs(*def_id, generic_args, span))
                    .collect(),
                },
                arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
            }
        } else if def_id.is_local() {
            match self.resolver.symbol_of(*def_id) {
                Some(symbol) => ExpressionKind::Call {
                    call: self.function_call(symbol, *def_id, generic_args, span),
                    arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
                },
                None => return self.unresolved(id, "a call to an unresolved item"),
            }
        } else {
            let path = external_path.unwrap_or_else(|| std_key(self.resolver.tcx, *def_id));
            let special = SpecialCall::parse(&path);
            if matches!(special, Some(SpecialCall::Layout | SpecialCall::Transmute)) {
                let what = match special {
                    Some(SpecialCall::Layout) => "memory layout queries",
                    Some(SpecialCall::Transmute) => "`transmute` calls",
                    Some(SpecialCall::ClosureCall | SpecialCall::FormatArguments) | None => {
                        return self.unresolved(id, "this compiler-handled call");
                    }
                };
                self.resolver.requires_wasm(span, what);
                return self.unresolved_expression(id);
            }
            if special == Some(SpecialCall::FormatArguments) {
                match self.format_arguments(args) {
                    Some(kind) => kind,
                    None => return self.unresolved(id, "this format template"),
                }
            } else if let Some(method) = StdTraitMethod::parse(&path) {
                let mut types = generic_args.types();
                let Some(self_ty) = types.next() else {
                    return self.unresolved(id, "a standard trait call without Self");
                };
                let self_ty = match method.method {
                    StdTraitMethodName::From | StdTraitMethodName::FromIterator => {
                        self.ty(thir[id].ty, span)
                    }
                    StdTraitMethodName::Into
                    | StdTraitMethodName::Deref
                    | StdTraitMethodName::IntoIterator
                    | StdTraitMethodName::Index
                    | StdTraitMethodName::Hash
                    | StdTraitMethodName::Format(_) => self.ty(self_ty, span),
                };
                let trait_ref = TraitRef {
                    trait_id: TraitId::Std(method.trait_id),
                    self_ty,
                    arguments: types.map(|ty| self.ty(ty, span)).collect(),
                };
                let Some(trait_def) = self.resolver.tcx.trait_of_assoc(*def_id) else {
                    return self.unresolved(id, "a trait method without its trait");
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
                if method.method == StdTraitMethodName::FromIterator {
                    let collection = match trait_ref.self_ty.peel_references() {
                        Type::Std(StdType::HashMap, _) => Some(CollectionFunction::CollectHashMap),
                        Type::Std(StdType::HashSet, _) => Some(CollectionFunction::CollectHashSet),
                        Type::Std(StdType::BTreeMap, _) => {
                            Some(CollectionFunction::CollectBTreeMap)
                        }
                        Type::Std(StdType::BTreeSet, _) => {
                            Some(CollectionFunction::CollectBTreeSet)
                        }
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
                        | Type::Projection { .. } => None,
                    };
                    proof.nested = collection.map_or_else(Vec::new, |collection| {
                        self.collection_impls(collection, id, span)
                    });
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
                        const_arguments: self.resolver.const_arguments(*def_id, generic_args, span),
                        proofs: std::iter::once(proof).chain(yields).collect(),
                    },
                    arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
                }
            } else {
                match StdItem::parse(&path) {
                    Some(StdItem::Iter(
                        general @ (IterFunction::TryFold | IterFunction::TryForEach),
                    )) => {
                        let folds = general == IterFunction::TryFold;
                        let function = match self.ty(thir[id].ty, span).peel_references() {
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
                                proofs: self.std_impls(item, *def_id, generic_args, id),
                            },
                            arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
                        }
                    }
                    Some(item) => ExpressionKind::Call {
                        call: Call {
                            item: CallItem::Std(item),
                            type_arguments: Vec::new(),
                            const_arguments: Vec::new(),
                            proofs: self.std_impls(item, *def_id, generic_args, id),
                        },
                        arguments: args.iter().map(|argument| self.expr(*argument)).collect(),
                    },
                    None => {
                        self.resolver
                            .error(span, format!("rydshift: `{path}` is not supported"));
                        return self.unresolved_expression(id);
                    }
                }
            }
        };
        Expression {
            kind,
            ty: self.ty(thir[id].ty, span),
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

    fn unresolved_expression(&self, id: ExprId) -> Expression {
        let expression = &self.thir[id];
        Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty: self.ty(expression.ty, expression.span),
            span: self.resolver.span(expression.span),
        }
    }

    /// A function of the crate at `generic_args`, with the proof of each of its bounds.
    pub(in crate::resolve) fn function_call(
        &self,
        symbol: SymbolId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Call {
        Call {
            item: CallItem::Function(symbol),
            type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
            const_arguments: self.resolver.const_arguments(def_id, generic_args, span),
            proofs: self.call_proofs(def_id, generic_args, span),
        }
    }

    /// What a trait method is handed for the generics it declares itself.
    pub(in crate::resolve) fn method_arguments(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> MethodArguments {
        MethodArguments {
            type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
            const_arguments: self.resolver.const_arguments(def_id, generic_args, span),
            proofs: self.own_proofs(def_id, generic_args, span),
        }
    }

    /// The proof of each bound that `def_id` declares itself.
    fn own_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Vec<Proof> {
        self.proofs_of(
            self.resolver
                .own_elaborated_trait_refs(def_id, generic_args, span),
            span,
        )
    }

    fn call_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Vec<Proof> {
        self.proofs_of(
            self.resolver
                .elaborated_trait_refs(def_id, generic_args, span),
            span,
        )
    }

    /// The proof of each of `trait_refs` that an item is handed a record or a marker for.
    fn proofs_of(&self, trait_refs: Vec<RustTraitRef<'tcx>>, span: rustc_span::Span) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        trait_refs
            .into_iter()
            .filter(|trait_ref| {
                trait_ref.def_id.is_local()
                    || StdTrait::parse(&super::paths::std_path(tcx, trait_ref.def_id)).is_some()
            })
            .filter(|trait_ref| {
                let Some(trait_ref) = self.resolver.resolve_trait_ref(*trait_ref, span) else {
                    return false;
                };
                !matches!(
                    trait_ref.trait_id,
                    TraitId::Std(
                        StdTrait::Sized
                            | StdTrait::MetaSized
                            | StdTrait::Eq
                            | StdTrait::StructuralPartialEq
                            | StdTrait::TrivialClone
                            | StdTrait::Destruct
                    )
                )
            })
            .map(|trait_ref| self.selected_proof(trait_ref, span))
            .collect()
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

    fn call_argument_source_type(&self, id: ExprId) -> Option<Ty<'tcx>> {
        let ExprKind::Call { args, .. } = &self.thir[id].kind else {
            return None;
        };
        let mut argument = *args.first()?;
        loop {
            match &self.thir[argument].kind {
                ExprKind::Scope { value, .. }
                | ExprKind::Borrow { arg: value, .. }
                | ExprKind::Deref { arg: value }
                | ExprKind::PointerCoercion { source: value, .. } => argument = *value,
                _ => return Some(self.thir[argument].ty),
            }
        }
    }

    fn iterator_item_source_type(&self, id: ExprId) -> Option<Ty<'tcx>> {
        let self_ty = self.call_argument_source_type(id)?.peel_refs();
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
