//! Which methods of a slot's trait its proxy leaves to the trait's default rather than forwards.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::DefId;
use rustc_middle::ty;
use rustc_middle::ty::TyCtxt;
use rustc_middle::ty::fast_reject::DeepRejectCtxt;

use super::super::super::super::super::selection::holds;
use super::super::super::Crosser;
use super::super::slots::Slots;
use super::super::{idle, names, names_unstable, unbuildable_answer};
use super::{Numbered, method_args};
use crate::resolve::classify::bounds::only_an_island_meets;
use crate::resolve::paths::in_standard_library;

impl<'tcx> Crosser<'_, 'tcx> {
    /// Whether the proxy leaves the method `def` of `trait_ref` to the trait's default. One whose
    /// own bounds do not hold for the slot is called by no one, the function included, nor is one
    /// whose bound asks a slot's proxy for a trait it does not implement, nor one whose bound
    /// equates an associated type the slot fixes to what it cannot be. One whose bound asks a
    /// type of none of its own parameters for a trait at them is left to the default too, as is
    /// one whose bound pins one of its own parameters to a part of what a slot fixes. A provided
    /// one whose output is a type of the trait's crate, holding the slot, that code outside that
    /// crate cannot build, as `Iterator::map` gives a `Map<Self, F>` only `core` makes, has no
    /// override that returns, so the default is what returns. So is one that is unstable, or
    /// names what is (`names_unstable`, `docs/whitepaper/generic-islands.md`). A bound that only an
    /// island's impl meets is one no translated code has: where no impl of the program's overrides
    /// the method, the default, run in the island, is what Rust runs. So is one that takes a
    /// `fmt::Arguments`, which holds the caller's formatting and never crosses.
    pub(super) fn left_to_default(
        &self,
        def: DefId,
        trait_ref: ty::TraitRef<'tcx>,
        slots: &Slots<'tcx>,
    ) -> bool {
        let tcx = self.tcx();
        if !tcx.defaultness(def).has_value() {
            return false;
        }
        // The default the island runs is the one it calls: the program took it for its type.
        if slots.is_of(def) {
            return true;
        }
        if idle(tcx, def) || names_unstable(tcx, def, |feature| self.resolver.enables(feature)) {
            return true;
        }
        if takes_arguments(tcx, def) && !overridden(tcx, trait_ref.def_id, def) {
            return true;
        }
        let (args, _) = method_args(tcx, def, trait_ref, Numbered::Proxy);
        // A bound that names a parameter of the method's own is its caller's to meet, which an
        // island value meets; any other is the slot's.
        let own: Vec<u32> = args
            .types()
            .skip(trait_ref.args.len())
            .filter_map(|ty| match ty.kind() {
                ty::Param(parameter) => Some(parameter.index),
                _ => None,
            })
            .collect();
        let typing_env = slots.typing_env(tcx);
        let clauses: Vec<ty::Clause<'tcx>> = tcx
            .clauses_of(def)
            .instantiate_own(tcx, args)
            .map(|(clause, _)| slots.settle(tcx, clause.skip_normalization()))
            .collect();
        let unmet = clauses
            .iter()
            .filter(|clause| !names(**clause, &own))
            .any(|clause| !holds(tcx, typing_env, *clause));
        // A slot's proxy implements its traits and no other, whatever the caller's arguments. A
        // bound that asks a type of no parameter of the method's own for a trait at those
        // parameters (`Self::Item: PartialEq<J::Item>`) has no forwarding: the program can
        // implement no trait for a slot's type at an island value (the orphan rule), and the
        // island cannot show that the island value's type is the one the bound is met at.
        let unproxied = clauses
            .iter()
            .filter_map(|clause| clause.as_trait_clause())
            .any(|predicate| {
                let self_ty = predicate.self_ty().skip_binder();
                let sizing = [LangItem::Sized, LangItem::MetaSized, LangItem::PointeeSized]
                    .into_iter()
                    .any(|item| tcx.is_lang_item(predicate.def_id(), item));
                if sizing || names(self_ty, &own) {
                    return false;
                }
                let lacking = slots
                    .place(tcx, self_ty)
                    .and_then(|place| slots.slots.get(place))
                    .is_some_and(|slot| {
                        !slot
                            .traits
                            .iter()
                            .any(|known| known.def_id() == predicate.def_id())
                    });
                lacking || names(predicate.skip_binder().trait_ref.args, &own)
            });
        // A bound that equates an associated type the slot fixes to what no arguments of the
        // caller's can make it, as `unzip`'s `Item = (A, B)` of an iterator of numbers, holds at
        // none of them. The function's own parameters are what its body says they are: an item
        // `T` is no pair there.
        let impossible = clauses
            .iter()
            .filter_map(|clause| clause.as_projection_clause())
            .any(|projection| {
                let projection = projection.skip_binder();
                let (Some(alias), Some(term)) = (
                    projection
                        .projection_term
                        .to_term(tcx, ty::IsRigid::No)
                        .as_type(),
                    projection.term.as_type(),
                ) else {
                    return false;
                };
                let settled = slots.settle(tcx, alias);
                let fixed = tcx
                    .try_normalize_erasing_regions(typing_env, ty::Unnormalized::new_wip(settled))
                    .unwrap_or(settled);
                !DeepRejectCtxt::relate_rigid_infer(tcx).types_may_unify(fixed, term)
            });
        // A parameter of the method's own that an equality pins to a part of what a slot fixes,
        // as `unzip`'s `A` is the first of an iterator's pairs, is that type, which no island
        // value stands for, and the island cannot show the parameter is that type to a bound.
        let pinned = clauses
            .iter()
            .filter_map(|clause| clause.as_projection_clause())
            .any(|projection| {
                let projection = projection.skip_binder();
                !names(projection.projection_term.self_ty(), &own)
                    && projection
                        .term
                        .as_type()
                        .is_some_and(|term| names(term, &own))
            });
        let met_in_island = clauses
            .iter()
            .filter(|clause| !names(**clause, &own))
            .filter_map(|clause| clause.as_trait_clause())
            .any(|bound| {
                let bound = tcx.instantiate_bound_regions_with_erased(bound).trait_ref;
                only_an_island_meets(self.resolver, typing_env, bound)
            })
            && !overridden(tcx, trait_ref.def_id, def);
        if unmet || unproxied || impossible || pinned || met_in_island {
            return true;
        }
        let output = tcx
            .fn_sig(def)
            .instantiate(tcx, args)
            .skip_normalization()
            .skip_binder()
            .output();
        unbuildable_answer(tcx, trait_ref.def_id, output, trait_ref.self_ty())
    }
}

/// Whether the method `def` takes a `fmt::Arguments`.
fn takes_arguments(tcx: TyCtxt<'_>, def: DefId) -> bool {
    tcx.fn_sig(def)
        .skip_binder()
        .skip_binder()
        .inputs()
        .iter()
        .any(|input| match input.kind() {
            ty::Adt(adt, _) => tcx.is_lang_item(adt.did(), LangItem::FormatArguments),
            _ => false,
        })
}

/// Whether an impl of `declaring` outside the standard library, whose own overrides compute what
/// the defaults do, overrides its method `def`.
fn overridden(tcx: TyCtxt<'_>, declaring: DefId, def: DefId) -> bool {
    tcx.all_impls(declaring)
        .filter(|implementation| !in_standard_library(tcx, implementation.krate))
        .any(|implementation| {
            tcx.associated_item_def_ids(implementation)
                .iter()
                .any(|item| tcx.associated_item(*item).trait_item_def_id() == Some(def))
        })
}
