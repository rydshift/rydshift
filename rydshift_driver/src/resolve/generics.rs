//! Generic declarations from rustc metadata.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, EarlyBinder, GenericArgsRef, GenericParamDefKind, TraitRef as RustTraitRef,
    TypeVisitableExt, TypingEnv, Upcast,
};
use rustc_span::{Span, kw};
use rustc_type_ir::elaborate::supertraits;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericParam, GenericParamId, GenericParamKind, Generics, ProjectionEquality, TraitRef,
};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;

use super::Resolver;
use super::selection::type_key;

mod observed;

impl<'tcx> Resolver<'tcx> {
    /// The generics `def_id` declares itself, resolved as its own declaration whichever item is
    /// being resolved: its bounds name its parameters, and its parent's, under its own bounds.
    pub(super) fn generics(&self, def_id: DefId) -> Generics {
        let _declaration = self.declaring(def_id);
        let owner = self.param_owner(def_id);
        let short_circuiting_fold = self.short_circuiting_fold(def_id);
        let definitions = self.tcx.generics_of(def_id);
        let params = definitions
            .own_params
            .iter()
            .filter_map(|param| {
                let kind = match param.kind {
                    GenericParamDefKind::Lifetime => return None,
                    GenericParamDefKind::Type { .. } => GenericParamKind::Type,
                    GenericParamDefKind::Const { .. } => GenericParamKind::Const(
                        self.resolve_type(
                            self.tcx
                                .type_of(param.def_id)
                                .instantiate_identity()
                                .skip_normalization(),
                            self.tcx.def_span(param.def_id),
                        ),
                    ),
                };
                // rustc answers in the item's own environment, so a parameter that is `Copy`
                // through a supertrait or a where clause is known to have no glue.
                let may_need_drop = matches!(param.kind, GenericParamDefKind::Type { .. })
                    && ty::Ty::new_param(self.tcx, param.index, param.name)
                        .needs_drop(self.tcx, TypingEnv::post_analysis(self.tcx, def_id));
                let value_observed = matches!(param.kind, GenericParamDefKind::Type { .. })
                    && self.value_observed(def_id, param.index);
                Some(GenericParam {
                    id: GenericParamId {
                        index: param.index,
                        name: param.name.to_string(),
                        is_self: param.name == kw::SelfUpper,
                        owner,
                    },
                    kind,
                    may_need_drop,
                    value_observed,
                })
            })
            .collect();
        let identity = ty::GenericArgs::identity_for_item(self.tcx, def_id);
        let clauses = self.own_clauses(def_id, identity);
        let trait_clauses = clauses
            .iter()
            .filter(|(clause, _span)| clause.as_trait_clause().is_some())
            .copied()
            .collect();
        let bounds = self
            .with_implied_records(trait_clauses, true)
            .into_iter()
            .filter_map(|(clause, span)| {
                let trait_clause = clause.as_trait_clause()?;
                let trait_ref = self
                    .tcx
                    .instantiate_bound_regions_with_erased(trait_clause)
                    .trait_ref;
                if short_circuiting_fold
                    && !self.is_user(trait_ref.def_id)
                    && folded_trait(&super::paths::std_path(self.tcx, trait_ref.def_id))
                {
                    return None;
                }
                self.resolve_trait_ref(trait_ref, span)
            })
            .collect();
        let projections = clauses
            .into_iter()
            .filter_map(|(clause, span)| {
                let projection = self
                    .tcx
                    .instantiate_bound_regions_with_erased(clause.as_projection_clause()?);
                let trait_def = self.tcx.trait_of_assoc(projection.def_id())?;
                if short_circuiting_fold
                    && !self.is_user(trait_def)
                    && folded_trait(&super::paths::std_path(self.tcx, trait_def))
                {
                    return None;
                }
                let value = projection.term.as_type()?;
                let ty = ty::Ty::new_projection(
                    self.tcx,
                    ty::IsRigid::No,
                    projection.def_id(),
                    projection.projection_term.args,
                );
                // What the equality pins is the projection, which its bound's types would
                // otherwise normalize away.
                let outer = self.pinning.replace(true);
                let projection = self.resolve_type(ty, span);
                self.pinning.set(outer);
                Some(ProjectionEquality {
                    projection,
                    value: self.resolve_type(value, span),
                })
            })
            .collect();
        Generics {
            params,
            bounds,
            projections,
        }
    }

    /// Whether `def_id` implements a short-circuiting fold of the iterator traits,
    /// `Iterator::try_fold` or `DoubleEndedIterator::try_rfold`, whose result the runtime's
    /// iterator witness fixes as its flow.
    pub(super) fn short_circuiting_fold(&self, def_id: DefId) -> bool {
        let declared = if self.tcx.impl_of_assoc(def_id).is_some() {
            match self.tcx.associated_item(def_id).trait_item_def_id() {
                Some(declared) => declared,
                None => return false,
            }
        } else {
            def_id
        };
        let Some(name) = self.tcx.opt_item_name(declared) else {
            return false;
        };
        let folding = match name.as_str() {
            "try_fold" | "try_for_each" | "try_find" | "try_reduce" => StdTrait::Iterator,
            "try_rfold" => StdTrait::DoubleEndedIterator,
            _ => return false,
        };
        self.tcx.trait_of_assoc(declared).is_some_and(|trait_def| {
            !self.is_user(trait_def)
                && StdTrait::parse(&super::paths::std_path(self.tcx, trait_def)) == Some(folding)
        })
    }

    /// Whether the item whose types are being resolved implements a short-circuiting fold.
    pub(super) fn resolving_short_circuiting_fold(&self) -> bool {
        self.owner
            .get()
            .is_some_and(|owner| self.short_circuiting_fold(owner))
    }

    pub(super) fn resolve_trait_ref(
        &self,
        trait_ref: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<TraitRef> {
        let trait_id = if self.is_user(trait_ref.def_id) {
            TraitId::User(self.symbol_of(trait_ref.def_id)?)
        } else {
            let path = super::paths::std_path(self.tcx, trait_ref.def_id);
            let Some(trait_id) = StdTrait::parse(&path) else {
                self.error(
                    span,
                    format!(
                        "rydshift: trait `{}` is not supported",
                        self.tcx.def_path_str(trait_ref.def_id)
                    ),
                );
                return None;
            };
            TraitId::Std(trait_id)
        };
        let self_ty = self.resolve_type(trait_ref.args.types().next()?, span);
        Some(TraitRef {
            trait_id,
            self_ty,
            arguments: self.generic_arguments(trait_ref.args.iter().skip(1), span),
        })
    }

    /// A bound on a parameter or a projection by a standard trait takes, beside its own
    /// record, the record of each standard supertrait that has one: `Clone` beside `Copy`,
    /// `PartialOrd` and `PartialEq` beside `Ord`. A standard record does not hold them.
    ///
    /// The bounds of a standard function take only `Clone` beside `Copy`: the runtime's
    /// functions are called with the records they ask for.
    pub(super) fn with_implied_records(
        &self,
        clauses: Vec<(ty::Clause<'tcx>, Span)>,
        local: bool,
    ) -> Vec<(ty::Clause<'tcx>, Span)> {
        let tcx = self.tcx;
        let mut present: Vec<_> = clauses
            .iter()
            .filter_map(|(clause, _)| trait_ref_of(tcx, *clause))
            .map(|trait_ref| type_key(tcx, trait_ref))
            .collect();
        let mut elaborated = Vec::with_capacity(clauses.len());
        for (clause, span) in clauses {
            elaborated.push((clause, span));
            // A user bound's record holds its standard supertraits' records, and not what those
            // imply in turn, which the bound takes beside it as a standard bound does.
            if let Some(bound) = trait_ref_of(tcx, clause)
                .filter(|bound| local && self.is_user(bound.def_id) && dictionary_bound(*bound))
            {
                for implied in self.implied_through_standard(bound) {
                    let key = type_key(tcx, implied);
                    if !present.contains(&key) {
                        present.push(key);
                        elaborated.push((implied.upcast(tcx), span));
                    }
                }
                continue;
            }
            let Some(bound) = trait_ref_of(tcx, clause)
                .filter(|bound| !self.is_user(bound.def_id) && dictionary_bound(*bound))
            else {
                continue;
            };
            for supertrait in supertraits(tcx, ty::Binder::dummy(bound)) {
                let supertrait = tcx.instantiate_bound_regions_with_erased(supertrait);
                let copied = tcx.lang_items().copy_trait() == Some(bound.def_id)
                    && tcx.lang_items().clone_trait() == Some(supertrait.def_id);
                if supertrait.def_id == bound.def_id
                    || !self.record_supertrait(supertrait.def_id)
                    || !(local || copied)
                {
                    continue;
                }
                let key = type_key(tcx, supertrait);
                if present.contains(&key) {
                    continue;
                }
                present.push(key);
                let implied: ty::Clause<'tcx> = supertrait.upcast(tcx);
                elaborated.push((implied, span));
            }
        }
        elaborated
    }

    /// The standard traits with records of their own that the standard supertraits of `bound`,
    /// a user trait's, imply and that no user trait of its supertraits names itself: `Debug` and
    /// `Display` of `Error`, `PartialOrd` of `Ord`.
    fn implied_through_standard(&self, bound: RustTraitRef<'tcx>) -> Vec<RustTraitRef<'tcx>> {
        let tcx = self.tcx;
        let mut named = Vec::new();
        let mut users = vec![bound];
        let mut seen = vec![bound.def_id];
        while let Some(user) = users.pop() {
            for clause in self.clauses(user.def_id, user.args) {
                let Some(trait_clause) = clause.as_trait_clause() else {
                    continue;
                };
                let supertrait = tcx
                    .instantiate_bound_regions_with_erased(trait_clause)
                    .trait_ref;
                if supertrait.def_id == user.def_id
                    || type_key(tcx, supertrait.self_ty()) != type_key(tcx, user.self_ty())
                {
                    continue;
                }
                if !self.is_user(supertrait.def_id) {
                    named.push(supertrait);
                } else if !seen.contains(&supertrait.def_id) {
                    seen.push(supertrait.def_id);
                    users.push(supertrait);
                }
            }
        }
        let mut implied: Vec<RustTraitRef<'tcx>> = Vec::new();
        for standard in &named {
            for supertrait in supertraits(tcx, ty::Binder::dummy(*standard)) {
                let supertrait = tcx.instantiate_bound_regions_with_erased(supertrait);
                if self.record_supertrait(supertrait.def_id)
                    && !named.iter().any(|own| own.def_id == supertrait.def_id)
                    && !implied.iter().any(|own| own.def_id == supertrait.def_id)
                {
                    implied.push(supertrait);
                }
            }
        }
        implied
    }

    /// Whether a standard trait that another one implies has a record of its own.
    fn record_supertrait(&self, trait_id: DefId) -> bool {
        matches!(
            StdTrait::parse(&super::paths::std_path(self.tcx, trait_id)),
            Some(
                StdTrait::Clone
                    | StdTrait::Copy
                    | StdTrait::PartialEq
                    | StdTrait::PartialOrd
                    | StdTrait::Fmt(_)
                    | StdTrait::View(ViewTrait::Borrow)
                    | StdTrait::Iterator
                    | StdTrait::Deref
                    | StdTrait::Index
            )
        )
    }

    /// Trait clauses of `def_id` with the records their standard bounds imply, instantiated at
    /// `generic_args`. What is implied is decided on the identity clause: a monomorphic use
    /// still passes every record.
    pub(super) fn elaborated_trait_refs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<RustTraitRef<'tcx>> {
        let identity = ty::GenericArgs::identity_for_item(self.tcx, def_id);
        let clauses = self
            .clauses(def_id, identity)
            .into_iter()
            .filter(|clause| clause.as_trait_clause().is_some())
            .map(|clause| (clause, span))
            .collect();
        self.instantiated_trait_refs(clauses, generic_args, self.is_user(def_id))
    }

    /// Every trait clause of `def_id`, instantiated at `generic_args`, and whether its identity
    /// clause needs a dictionary. Concrete clauses occupy their place but need no proof.
    pub(super) fn declared_trait_refs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<(RustTraitRef<'tcx>, bool)> {
        let identity = ty::GenericArgs::identity_for_item(self.tcx, def_id);
        let clauses = self
            .clauses(def_id, identity)
            .into_iter()
            .filter(|clause| clause.as_trait_clause().is_some())
            .map(|clause| (clause, span))
            .collect();
        self.with_implied_records(clauses, self.is_user(def_id))
            .into_iter()
            .filter_map(|(clause, _clause_span)| {
                let identity_ref = trait_ref_of(self.tcx, clause)?;
                let trait_clause = clause.as_trait_clause()?;
                let trait_ref = self
                    .tcx
                    .instantiate_bound_regions_with_erased(trait_clause)
                    .trait_ref;
                Some((
                    EarlyBinder::bind(self.tcx, trait_ref)
                        .instantiate(self.tcx, generic_args)
                        .skip_normalization(),
                    dictionary_bound(identity_ref),
                ))
            })
            .collect()
    }

    /// As `elaborated_trait_refs`, for the clauses `def_id` declares itself and not those of
    /// the trait or impl it is in.
    pub(super) fn own_elaborated_trait_refs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<RustTraitRef<'tcx>> {
        let identity = ty::GenericArgs::identity_for_item(self.tcx, def_id);
        let clauses = self
            .own_clauses(def_id, identity)
            .into_iter()
            .filter(|(clause, _clause_span)| clause.as_trait_clause().is_some())
            .map(|(clause, _clause_span)| (clause, span))
            .collect();
        self.instantiated_trait_refs(clauses, generic_args, self.is_user(def_id))
    }

    /// The same of a provided method of a standard trait, with the records the bounds it
    /// declares imply, as the program's items take them: what an impl's own of it is handed.
    pub(super) fn provided_trait_refs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<RustTraitRef<'tcx>> {
        let identity = ty::GenericArgs::identity_for_item(self.tcx, def_id);
        let clauses = self
            .own_clauses(def_id, identity)
            .into_iter()
            .filter(|(clause, _clause_span)| clause.as_trait_clause().is_some())
            .map(|(clause, _clause_span)| (clause, span))
            .collect();
        self.instantiated_trait_refs(clauses, generic_args, true)
    }

    fn instantiated_trait_refs(
        &self,
        clauses: Vec<(ty::Clause<'tcx>, Span)>,
        generic_args: GenericArgsRef<'tcx>,
        local: bool,
    ) -> Vec<RustTraitRef<'tcx>> {
        self.with_implied_records(clauses, local)
            .into_iter()
            // A bound on a concrete type is proved where it is written: the item is handed
            // nothing for it, as it declares nothing for it.
            .filter(|(clause, _)| trait_ref_of(self.tcx, *clause).is_some_and(dictionary_bound))
            .filter_map(|(clause, _clause_span)| {
                let trait_clause = clause.as_trait_clause()?;
                let trait_ref = self
                    .tcx
                    .instantiate_bound_regions_with_erased(trait_clause)
                    .trait_ref;
                Some(
                    EarlyBinder::bind(self.tcx, trait_ref)
                        .instantiate(self.tcx, generic_args)
                        .skip_normalization(),
                )
            })
            .collect()
    }
}

/// What the trait of `implemented` requires of each of its associated types, where it is
/// implemented: a record of the trait holds those of each.
pub(super) fn associated_bounds<'tcx>(
    tcx: ty::TyCtxt<'tcx>,
    implemented: RustTraitRef<'tcx>,
) -> Vec<RustTraitRef<'tcx>> {
    tcx.associated_items(implemented.def_id)
        .in_definition_order()
        .filter(|item| tcx.def_kind(item.def_id) == DefKind::AssocTy)
        .flat_map(|item| {
            // The type's own parameters stand for themselves.
            let args = implemented
                .args
                .extend_to(tcx, item.def_id, |param, _| match param.kind {
                    GenericParamDefKind::Lifetime => tcx.lifetimes.re_erased.into(),
                    GenericParamDefKind::Type { .. } | GenericParamDefKind::Const { .. } => {
                        tcx.mk_param_from_def(param)
                    }
                });
            tcx.explicit_item_bounds(item.def_id)
                .iter_instantiated_copied(tcx, args)
                .filter_map(|bound| trait_ref_of(tcx, bound.skip_normalization().0))
        })
        .collect()
}

fn trait_ref_of<'tcx>(
    tcx: ty::TyCtxt<'tcx>,
    clause: ty::Clause<'tcx>,
) -> Option<RustTraitRef<'tcx>> {
    let trait_clause = clause.as_trait_clause()?;
    Some(
        tcx.instantiate_bound_regions_with_erased(trait_clause)
            .trait_ref,
    )
}

/// Dictionary parameters exist for a bound that names a type or const parameter or a projection
/// anywhere, in its type or its arguments, which only the caller can prove. A concrete bound, one
/// that names no parameter but a lifetime among them, is proved where it is written and is not a
/// record the item receives.
fn dictionary_bound(trait_ref: RustTraitRef<'_>) -> bool {
    trait_ref.args.has_non_region_param() || trait_ref.args.has_aliases()
}

/// Whether `path` is of a trait a short-circuiting fold an impl writes its own of bounds its result
/// by, which the runtime's flow is: `Try`, and `Residual`, of which its default makes another.
fn folded_trait(path: &str) -> bool {
    matches!(
        path,
        "core::ops::try_trait::Try" | "core::ops::try_trait::Residual"
    )
}
