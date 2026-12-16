//! Where a bound's proof comes from: a bound of the enclosing item, or a bound declared on an
//! associated type, and the supertrait steps from that bound.

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    Clause, EarlyBinder, GenericArgs, GenericArgsRef, IsRigid, TraitRef as RustTraitRef, Ty,
    TyKind, Unnormalized,
};
use rustc_span::{Span, sym};
use rydshift_ir::Termination;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::ProofCx;
use crate::resolve::Resolver;
use crate::resolve::calls::called_kind;
use crate::resolve::items::{associated_type_id, generic_over_values};
use crate::resolve::layouts::DemandKind;
use crate::resolve::paths::{std_key, std_path};
use crate::resolve::selection::type_key;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// Whether `selected` is `Future` of what a call through an async function trait gives.
    pub(super) fn called_future_bound(&self, selected: RustTraitRef<'tcx>) -> bool {
        let lang = self.resolver.tcx.lang_items();
        let TyKind::Alias(_, alias) = selected.self_ty().kind() else {
            return false;
        };
        lang.future_trait() == Some(selected.def_id)
            && alias.kind.try_to_projection().is_some_and(|associated| {
                [lang.call_ref_future(), lang.call_once_future()].contains(&Some(associated))
            })
    }

    pub(super) fn associated_type_bound_source(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<ProofSource> {
        let tcx = self.resolver.tcx;
        let TyKind::Alias(_, alias) = selected.self_ty().kind() else {
            return None;
        };
        let associated_def = alias.kind.try_to_projection()?;
        let trait_def = tcx.trait_of_assoc(associated_def)?;
        let parent = RustTraitRef::from_assoc(tcx, trait_def, alias.args);
        let associated = associated_type_id(self.resolver, associated_def)?;
        // The bound itself is taken before one that only implies it, as a standard record holds
        // none of its supertraits, which the type's bounds hold beside it.
        let mut chosen = None;
        for (bound_index, (clause, _, _)) in self
            .associated_runtime_clauses(associated_def, alias.args)
            .into_iter()
            .enumerate()
        {
            let Some(steps) = self.supertrait_steps(clause, selected, span) else {
                continue;
            };
            if steps.is_empty() {
                chosen = Some((bound_index, steps));
                break;
            }
            chosen.get_or_insert((bound_index, steps));
        }
        let (bound_index, supertraits) = chosen?;
        // What the impl's proofs of the type's bounds need of its own parameters, the use hands
        // the record's member of the bound (`layouts/associated.rs`).
        let layouts = (self.resolver.is_user(associated_def)
            && generic_over_values(tcx, associated_def))
        .then(|| {
            self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Requirement {
                    method: associated_def,
                    arguments: alias.args,
                },
            )
        });
        Some(ProofSource::AssociatedTypeBound {
            source: Box::new(self.selected_proof(parent, span)),
            associated,
            bound_index,
            supertraits,
            own: self.associated_own_proofs(associated_def, alias.args, span),
            constants: self
                .resolver
                .own_const_arguments(associated_def, alias.args, span),
            layouts,
        })
    }

    pub(super) fn associated_runtime_clauses(
        &self,
        associated_def: DefId,
        args: GenericArgsRef<'tcx>,
    ) -> Vec<(Clause<'tcx>, RustTraitRef<'tcx>, Span)> {
        let tcx = self.resolver.tcx;
        let declared = tcx
            .explicit_item_bounds(associated_def)
            .iter_instantiated_copied(tcx, args)
            .map(|clause| clause.skip_normalization())
            .filter(|(clause, _span)| clause.as_trait_clause().is_some())
            .collect();
        // A bound by a trait with no record of its own holds those of its supertraits, as
        // `AtomicPrimitive` holds `Copy`'s, as a function's bounds do.
        self.resolver
            .with_implied_records(declared, true)
            .into_iter()
            .filter_map(|(clause, span)| {
                let trait_clause = clause.as_trait_clause()?;
                let trait_ref = tcx
                    .instantiate_bound_regions_with_erased(trait_clause)
                    .trait_ref;
                self.runtime_trait(trait_ref.def_id)
                    .then_some((clause, trait_ref, span))
            })
            .collect()
    }

    /// `trait_ref` normalized where the body is, or as it is where rustc cannot normalize it.
    pub(super) fn normalized(&self, trait_ref: RustTraitRef<'tcx>) -> RustTraitRef<'tcx> {
        self.resolver
            .tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(trait_ref))
            .unwrap_or(trait_ref)
    }

    pub(super) fn enclosing_bound_source(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<(usize, Vec<SupertraitStep>)> {
        // The bound itself is taken before one that only implies it. What rustc selected it
        // for may name it otherwise, as `<T as IntoIterator>::Item` names `<T as Iterator>::Item`
        // of an iterator: both are compared normalized where the body is.
        let selected = self.normalized(selected);
        let mut implied = None;
        for (index, clause) in self.enclosing_rust_clauses().into_iter().enumerate() {
            let Some(steps) = self.supertrait_steps(clause, selected, span) else {
                continue;
            };
            if steps.is_empty() {
                return Some((index, steps));
            }
            implied.get_or_insert((index, steps));
        }
        implied
    }

    /// The supertraits to step through, in order, to get from the bound `clause` to `selected`.
    /// `None` when the bound does not imply it.
    fn supertrait_steps(
        &self,
        clause: Clause<'tcx>,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<Vec<SupertraitStep>> {
        let root = self.normalized(
            self.resolver
                .tcx
                .instantiate_bound_regions_with_erased(clause.as_trait_clause()?)
                .trait_ref,
        );
        self.steps(self.supertrait_path(root, selected)?, span)
    }

    /// `path`, each supertrait with its place among those of its trait, as the IR steps through it.
    pub(super) fn steps(
        &self,
        path: Vec<(RustTraitRef<'tcx>, usize)>,
        span: Span,
    ) -> Option<Vec<SupertraitStep>> {
        path.into_iter()
            .map(|(step, place)| {
                Some(SupertraitStep {
                    trait_id: self.resolver.resolve_trait_ref(step, span)?.trait_id,
                    place,
                })
            })
            .collect()
    }

    /// The chain of record supertraits from `root` to `target`, without `root` itself, each with
    /// its place among the supertraits of its trait its trait before it has. A trait with no record of its own is not a step: the path names the records it holds.
    pub(super) fn supertrait_path(
        &self,
        root: RustTraitRef<'tcx>,
        target: RustTraitRef<'tcx>,
    ) -> Option<Vec<(RustTraitRef<'tcx>, usize)>> {
        let tcx = self.resolver.tcx;
        if type_key(tcx, root) == type_key(tcx, target) {
            return Some(Vec::new());
        }
        // A callable bound implies the weaker ones of the same signature, `Fn` an `FnMut` and an
        // `FnOnce`, which hold no record a step could name: the bound is the step.
        if let (Some(root_kind), Some(target_kind)) = (
            called_kind(tcx, root.def_id),
            called_kind(tcx, target.def_id),
        ) && root_kind.extends(target_kind)
            && root.args.iter().eq(target.args.iter())
        {
            return Some(vec![(target, 0)]);
        }
        let supertraits = self.record_supertraits(root);
        supertraits
            .iter()
            .enumerate()
            .find_map(|(index, supertrait)| {
                let place = supertraits
                    .iter()
                    .take(index)
                    .filter(|before| before.def_id == supertrait.def_id)
                    .count();
                let mut path = vec![(*supertrait, place)];
                path.extend(self.supertrait_path(self.normalized(*supertrait), target)?);
                Some(path)
            })
    }

    /// Supertraits whose records this trait's record holds. A supertrait that has a record is
    /// held itself; one that does not is replaced by the records it holds. `Copy`'s record does
    /// not hold `Clone`, so `Clone` is held where `Copy` is. They are those the trait declares, at
    /// `trait_ref`'s arguments, which may make two of them one.
    pub(super) fn record_supertraits(
        &self,
        trait_ref: RustTraitRef<'tcx>,
    ) -> Vec<RustTraitRef<'tcx>> {
        if self.copy_trait(trait_ref.def_id) {
            return Vec::new();
        }
        let tcx = self.resolver.tcx;
        let identity = RustTraitRef::identity(tcx, trait_ref.def_id);
        let mut held = Vec::new();
        self.collect_record_supertraits(identity, &mut Vec::new(), &mut held);
        held.into_iter()
            .map(|supertrait| {
                EarlyBinder::bind(tcx, supertrait)
                    .instantiate(tcx, trait_ref.args)
                    .skip_normalization()
            })
            .collect()
    }

    fn collect_record_supertraits(
        &self,
        trait_ref: RustTraitRef<'tcx>,
        stack: &mut Vec<DefId>,
        held: &mut Vec<RustTraitRef<'tcx>>,
    ) {
        for supertrait in self.direct_supertraits(trait_ref) {
            if self.copy_trait(supertrait.def_id) {
                if self.hold(supertrait, held) {
                    self.collect_record_supertraits(supertrait, stack, held);
                }
                continue;
            }
            if self.runtime_trait(supertrait.def_id) {
                self.hold(supertrait, held);
                continue;
            }
            if stack.contains(&supertrait.def_id) {
                continue;
            }
            stack.push(supertrait.def_id);
            self.collect_record_supertraits(supertrait, stack, held);
            let _frame = stack.pop();
        }
    }

    fn copy_trait(&self, def_id: DefId) -> bool {
        self.resolver.tcx.lang_items().copy_trait() == Some(def_id)
    }

    /// Returns whether `supertrait` was newly held.
    fn hold(&self, supertrait: RustTraitRef<'tcx>, held: &mut Vec<RustTraitRef<'tcx>>) -> bool {
        let tcx = self.resolver.tcx;
        if held
            .iter()
            .any(|existing| type_key(tcx, *existing) == type_key(tcx, supertrait))
        {
            return false;
        }
        held.push(supertrait);
        true
    }

    /// The bounds a trait declares on `Self`. A bound it declares on another type is not implied
    /// by a bound on the trait.
    fn direct_supertraits(&self, trait_ref: RustTraitRef<'tcx>) -> Vec<RustTraitRef<'tcx>> {
        let tcx = self.resolver.tcx;
        self.resolver
            .clauses(trait_ref.def_id, trait_ref.args)
            .into_iter()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .filter(|supertrait| {
                supertrait.def_id != trait_ref.def_id
                    && type_key(tcx, supertrait.self_ty()) == type_key(tcx, trait_ref.self_ty())
            })
            .collect()
    }

    fn enclosing_rust_clauses(&self) -> Vec<Clause<'tcx>> {
        let tcx = self.resolver.tcx;
        let mut owners = vec![tcx.typeck_root_def_id(self.owner)];
        while let Some(owner) = owners.last().copied() {
            let Some(parent) = tcx.generics_of(owner).parent else {
                break;
            };
            owners.push(parent);
        }
        // Each item's own clauses, outermost first, with the records they imply: the bounds of
        // the item and of the items it is in, in the order the IR declares them.
        owners
            .into_iter()
            .rev()
            .flat_map(|owner| {
                let span = tcx.def_span(owner);
                let identity = GenericArgs::identity_for_item(tcx, owner);
                let clauses = self
                    .resolver
                    .own_clauses(owner, identity)
                    .into_iter()
                    .filter(|(clause, _clause_span)| clause.as_trait_clause().is_some())
                    .map(|(clause, _clause_span)| (clause, span))
                    .collect();
                self.resolver.with_implied_records(clauses, true)
            })
            .map(|(clause, _clause_span)| clause)
            .chain(self.following.iter().copied())
            .collect()
    }
}

pub(in crate::resolve) fn trait_record_supertraits(
    resolver: &Resolver<'_>,
    def_id: LocalDefId,
) -> Vec<TraitRef> {
    let tcx = resolver.tcx;
    let identity = RustTraitRef::new(
        tcx,
        def_id.to_def_id(),
        GenericArgs::identity_for_item(tcx, def_id.to_def_id()),
    );
    let span = tcx.def_span(def_id);
    ProofCx::new(resolver, def_id.to_def_id())
        .record_supertraits(identity)
        .into_iter()
        .filter_map(|supertrait| resolver.resolve_trait_ref(supertrait, span))
        .collect()
}

pub(in crate::resolve) fn associated_item_bounds(
    resolver: &Resolver<'_>,
    associated_def: DefId,
) -> Vec<TraitRef> {
    let tcx = resolver.tcx;
    let args = GenericArgs::identity_for_item(tcx, associated_def);
    let span = tcx.def_span(associated_def);
    ProofCx::new(resolver, associated_def)
        .associated_runtime_clauses(associated_def, args)
        .into_iter()
        .filter_map(|(_, trait_ref, _)| resolver.resolve_trait_ref(trait_ref, span))
        .collect()
}

/// What the bounds of the associated type `associated_def` fix their own associated types as.
pub(in crate::resolve) fn associated_item_projections(
    resolver: &Resolver<'_>,
    associated_def: DefId,
) -> Vec<ProjectionEquality> {
    let tcx = resolver.tcx;
    let span = tcx.def_span(associated_def);
    tcx.explicit_item_bounds(associated_def)
        .iter_identity_copied()
        .map(|clause| clause.skip_normalization())
        .filter_map(|(clause, _span)| {
            let projection =
                tcx.instantiate_bound_regions_with_erased(clause.as_projection_clause()?);
            let value = projection.term.as_type()?;
            let projected = Ty::new_projection(
                tcx,
                IsRigid::No,
                projection.def_id(),
                projection.projection_term.args,
            );
            Some(ProjectionEquality {
                projection: resolver.resolve_type(projected, span),
                value: resolver.equal_value(projection.def_id(), value, span),
            })
        })
        .collect()
}

/// The bounds the trait of `impl_id` declares, proved at the impl's trait arguments. A bound on
/// the implementing type itself is not proved here.
pub(in crate::resolve) fn trait_bound_proofs(
    resolver: &Resolver<'_>,
    impl_id: LocalDefId,
) -> Vec<Option<Proof>> {
    let tcx = resolver.tcx;
    let Some(trait_ref) = tcx.impl_opt_trait_ref(impl_id) else {
        return Vec::new();
    };
    let trait_ref = trait_ref.instantiate_identity().skip_normalization();
    let span = tcx.def_span(impl_id);
    let cx = ProofCx::new(resolver, impl_id.to_def_id());
    // Every bound on `Self` a record is handed for is proved, but the trait itself, which the
    // impl is. `MetaSized`, which a parameter that may be unsized is bounded by, holds of every
    // type and has no record.
    resolver
        .declared_trait_refs(trait_ref.def_id, trait_ref.args, span)
        .into_iter()
        .map(|(bound, dictionary)| {
            (dictionary
                && StdTrait::parse(&std_path(tcx, bound.def_id)) != Some(StdTrait::MetaSized)
                && (type_key(tcx, bound.self_ty()) != type_key(tcx, trait_ref.self_ty())
                    || (cx.runtime_trait(bound.def_id) && bound.def_id != trait_ref.def_id)))
                .then(|| cx.selected_proof(bound, span))
        })
        .collect()
}

/// What `main` returns, which ends the process. `None`, with an error, for a type that ends it
/// in a way that is not generated.
pub(in crate::resolve) fn termination(resolver: &Resolver<'_>, main: DefId) -> Option<Termination> {
    let tcx = resolver.tcx;
    let output = tcx
        .instantiate_bound_regions_with_erased(
            tcx.fn_sig(main).instantiate_identity().skip_normalization(),
        )
        .output();
    termination_of(resolver, main, output)
}

fn termination_of<'tcx>(
    resolver: &Resolver<'tcx>,
    main: DefId,
    ty: Ty<'tcx>,
) -> Option<Termination> {
    let tcx = resolver.tcx;
    let span = tcx.def_span(main);
    match ty.kind() {
        TyKind::Tuple(fields) if fields.is_empty() => return Some(Termination::Unit),
        TyKind::Never => return Some(Termination::Unit),
        TyKind::Adt(adt, arguments) if tcx.is_diagnostic_item(sym::Result, adt.did()) => {
            let (Some(ok), Some(error)) = (arguments.types().next(), arguments.types().nth(1))
            else {
                resolver.error(span, "rydshift: a `Result` without both of its types");
                return None;
            };
            let ok = termination_of(resolver, main, ok)?;
            let _owner = resolver.enter(main);
            let error = ProofCx::new(resolver, main).prove(
                StdTrait::Fmt(FmtTrait::Debug),
                error,
                &[],
                span,
            );
            return Some(Termination::Result {
                ok: Box::new(ok),
                error: Box::new(error),
            });
        }
        TyKind::Adt(adt, _)
            if StdType::parse(&std_key(tcx, adt.did())) == Some(StdType::ExitCode) =>
        {
            return Some(Termination::ExitCode);
        }
        _ => {}
    }
    resolver.error(
        span,
        format!("rydshift: a `main` that returns `{ty}` is not generated"),
    );
    None
}
