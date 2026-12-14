//! The impls the island writes for a type of no slot, which the function's bounds require a trait
//! of at arguments that name a slot (`OtherImpl`).

use rustc_attr_ir::LangItem;
use rustc_data_structures::fx::FxHashMap;
use rustc_middle::ty::{self, AssocKind, Clause, ClauseKind, Ty, TyCtxt};
use rustc_type_ir::elaborate::elaborate;
use rydshift_ir::island::classification::refusals::{CannotCross, Unproxied};

use super::super::{Declared, implemented, named, names, printed};
use super::{OtherImpl, Slots};

impl<'tcx> Slots<'tcx> {
    /// Gives each slot the impls `clauses` require of types of no slot at arguments that name it,
    /// their supertraits among them, or why no impl can be written for one.
    pub(super) fn take_others(
        &mut self,
        tcx: TyCtxt<'tcx>,
        clauses: Vec<Clause<'tcx>>,
    ) -> Result<(), CannotCross> {
        let indices = self.indices();
        let elaborated: Vec<Clause<'tcx>> = elaborate(tcx, clauses).collect();
        let mut seen = Vec::new();
        for clause in &elaborated {
            let kind = clause.kind();
            let ClauseKind::Trait(predicate) = kind.skip_binder() else {
                continue;
            };
            if predicate.polarity != ty::ClausePolarity::Positive
                || names(predicate.self_ty(), &indices)
                || !names(predicate.trait_ref.args, &indices)
            {
                continue;
            }
            let trait_ref = kind.rebind(predicate.trait_ref);
            if seen.contains(&trait_ref) {
                continue;
            }
            seen.push(trait_ref);
            let Some(place) = self.implementing(tcx, predicate.trait_ref) else {
                return Err(other_bound(&self.declared, &indices, *clause));
            };
            if !implemented(tcx, predicate.def_id()).map_err(|why| self.refused(place, why))? {
                continue;
            }
            let fixed: FxHashMap<_, Ty<'tcx>> = elaborated
                .iter()
                .filter_map(|clause| clause.as_projection_clause())
                .map(|projection| projection.skip_binder())
                .filter(|projection| {
                    projection.projection_term.trait_ref(tcx) == predicate.trait_ref
                })
                .filter_map(|projection| Some((projection.def_id(), projection.term.as_type()?)))
                .collect();
            // An associated type the bounds leave free would be a slot of a type of no slot's.
            let unfixed = tcx
                .associated_items(predicate.def_id())
                .in_definition_order()
                .any(|item| {
                    matches!(item.kind, AssocKind::Type { .. }) && !fixed.contains_key(&item.def_id)
                });
            if unfixed {
                return Err(other_bound(&self.declared, &indices, *clause));
            }
            if let Some(slot) = self.slots.get_mut(place) {
                slot.others.push(OtherImpl { trait_ref, fixed });
            }
        }
        Ok(())
    }

    /// The slot whose proxy lets the island implement `trait_ref` for its `Self`, whose methods
    /// are called by that slot's implementations: under the orphan rule, the first argument that
    /// is a slot's proxy, through fundamental types, or any slot an argument names where the
    /// trait is the crate's own.
    fn implementing(&self, tcx: TyCtxt<'tcx>, trait_ref: ty::TraitRef<'tcx>) -> Option<usize> {
        let arguments: Vec<Ty<'tcx>> = trait_ref.args.types().skip(1).collect();
        let first = arguments
            .iter()
            .find_map(|argument| self.place(tcx, self.settle(tcx, fundamental(tcx, *argument))));
        first.or_else(|| {
            trait_ref
                .def_id
                .is_local()
                .then(|| {
                    arguments.iter().find_map(|argument| {
                        argument
                            .walk()
                            .filter_map(|part| part.as_type())
                            .find_map(|part| self.place(tcx, self.settle(tcx, part)))
                    })
                })
                .flatten()
        })
    }
}

/// Whether `clause` bounds a type that names no parameter of `indices`, at a trait's arguments
/// or a projection's that do.
pub(super) fn of_another<'tcx>(clause: Clause<'tcx>, indices: &[u32]) -> bool {
    match clause.kind().skip_binder() {
        ClauseKind::Trait(predicate) => {
            predicate.polarity == ty::ClausePolarity::Positive
                && !names(predicate.self_ty(), indices)
        }
        ClauseKind::Projection(predicate) => !names(predicate.projection_term.self_ty(), indices),
        _ => false,
    }
}

/// `ty` without the fundamental types around it, which the orphan rule sees through: a reference,
/// a `Box` or a `Pin`.
fn fundamental<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
    match ty.kind() {
        ty::Ref(_, held, _) => fundamental(tcx, *held),
        ty::Adt(adt, args) if adt.is_box() || tcx.is_lang_item(adt.did(), LangItem::Pin) => args
            .types()
            .next()
            .map_or(ty, |held| fundamental(tcx, held)),
        _ => ty,
    }
}

/// Why no proxy stands for the parameter `clause` names first among `indices`: it bounds a type
/// that is no slot.
pub(super) fn other_bound(declared: &Declared, indices: &[u32], clause: Clause<'_>) -> CannotCross {
    let parameter = indices
        .iter()
        .find(|index| names(clause, &[**index]))
        .copied()
        .unwrap_or_default();
    CannotCross::Unproxied {
        parameter: named(declared, parameter),
        why: Box::new(Unproxied::OtherBound {
            bound: printed(clause),
        }),
    }
}
