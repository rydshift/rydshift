//! Selection of the implementation evidence carried by calls.

pub(in crate::resolve) mod bounds;
mod collections;
mod copies;
mod copy_parts;
mod defaults;
mod entry;
mod specialized;
mod standard;
mod vtables;

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    GenericArgsRef, TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt, TypingEnv,
};
use rustc_span::Span;
use rydshift_ir::call::{
    EqCapability, Proof, ProofSource, TraitId, TrustedCapability, TypeIdentity,
};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::{Lender, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::Resolver;
use super::super::paths::{is_erased_runtime_type, std_path};
use super::super::selection::{
    SelectedImpl, obligation_arguments, revealed_obligation, select_impl, std_trait_def,
};
use crate::resolve::layouts::DemandKind;

struct ProofCx<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    typing_env: TypingEnv<'tcx>,
    owner: DefId,
}

impl<'r, 'tcx> ProofCx<'r, 'tcx> {
    fn new(resolver: &'r Resolver<'tcx>, owner: DefId) -> Self {
        Self {
            resolver,
            typing_env: TypingEnv::post_analysis(resolver.tcx, owner),
            owner,
        }
    }

    fn of(resolver: &'r Resolver<'tcx>, typing_env: TypingEnv<'tcx>, owner: DefId) -> Self {
        Self {
            resolver,
            typing_env,
            owner,
        }
    }

    fn ty(&self, ty: Ty<'tcx>, span: Span) -> Type {
        self.resolver.resolve_type(ty, span)
    }

    fn selected_proof(&self, selected: RustTraitRef<'tcx>, span: Span) -> Proof {
        let tcx = self.resolver.tcx;
        // Written as the body sees it: a callee's bound at what the call instantiates it at may
        // name a projection rustc normalizes there, as `<Enumerate<I> as Iterator>::Item`.
        let selected = self.normalized(tcx.erase_and_anonymize_regions(revealed_obligation(
            tcx,
            tcx.erase_and_anonymize_regions(selected),
        )));
        let trait_ref = self
            .resolver
            .resolve_trait_ref(selected, span)
            .unwrap_or_else(|| TraitRef {
                trait_id: TraitId::Std(StdTrait::Sized),
                self_ty: Type::Never,
                arguments: Vec::new(),
            });
        let mut type_arguments = Vec::new();
        let mut const_arguments = Vec::new();
        let mut nested = Vec::new();
        let mut supertraits = Vec::new();
        let mut layouts = None;
        let overflow = self
            .owner
            .as_local()
            .map(|owner| self.resolver.decided_for(owner).overflow);
        let source = match select_impl(tcx, self.typing_env, selected) {
            Some(SelectedImpl::Impl { impl_id, .. }) if self.resolver.is_pending_impl(impl_id) => {
                ProofSource::Builtin
            }
            Some(SelectedImpl::Impl { impl_id, arguments }) if self.resolver.is_user(impl_id) => {
                type_arguments.extend(arguments.types().map(|ty| self.ty(ty, span)));
                layouts = Some(self.resolver.layout_site(
                    self.owner,
                    span,
                    DemandKind::Impl {
                        implementation: impl_id,
                        arguments,
                    },
                ));
                const_arguments = self.resolver.const_arguments(arguments, span);
                nested = self.impl_bound_proofs(impl_id, arguments, span);
                supertraits = self.supertrait_proofs(selected, span);
                match self.resolver.symbol_of(impl_id) {
                    Some(symbol) => ProofSource::Local(symbol),
                    None => {
                        self.resolver
                            .error(span, "rydshift: selected impl has no identity");
                        ProofSource::Standard
                    }
                }
            }
            Some(SelectedImpl::Impl { .. })
                if let Some(source) = self.phantom_debug(selected, span) =>
            {
                source
            }
            Some(SelectedImpl::Impl { impl_id, arguments }) => {
                nested = self.impl_bound_proofs(impl_id, arguments, span);
                nested.extend(self.default_key_proofs(selected, span));
                nested.extend(self.default_adapter_proofs(selected, span));
                layouts = self.default_growth(selected, span);
                // A collection gathered through a bound's record is built as `collect` builds it.
                if let Some((building, sorted)) = self.collected(selected, span) {
                    nested = building;
                    layouts = sorted;
                }
                if let Some((building, built)) = self.converted(selected, span) {
                    nested.extend(building);
                    layouts = built;
                }
                if let Some((building, built)) = self.set_operation(selected, span) {
                    nested.extend(building);
                    layouts = built;
                }
                let made = self.made_iterator_proof(selected, &nested, span);
                nested.extend(made);
                let cloned = self.cloned_item_proof(selected, &nested, span);
                nested.extend(cloned);
                supertraits = self.supertrait_proofs(selected, span);
                ProofSource::Standard
            }
            Some(SelectedImpl::Builtin {
                nested: obligations,
            }) => {
                // A builtin `Copy` or `Clone` of a tuple or an array carries one proof of that
                // trait per part, in order. Selection reports none once the parts hold.
                nested = if self.builtin_product(selected) {
                    self.product_part_proofs(selected, span)
                } else {
                    obligations
                        .into_iter()
                        .filter(|trait_ref| self.runtime_trait(trait_ref.def_id))
                        .map(|trait_ref| self.selected_proof(trait_ref, span))
                        .collect()
                };
                supertraits = self.supertrait_proofs(selected, span);
                ProofSource::Builtin
            }
            Some(SelectedImpl::Vtable) => {
                nested = self.vtable_associated_proofs(selected, span);
                nested.extend(self.vtable_identity(selected, span));
                ProofSource::Vtable {
                    supertraits: self.vtable_supertrait_steps(selected, span),
                }
            }
            Some(SelectedImpl::Enclosing) => {
                if let Some(source) = self.associated_type_bound_source(selected, span) {
                    source
                } else if let Some((index, supertraits)) =
                    self.enclosing_bound_source(selected, span)
                {
                    ProofSource::EnclosingBound { index, supertraits }
                } else {
                    self.resolver
                        .error(span, "rydshift: selected enclosing bound is not declared");
                    ProofSource::Standard
                }
            }
            None => {
                self.resolver.error(
                    span,
                    format!("rydshift: no implementation satisfies `{selected}`"),
                );
                ProofSource::Standard
            }
        };
        // The standard library's `Any` of a type is its identity, rustc's `TypeId` of it, which
        // generic code is handed by its callers.
        let trusted = self.trusted_capability(selected, trait_ref.trait_id);
        let source = match source {
            ProofSource::Standard | ProofSource::Builtin
                if trait_ref.trait_id == TraitId::Std(StdTrait::Any) =>
            {
                if selected.self_ty().has_param() {
                    // Generic code is handed the identity of the whole type its callers know.
                    ProofSource::HandedTypeIdentity(self.resolver.identity_site(
                        self.owner,
                        span,
                        selected.self_ty(),
                    ))
                } else {
                    ProofSource::TypeIdentity(TypeIdentity(
                        tcx.type_id_hash(selected.self_ty()).as_u128(),
                    ))
                }
            }
            ProofSource::Standard
                if trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
                    && matches!(
                        trait_ref.self_ty,
                        Type::Std(StdType::Iterated(StdIterator::Zip), _)
                    )
                    && trusted == TrustedCapability::Yes =>
            {
                ProofSource::OpaqueZip
            }
            source => source,
        };
        // The standard library's `fmt::Pointer` writes where a value is in memory, which no
        // value of the translated program has.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Pointer))
            && matches!(source, ProofSource::Standard | ProofSource::Builtin)
        {
            self.resolver.error(
                span,
                "rydshift: the standard library's `fmt::Pointer` writes the address of a value, which no value of the translated program has",
            );
        }
        // A function pointer is hashed and ordered by its address, which no function has here.
        if matches!(
            trait_ref.trait_id,
            TraitId::Std(StdTrait::Hash | StdTrait::PartialOrd | StdTrait::Ord)
        ) && matches!(trait_ref.self_ty, Type::Function { .. })
        {
            self.resolver.error(span, "rydshift: a function pointer hashed or ordered, which Rust does by its address, which no function of the translated program has");
        }
        // `Debug` of `chunks_mut` and its kin writes the address of the slice it windows.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            && matches!(source, ProofSource::Standard)
            && matches!(
                trait_ref.self_ty,
                Type::Std(
                    StdType::Iterated(StdIterator::Borrowing(Lender::ChunksMut)),
                    _
                )
            )
        {
            self.resolver.error(
                span,
                "rydshift: the standard library's `Debug` of a slice's mutable chunks writes the address of the slice, which no value of the translated program has",
            );
        }
        let eq = self.eq_capability(selected, trait_ref.trait_id);
        let object_copy = self.object_copy(selected, span);
        Proof {
            trait_ref,
            declared_trait_ref: None,
            source,
            type_arguments,
            const_arguments,
            nested: nested.into_boxed_slice(),
            supertraits,
            overflow,
            layouts,
            eq,
            trusted,
            object_copy,
        }
    }

    fn impl_bound_proofs(
        &self,
        impl_id: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        self.resolver
            .elaborated_trait_refs(impl_id, arguments, span)
            .into_iter()
            .filter(|trait_ref| !is_erased_runtime_type(tcx, self.normalize(trait_ref.self_ty())))
            .filter(|trait_ref| {
                self.resolver.is_user(trait_ref.def_id)
                    || self.runtime_trait(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id)) == Some(StdTrait::Eq)
            })
            .map(|trait_ref| self.selected_proof(trait_ref, span))
            .flat_map(|proof| {
                if self.runtime_trait_id(proof.trait_ref.trait_id) {
                    vec![proof]
                } else {
                    proof.supertraits
                }
            })
            .collect()
    }

    fn builtin_product(&self, selected: RustTraitRef<'tcx>) -> bool {
        matches!(
            StdTrait::parse(&std_path(self.resolver.tcx, selected.def_id)),
            Some(StdTrait::Copy | StdTrait::Clone)
        ) && matches!(
            selected.self_ty().kind(),
            TyKind::Tuple(_) | TyKind::Array(_, _)
        )
    }

    fn product_part_proofs(&self, selected: RustTraitRef<'tcx>, span: Span) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        let parts: Vec<Ty<'tcx>> = match selected.self_ty().kind() {
            TyKind::Tuple(fields) => fields.iter().collect(),
            TyKind::Array(element, _) => vec![*element],
            _ => return Vec::new(),
        };
        parts
            .into_iter()
            .map(|part| {
                self.selected_proof(
                    RustTraitRef::new(
                        tcx,
                        selected.def_id,
                        obligation_arguments(tcx, selected.def_id, part, &[]),
                    ),
                    span,
                )
            })
            .collect()
    }

    fn supertrait_proofs(&self, trait_ref: RustTraitRef<'tcx>, span: Span) -> Vec<Proof> {
        self.record_supertraits(trait_ref)
            .into_iter()
            .map(|supertrait| self.selected_proof(supertrait, span))
            .collect()
    }

    fn vtable_supertrait_steps(&self, selected: RustTraitRef<'tcx>, span: Span) -> Vec<TraitId> {
        let TyKind::Dynamic(predicates, ..) = selected.self_ty().kind() else {
            self.resolver
                .error(span, "rydshift: vtable proof is not for a trait object");
            return Vec::new();
        };
        let Some(principal) = predicates.principal() else {
            self.resolver
                .error(span, "rydshift: trait object has no principal trait");
            return Vec::new();
        };
        let root = self
            .resolver
            .tcx
            .instantiate_bound_regions_with_erased(principal)
            .with_self_ty(self.resolver.tcx, selected.self_ty());
        self.supertrait_path(root, selected)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|step| self.resolver.resolve_trait_ref(step, span))
            .map(|step| step.trait_id)
            .collect()
    }

    fn runtime_trait(&self, trait_id: DefId) -> bool {
        let path = std_path(self.resolver.tcx, trait_id);
        matches!(
            StdTrait::parse(&path),
            Some(
                StdTrait::Fmt(_)
                    | StdTrait::Copy
                    | StdTrait::Clone
                    | StdTrait::PartialEq
                    | StdTrait::PartialOrd
                    | StdTrait::Ord
                    | StdTrait::Hash
                    | StdTrait::Hasher
                    | StdTrait::FmtWrite
                    | StdTrait::IoWrite
                    | StdTrait::IoRead
                    | StdTrait::BufRead
                    | StdTrait::Seek
                    | StdTrait::BuildHasher
                    | StdTrait::Default
                    | StdTrait::Iterator
                    | StdTrait::Binary(_)
                    | StdTrait::Assign(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::Index
                    | StdTrait::IndexMut
                    | StdTrait::From
                    | StdTrait::TryFrom
                    | StdTrait::Into
                    | StdTrait::TryInto
                    | StdTrait::IntoIterator
                    | StdTrait::FromIterator
                    | StdTrait::Drop
                    | StdTrait::Future
                    | StdTrait::Error
                    | StdTrait::Any
                    | StdTrait::View(_)
                    | StdTrait::ToString
                    | StdTrait::ToOwned
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator
                    | StdTrait::Sum
                    | StdTrait::Product
                    | StdTrait::Extend
                    | StdTrait::Termination
                    | StdTrait::RangeBounds
                    | StdTrait::SliceIndex
                    | StdTrait::Try
                    | StdTrait::FromResidual
                    | StdTrait::Residual
            )
        ) || self.resolver.is_user(trait_id)
    }

    fn runtime_trait_id(&self, trait_id: TraitId) -> bool {
        match trait_id {
            TraitId::Std(trait_id) => !trait_id.is_marker(),
            TraitId::User(_) => true,
        }
    }

    fn prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Proof {
        let Some(def_id) = std_trait_def(self.resolver.tcx, trait_id) else {
            self.resolver
                .error(span, "rydshift: this standard trait has no definition");
            return Proof {
                trait_ref: TraitRef {
                    trait_id: TraitId::Std(trait_id),
                    self_ty: self.ty(self_ty, span),
                    arguments: arguments
                        .iter()
                        .copied()
                        .map(|argument| self.ty(argument, span))
                        .collect(),
                },
                declared_trait_ref: None,
                source: ProofSource::Standard,
                type_arguments: Vec::new(),
                const_arguments: Vec::new(),
                nested: Box::new([]),
                supertraits: Vec::new(),
                overflow: self
                    .owner
                    .as_local()
                    .map(|owner| self.resolver.decided_for(owner).overflow),
                layouts: None,
                eq: EqCapability::No,
                trusted: TrustedCapability::No,
                object_copy: None,
            };
        };
        self.selected_proof(
            RustTraitRef::new(
                self.resolver.tcx,
                def_id,
                obligation_arguments(self.resolver.tcx, def_id, self_ty, arguments),
            ),
            span,
        )
    }

    fn try_prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Option<Proof> {
        let def_id = std_trait_def(self.resolver.tcx, trait_id)?;
        let selected = RustTraitRef::new(
            self.resolver.tcx,
            def_id,
            obligation_arguments(self.resolver.tcx, def_id, self_ty, arguments),
        );
        select_impl(self.resolver.tcx, self.typing_env, selected)?;
        Some(self.selected_proof(selected, span))
    }
}

/// Parts a `Copy` impl copies through a bound. Empty for every other impl.
pub(in crate::resolve) fn copy_impl_parts<'tcx>(
    resolver: &Resolver<'tcx>,
    impl_id: DefId,
    self_ty: Ty<'tcx>,
    span: Span,
    trait_ref: Option<&TraitRef>,
) -> Vec<Proof> {
    let Some(trait_ref) = trait_ref else {
        return Vec::new();
    };
    if trait_ref.trait_id != TraitId::Std(StdTrait::Copy) {
        return Vec::new();
    }
    ProofCx::new(resolver, impl_id).copy_bound_parts(self_ty, span)
}
