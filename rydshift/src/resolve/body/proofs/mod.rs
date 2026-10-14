//! Selection of the implementation evidence carried by calls.

pub(in crate::resolve) mod bounds;
mod copy_parts;

use super::super::Resolver;
use super::super::paths::{is_erased_runtime_type, std_path};
use super::super::selection::{
    SelectedImpl, obligation_arguments, revealed_obligation, select_impl, std_trait_def,
};
use super::BodyResolver;
use crate::ir::call::{Proof, ProofSource, TraitId};
use crate::ir::generics::TraitRef;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::types::Type;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    GenericArgsRef, TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt, TypingEnv,
};
use rustc_span::{Span, sym};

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
        let selected = tcx.erase_and_anonymize_regions(revealed_obligation(
            tcx,
            tcx.erase_and_anonymize_regions(selected),
        ));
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
        let source = match select_impl(tcx, self.typing_env, selected) {
            Some(SelectedImpl::Impl { impl_id, arguments }) if self.resolver.is_user(impl_id) => {
                type_arguments.extend(arguments.types().map(|ty| self.ty(ty, span)));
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
            Some(SelectedImpl::Vtable) => ProofSource::Vtable {
                supertraits: self.vtable_supertrait_steps(selected, span),
            },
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
        Proof {
            trait_ref,
            source,
            type_arguments,
            const_arguments,
            nested,
            supertraits,
        }
    }

    /// The proof of `PhantomData<T>: Debug`, which prints the name of `T`. Generic code is not
    /// given the names of its type parameters, so there `T` must name no parameter.
    fn phantom_debug(&self, selected: RustTraitRef<'tcx>, span: Span) -> Option<ProofSource> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return None;
        };
        if tcx.get_diagnostic_item(sym::Debug) != Some(selected.def_id)
            || tcx.lang_items().phantom_data() != Some(adt.did())
        {
            return None;
        }
        let marked = arguments.type_at(0);
        if marked.has_param() {
            self.resolver.error(
                span,
                format!("rydshift: formatting `PhantomData<{marked}>` writes the name of `{marked}`, which generic code is not given"),
            );
        }
        Some(ProofSource::TypeName(rustc_const_eval::util::type_name(
            tcx, marked,
        )))
    }

    /// An empty map, set or heap is built with the proofs its keys are hashed or ordered by,
    /// which `Default` does not ask for.
    fn default_key_proofs(&self, selected: RustTraitRef<'tcx>, span: Span) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::Default) != Some(selected.def_id) {
            return Vec::new();
        }
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return Vec::new();
        };
        let Some(key) = arguments.types().next() else {
            return Vec::new();
        };
        let traits: &[StdTrait] = match StdType::parse(&std_path(tcx, adt.did())) {
            Some(StdType::HashMap | StdType::HashSet) => &[StdTrait::Hash, StdTrait::PartialEq],
            Some(StdType::BTreeMap | StdType::BTreeSet | StdType::BinaryHeap) => &[StdTrait::Ord],
            Some(_) | None => &[],
        };
        traits
            .iter()
            .map(|trait_id| self.prove(*trait_id, key, &[], span))
            .collect()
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
            .filter(|trait_ref| !is_erased_runtime_type(tcx, trait_ref.self_ty()))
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
            )
        ) || self.resolver.is_user(trait_id)
            && !matches!(
                StdTrait::parse(&path),
                Some(
                    StdTrait::Sized
                        | StdTrait::MetaSized
                        | StdTrait::Eq
                        | StdTrait::StructuralPartialEq
                        | StdTrait::TrivialClone
                        | StdTrait::Destruct
                )
            )
    }

    fn runtime_trait_id(&self, trait_id: TraitId) -> bool {
        !matches!(
            trait_id,
            TraitId::Std(
                StdTrait::Sized
                    | StdTrait::MetaSized
                    | StdTrait::Eq
                    | StdTrait::StructuralPartialEq
                    | StdTrait::TrivialClone
                    | StdTrait::Destruct
            )
        )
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
                source: ProofSource::Standard,
                type_arguments: Vec::new(),
                const_arguments: Vec::new(),
                nested: Vec::new(),
                supertraits: Vec::new(),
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

impl<'r, 'tcx> BodyResolver<'r, 'tcx> {
    pub(in crate::resolve) fn selected_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Proof {
        ProofCx::of(self.resolver, self.typing_env, self.owner).selected_proof(selected, span)
    }

    pub(in crate::resolve) fn prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Proof {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .prove(trait_id, self_ty, arguments, span)
    }

    pub(in crate::resolve) fn try_prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Option<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .try_prove(trait_id, self_ty, arguments, span)
    }

    pub(in crate::resolve) fn copy_bound_parts(&self, ty: Ty<'tcx>, span: Span) -> Vec<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner).copy_bound_parts(ty, span)
    }

    pub(in crate::resolve) fn extend_copy_bound_parts(
        &self,
        ty: Ty<'tcx>,
        span: Span,
        parts: &mut Vec<Proof>,
    ) {
        for proof in self.copy_bound_parts(ty, span) {
            copy_parts::insert_bound_part(parts, proof);
        }
    }

    pub(in crate::resolve) fn type_is_copy(&self, ty: Ty<'tcx>) -> bool {
        self.resolver
            .tcx
            .type_is_copy_modulo_regions(self.typing_env, ty)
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
