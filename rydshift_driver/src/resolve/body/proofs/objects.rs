//! The trait objects of the crate's traits a body's values hold, or a method of a trait of the
//! crate's takes or gives at a proof's types, with the proofs of the bounds the methods of their
//! traits declare of their own at each object. A back end that hands an object to code holding
//! its trait's parameters otherwise calls the original's methods with them, which nothing at that
//! site proves, as nothing there calls the method; one that meets a bound by forwarding each
//! method to the impl crosses the objects the methods take and give by the proof's.

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, GenericArgs, GenericArgsRef, GenericParamDefKind, TraitRef as RustTraitRef, Ty, TyKind,
    TypeVisitableExt, Unnormalized,
};
use rustc_span::Span;
use rustc_type_ir::elaborate::supertraits;
use rustc_type_ir::fold_regions;
use rustc_type_ir::{BoundVarIndexKind, RegionKind};
use rydshift_ir::body::{MethodProofs, ObjectProofs};
use rydshift_ir::call::Proof;
use rydshift_ir::types::Type;

use super::super::BodyResolver;
use super::ProofCx;
use super::entry::Declared;
use super::members::MEMBER_DEPTH;
use crate::resolve::selection::reveal_opaque;

/// How many types the walk from a body's values visits at most: a type that names a larger one
/// of itself in a field reaches no end.
const VISITED: usize = 4096;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The objects this body's values hold, those its closures' do among them, each once.
    pub(in crate::resolve) fn object_proofs(&self) -> Vec<ObjectProofs> {
        let pending: Vec<(Ty<'tcx>, Span)> = self
            .thir
            .exprs
            .iter()
            .map(|expr| (expr.ty, expr.span))
            .collect();
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .reached_objects(pending, self.objects.clone())
    }
}

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The objects of the crate's traits what each method of the trait of `selected`, where it
    /// is one of the crate's, and of its supertraits of the crate's takes and gives at
    /// `selected`'s types reaches, each once.
    pub(super) fn requirement_objects(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Vec<ObjectProofs> {
        let tcx = self.resolver.tcx;
        let depth = self.members.get();
        if !self.resolver.is_user(selected.def_id) || depth >= MEMBER_DEPTH {
            return Vec::new();
        }
        self.members.set(depth.saturating_add(1));
        let mut pending = Vec::new();
        for (method, arguments) in self.trait_methods(selected, false) {
            let signature = tcx.instantiate_bound_regions_with_erased(
                tcx.fn_sig(method)
                    .instantiate(tcx, arguments)
                    .skip_normalization(),
            );
            pending.extend(signature.inputs_and_output.iter().map(|ty| (ty, span)));
        }
        let objects = self.reached_objects(pending, Vec::new());
        self.members.set(depth);
        objects
    }

    /// `known` and the objects of the crate's traits each of `pending` reaches, through the
    /// fields of the crate's types and what the methods of each object take and give, each once.
    fn reached_objects(
        &self,
        mut pending: Vec<(Ty<'tcx>, Span)>,
        known: Vec<ObjectProofs>,
    ) -> Vec<ObjectProofs> {
        let tcx = self.resolver.tcx;
        let mut raw_visited: FxHashSet<Ty<'tcx>> = FxHashSet::default();
        let mut visited: FxHashSet<Ty<'tcx>> = FxHashSet::default();
        let mut walked: FxHashSet<Ty<'tcx>> = FxHashSet::default();
        let mut objects = known;
        while let Some((ty, span)) = pending.pop() {
            if !raw_visited.insert(ty) {
                continue;
            }
            let ty = tcx.erase_and_anonymize_regions(reveal_opaque(
                tcx,
                tcx.try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
                    .unwrap_or(ty),
            ));
            if visited.len() >= VISITED || !visited.insert(ty) {
                continue;
            }
            for part in ty.walk() {
                let Some(part) = part.as_type() else {
                    continue;
                };
                // A part under a higher-ranked binder, as the object in `for<'a> fn(&'a dyn T)`,
                // names that binder's lifetimes escaping; a method's proofs ask nothing of them.
                let part = if part.has_escaping_bound_vars() {
                    fold_regions(tcx, part, |region, binder| match region.kind() {
                        RegionKind::ReBound(BoundVarIndexKind::Bound(debruijn), _)
                            if debruijn >= binder =>
                        {
                            tcx.lifetimes.re_erased
                        }
                        _ => region,
                    })
                } else {
                    part
                };
                match part.kind() {
                    TyKind::Dynamic(predicates, ..) => {
                        let Some(principal) = predicates.principal() else {
                            continue;
                        };
                        if !walked.insert(part) {
                            continue;
                        }
                        if !self.resolver.is_user(principal.def_id()) {
                            continue;
                        }
                        let own = tcx
                            .instantiate_bound_regions_with_erased(principal)
                            .with_self_ty(tcx, part);
                        let methods = self.object_methods(own, span, &mut pending);
                        let Type::TraitObject(object) = self.ty(part, span) else {
                            continue;
                        };
                        if !methods.is_empty() && !objects.iter().any(|held| held.object == *object)
                        {
                            objects.push(ObjectProofs {
                                object: *object,
                                methods,
                            });
                        }
                    }
                    TyKind::Adt(adt, arguments) if self.resolver.is_user(adt.did()) => {
                        for field in adt.all_fields() {
                            pending.push((field.ty(tcx, arguments).skip_normalization(), span));
                        }
                    }
                    _ => {}
                }
            }
        }
        objects
    }

    /// Each method of the trait of `bound` and of its supertraits of the crate's generic over
    /// lifetimes alone, with the arguments `bound` instantiates it at; of those in a vtable alone
    /// where `vtable`.
    fn trait_methods(
        &self,
        bound: RustTraitRef<'tcx>,
        vtable: bool,
    ) -> Vec<(DefId, GenericArgsRef<'tcx>)> {
        let tcx = self.resolver.tcx;
        let mut methods = Vec::new();
        for trait_ref in supertraits(tcx, ty::Binder::dummy(bound)) {
            let trait_ref = tcx.instantiate_bound_regions_with_erased(trait_ref);
            if !self.resolver.is_user(trait_ref.def_id) {
                continue;
            }
            for associated in tcx.associated_items(trait_ref.def_id).in_definition_order() {
                let method = associated.def_id;
                // A method set aside for `Self: Sized` is in no vtable, and one generic over
                // types names them in what it takes and gives.
                if !matches!(tcx.def_kind(method), DefKind::AssocFn)
                    || (vtable && tcx.generics_require_sized_self(method))
                    || tcx
                        .generics_of(method)
                        .own_params
                        .iter()
                        .any(|param| !matches!(param.kind, GenericParamDefKind::Lifetime))
                {
                    continue;
                }
                let arguments = GenericArgs::for_item(tcx, method, |param, _| {
                    usize::try_from(param.index)
                        .ok()
                        .and_then(|index| trait_ref.args.get(index).copied())
                        .unwrap_or_else(|| tcx.lifetimes.re_erased.into())
                });
                methods.push((method, arguments));
            }
        }
        methods
    }

    /// The proofs of the bounds of their own of the methods of `own`, an object's impl of its
    /// trait, and of its supertraits of the crate's; what each method takes and gives goes to
    /// `pending`, as an object it names is crossed with the one it is a method of.
    fn object_methods(
        &self,
        own: RustTraitRef<'tcx>,
        span: Span,
        pending: &mut Vec<(Ty<'tcx>, Span)>,
    ) -> Vec<MethodProofs> {
        let tcx = self.resolver.tcx;
        let mut methods = Vec::new();
        for (method, arguments) in self.trait_methods(own, true) {
            let signature = tcx.instantiate_bound_regions_with_erased(
                tcx.fn_sig(method)
                    .instantiate(tcx, arguments)
                    .skip_normalization(),
            );
            pending.extend(signature.inputs_and_output.iter().map(|ty| (ty, span)));
            let clauses = self.resolver.own_clauses(method, arguments);
            if clauses.is_empty() {
                continue;
            }
            let Some(symbol) = self.resolver.symbol_of(method) else {
                continue;
            };
            let held = clauses
                .iter()
                .all(|(clause, _)| self.resolver.holds(self.typing_env, *clause));
            methods.push(MethodProofs {
                method: symbol,
                proofs: held.then(|| self.own_proofs(method, arguments, span)),
            });
        }
        methods
    }

    /// The proofs of the bounds `method` declares of its own, at `arguments`.
    fn own_proofs(&self, method: DefId, arguments: GenericArgsRef<'tcx>, span: Span) -> Vec<Proof> {
        let identity = GenericArgs::identity_for_item(self.resolver.tcx, method);
        self.asking(|| {
            self.declared_proofs(
                self.resolver
                    .own_elaborated_trait_refs(method, arguments, span),
                Declared {
                    trait_refs: self
                        .resolver
                        .own_elaborated_trait_refs(method, identity, span),
                    by: method,
                },
                span,
            )
        })
    }
}
