//! What of the program's a collection keeps that crosses between the crate and its island: how
//! its keys hash and compare, how its elements order, and what builds a map's hashers. The side
//! that reads one makes it with those, as the program makes its own.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, Ty, TyKind, TypingEnv, Unnormalized};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::Resolver;
use super::paths::std_path;

/// The proofs gathered so far, and the types and the impls they were gathered of.
#[derive(Default)]
pub(super) struct IslandProofs<'tcx> {
    pub(super) proofs: Vec<Proof>,
    walked: Vec<Ty<'tcx>>,
    proved: Vec<(StdTrait, Ty<'tcx>)>,
}

impl<'tcx> Resolver<'tcx> {
    /// Gathers what the collections in what `function`, which the island runs, takes and gives
    /// keep, and in what the program's values it is generic over take and give.
    pub(super) fn gather_island_proofs(&self, function: DefId) {
        let tcx = self.tcx;
        let span = tcx.def_span(function);
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(function)
                .instantiate_identity()
                .skip_normalization(),
        );
        for ty in signature.inputs_and_output {
            self.gather_proofs_of(function, ty, span);
        }
        let predicates = tcx.clauses_of(function).instantiate_identity(tcx);
        for clause in predicates.clauses {
            let clause = clause.skip_normalization();
            match clause.kind().skip_binder() {
                ty::ClauseKind::Trait(bound) => {
                    for ty in bound.trait_ref.args.types().skip(1) {
                        self.gather_proofs_of(function, ty, span);
                    }
                    self.gather_methods(function, bound.trait_ref.def_id, bound.trait_ref.args);
                }
                ty::ClauseKind::Projection(equality) => {
                    if let Some(ty) = equality.term.as_type() {
                        self.gather_proofs_of(function, ty, span);
                    }
                }
                _ => {}
            }
        }
    }

    /// As `gather_island_proofs`, of what each method of the program's trait `bound` takes and
    /// gives, at `arguments`.
    fn gather_methods(&self, function: DefId, bound: DefId, arguments: GenericArgsRef<'tcx>) {
        if !self.is_user(bound) {
            return;
        }
        let tcx = self.tcx;
        for method in tcx.associated_items(bound).in_definition_order() {
            if !matches!(method.kind, ty::AssocKind::Fn { .. })
                || tcx
                    .generics_of(method.def_id)
                    .own_params
                    .iter()
                    .any(|parameter| !matches!(parameter.kind, ty::GenericParamDefKind::Lifetime))
            {
                continue;
            }
            let identity = ty::GenericArgs::identity_for_item(tcx, method.def_id);
            let arguments = identity.rebase_onto(tcx, bound, arguments);
            let signature = tcx.instantiate_bound_regions_with_erased(
                tcx.fn_sig(method.def_id)
                    .instantiate(tcx, arguments)
                    .skip_normalization(),
            );
            for ty in signature.inputs_and_output {
                self.gather_proofs_of(function, ty, tcx.def_span(method.def_id));
            }
        }
    }

    /// Gathers what the collections in `ty` keep, where `owner` sees it.
    pub(super) fn gather_proofs_of(&self, owner: DefId, ty: Ty<'tcx>, span: Span) {
        let tcx = self.tcx;
        let typing_env = TypingEnv::post_analysis(tcx, owner);
        let ty = tcx.erase_and_anonymize_regions(ty);
        let ty = tcx
            .try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(ty))
            .unwrap_or(ty);
        {
            let mut gathered = self.island_proofs.borrow_mut();
            if gathered.walked.contains(&ty) {
                return;
            }
            gathered.walked.push(ty);
        }
        match ty.kind() {
            TyKind::Adt(adt, arguments) => {
                let Some(standard) = StdType::parse(&std_path(tcx, adt.did())) else {
                    if self.is_user(adt.did()) && !self.stays_in_island(adt.did()) {
                        for field in adt.all_fields() {
                            let field = field.ty(tcx, arguments).skip_normalization();
                            self.gather_proofs_of(owner, field, span);
                        }
                    }
                    return;
                };
                let held: Vec<Ty<'tcx>> = arguments.types().collect();
                let keep = |trait_id: StdTrait, index: usize| {
                    if let Some(ty) = held.get(index) {
                        self.keep_island_proof(owner, trait_id, *ty, span);
                    }
                };
                match standard {
                    StdType::HashMap | StdType::HashSet => {
                        keep(StdTrait::Hash, 0);
                        keep(StdTrait::PartialEq, 0);
                        let state = if standard == StdType::HashMap { 2 } else { 1 };
                        keep(StdTrait::BuildHasher, state);
                    }
                    StdType::BTreeMap | StdType::BTreeSet => keep(StdTrait::Ord, 0),
                    StdType::BinaryHeap => keep(StdTrait::PartialOrd, 0),
                    _ => {}
                }
                for ty in held {
                    self.gather_proofs_of(owner, ty, span);
                }
            }
            _ => {
                for part in ty.walk().skip(1).filter_map(|part| part.as_type()) {
                    self.gather_proofs_of(owner, part, span);
                }
            }
        }
    }

    /// Keeps the proof that `ty` implements `trait_id`, once. A collection whose keys have no such
    /// impl holds none.
    fn keep_island_proof(&self, owner: DefId, trait_id: StdTrait, ty: Ty<'tcx>, span: Span) {
        {
            let mut gathered = self.island_proofs.borrow_mut();
            if gathered.proved.contains(&(trait_id, ty)) {
                return;
            }
            gathered.proved.push((trait_id, ty));
        }
        // Rust hashes and orders no key where the collection is made, as where it is built.
        let outer = self.constructing.replace(true);
        let proof = self.try_prove_in(owner, trait_id, ty, span);
        self.constructing.set(outer);
        self.island_proofs.borrow_mut().proofs.extend(proof);
    }
}
