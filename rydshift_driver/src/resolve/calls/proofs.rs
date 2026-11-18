//! The proofs a call carries: one for each bound its callee declares.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, TraitRef as RustTraitRef, TyKind};
use rydshift_ir::call::{Call, CallItem, MethodArguments, Proof, TraitId};
use rydshift_ir::expression::Destructor;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;

use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;
use crate::resolve::paths::std_path;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// A function of the crate at `generic_args`, with the proof of each of its bounds.
    pub(in crate::resolve) fn function_call(
        &self,
        symbol: SymbolId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Call {
        self.refuse_held_objects(def_id, generic_args, span);
        Call {
            item: CallItem::Function(symbol),
            type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
            selected_self_ty: None,
            const_arguments: self.resolver.const_arguments(generic_args, span),
            proofs: self.call_proofs(def_id, generic_args, span),
            layouts: Some(self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Function {
                    callee: def_id,
                    arguments: generic_args,
                },
            )),
            caller: self.call_caller(def_id, generic_args, span),
            site: Some(self.caller(span)),
            provided: None,
        }
    }

    /// The function value `id`, with where it reports a panic where it tracks its caller.
    pub(in crate::resolve) fn reified_function_call(
        &self,
        id: ExprId,
        symbol: SymbolId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Call {
        let mut call = self.function_call(symbol, def_id, generic_args, span);
        call.caller = self.value_caller(id, def_id, generic_args);
        call.site = None;
        call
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
            const_arguments: self
                .resolver
                .own_const_arguments(def_id, generic_args, span),
            proofs: self.own_proofs(def_id, generic_args, span),
            layouts: Some(self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Requirement {
                    method: def_id,
                    arguments: generic_args,
                },
            )),
        }
    }

    /// The proof of each bound that `def_id`, a provided method of a standard trait, declares
    /// itself, and of each that one implies, as the program's own items take them.
    pub(super) fn provided_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        let identity = GenericArgs::identity_for_item(tcx, def_id);
        // Its bounds name the trait's associated types of the receiver, which the call's types
        // give.
        let instantiated = self
            .resolver
            .provided_trait_refs(def_id, generic_args, span)
            .into_iter()
            .map(|trait_ref| {
                tcx.try_normalize_erasing_regions(
                    self.typing_env,
                    rustc_middle::ty::Unnormalized::new_wip(trait_ref),
                )
                .unwrap_or(trait_ref)
            })
            .collect();
        self.proofs_of(
            instantiated,
            self.resolver.provided_trait_refs(def_id, identity, span),
            span,
        )
    }

    /// The proof of each bound that `def_id` declares itself.
    pub(super) fn own_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Vec<Proof> {
        let identity = GenericArgs::identity_for_item(self.resolver.tcx, def_id);
        self.proofs_of(
            self.resolver
                .own_elaborated_trait_refs(def_id, generic_args, span),
            self.resolver
                .own_elaborated_trait_refs(def_id, identity, span),
            span,
        )
    }

    /// What a value of the struct or enum `adt` keeps from where it is built for its destructor:
    /// proofs of the `Drop` impl's bounds and the layouts its record hands `Drop::drop`.
    pub(in crate::resolve) fn destructor(
        &self,
        adt: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Option<Destructor> {
        let tcx = self.resolver.tcx;
        let destructor = tcx.adt_destructor(adt)?;
        let implementation = tcx.parent(destructor.did);
        let self_ty = tcx
            .type_of(implementation)
            .instantiate_identity()
            .skip_normalization();
        let TyKind::Adt(_, declared) = self_ty.kind() else {
            return None;
        };
        // A `Drop` impl is generic over the type's parameters, in any order.
        let impl_arguments = GenericArgs::for_item(tcx, implementation, |param, _| {
            let own = tcx.mk_param_from_def(param);
            declared
                .iter()
                .position(|argument| argument == own)
                .and_then(|position| arguments.get(position).copied())
                .unwrap_or(own)
        });
        Some(Destructor {
            proofs: self.call_proofs(destructor.did, impl_arguments, span),
            layouts: self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Impl {
                    implementation,
                    arguments: impl_arguments,
                },
            ),
        })
    }

    pub(in crate::resolve) fn call_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Vec<Proof> {
        let identity = GenericArgs::identity_for_item(self.resolver.tcx, def_id);
        self.proofs_of(
            self.resolver
                .elaborated_trait_refs(def_id, generic_args, span),
            self.resolver.elaborated_trait_refs(def_id, identity, span),
            span,
        )
    }

    /// The proof of each of `trait_refs` that an item is handed a record or a marker for.
    fn proofs_of(
        &self,
        trait_refs: Vec<RustTraitRef<'tcx>>,
        declared: Vec<RustTraitRef<'tcx>>,
        span: rustc_span::Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        trait_refs
            .into_iter()
            .zip(declared)
            .filter(|(trait_ref, _)| {
                self.resolver.is_user(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id)).is_some()
            })
            // A bound by a protocol Swift's own types conform to bounds Swift's generic code as
            // itself, and nothing is handed for it.
            .filter(|(trait_ref, _)| {
                !matches!(
                    self.resolver.conformance_of(trait_ref.def_id),
                    Some((_, ConformanceKind::Direct))
                )
            })
            .filter(|(trait_ref, _)| {
                let Some(trait_ref) = self.resolver.resolve_trait_ref(*trait_ref, span) else {
                    return false;
                };
                !matches!(trait_ref.trait_id, TraitId::Std(trait_id) if trait_id.is_marker())
            })
            .map(|(trait_ref, declared)| {
                let mut proof = self.selected_proof(trait_ref, span);
                proof.declared_trait_ref = self
                    .resolver
                    .resolve_trait_ref(declared, span)
                    .map(Box::new);
                proof
            })
            .collect()
    }
}
