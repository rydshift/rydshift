//! What each item needs of the layouts it is handed, and what a site hands for each need.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    EarlyBinder, GenericArgsRef, Ty, TypeVisitableExt, TypingEnv, Unnormalized,
};
use rustc_span::Span;
use rydshift_ir::backend::LayoutHanding;
use rydshift_ir::layout::{ArgumentLayout, ComposedLayout};
use rydshift_ir::link::NeedKind;

use super::identities::composed_whole;
use super::{Demand, DemandKind, LayoutNeed, Needs};
use crate::resolve::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// What `owner` needs for `need`: the type itself, or, where the back end composes layouts,
    /// the atoms it is built of, each needed as `need` is. What only a hash map's growth reads is
    /// composed of atoms that may be missing, and is missing where one is.
    pub(super) fn needed(&self, owner: DefId, need: LayoutNeed<'tcx>) -> Vec<LayoutNeed<'tcx>> {
        if composed_whole(need) {
            return vec![need];
        }
        match self.reach.layouts {
            LayoutHanding::Composed => self
                .atoms(owner, need.ty)
                .into_iter()
                .map(|ty| LayoutNeed {
                    ty,
                    kind: need.kind,
                })
                .collect(),
            LayoutHanding::Whole => vec![need],
        }
    }

    /// The types a demand reads the layouts of, in the generics of its owner. Fails with a type
    /// a linked crate needs that cannot be rebuilt here.
    pub(super) fn demanded(
        &self,
        demand: &Demand<'tcx>,
        needs: &Needs<'tcx>,
        requirements: &Needs<'tcx>,
    ) -> Result<Vec<LayoutNeed<'tcx>>, String> {
        Ok(match &demand.kind {
            DemandKind::Standard(types) => types
                .iter()
                .map(|ty| LayoutNeed {
                    ty: self.settled_type(demand.owner, *ty),
                    kind: demand.need,
                })
                .collect(),
            DemandKind::Function { callee, arguments } => {
                self.instantiated(demand, self.needs_of(*callee, needs)?, arguments)
            }
            DemandKind::Impl {
                implementation,
                arguments,
            } => self.instantiated(demand, self.needs_of(*implementation, needs)?, arguments),
            DemandKind::Requirement { method, arguments } => self.instantiated(
                demand,
                self.requirements_of(*method, requirements)?,
                arguments,
            ),
            DemandKind::Member {
                implementation,
                callee,
                arguments,
                method,
                method_arguments,
            } => {
                let mut demanded =
                    self.instantiated(demand, self.needs_of(*implementation, needs)?, arguments);
                demanded.extend(self.instantiated(
                    demand,
                    self.needs_of(*callee, needs)?,
                    arguments,
                ));
                demanded.extend(self.instantiated(
                    demand,
                    self.requirements_of(*method, requirements)?,
                    method_arguments,
                ));
                demanded
            }
        })
    }

    /// `needed`, in the generics of an item, at `arguments`, in the generics of `demand`'s owner.
    pub(super) fn instantiated(
        &self,
        demand: &Demand<'tcx>,
        needed: Vec<LayoutNeed<'tcx>>,
        arguments: GenericArgsRef<'tcx>,
    ) -> Vec<LayoutNeed<'tcx>> {
        needed
            .into_iter()
            .map(|need| {
                let instantiated = EarlyBinder::bind(self.tcx, need.ty)
                    .instantiate(self.tcx, arguments)
                    .skip_normalization();
                LayoutNeed {
                    ty: self.settled_type(demand.owner, instantiated),
                    kind: need.kind,
                }
            })
            .collect()
    }

    /// What a site of the proof of an associated type's bound in an impl hands for `need`, built
    /// of the type's own parameters, which nothing hands the impl's record (`past_owner`): what
    /// only growth reads is missing, and a need that must be handed is an error.
    pub(super) fn handed_past(
        &self,
        demand: &Demand<'tcx>,
        need: LayoutNeed<'tcx>,
    ) -> Option<ArgumentLayout> {
        match need.kind {
            NeedKind::Soft => Some(ArgumentLayout::Unknown),
            NeedKind::Hard | NeedKind::Whole => {
                self.error_in(
                    demand.owner,
                    demand.span,
                    format!(
                        "rydshift: the impl that proves this bound of an associated type generic over parameters of its own needs the layout of `{}`, built of them, which nothing hands the bound's record",
                        need.ty
                    ),
                );
                None
            }
        }
    }

    /// `ty` normalized in the generics of `owner`, its lifetimes erased, so that two sites that
    /// demand one type demand one need.
    pub(super) fn settled_type(&self, owner: DefId, ty: Ty<'tcx>) -> Ty<'tcx> {
        let tcx = self.tcx;
        let erased = tcx.erase_and_anonymize_regions(ty);
        tcx.try_normalize_erasing_regions(
            TypingEnv::post_analysis(tcx, owner),
            Unnormalized::new_wip(erased),
        )
        .unwrap_or(erased)
    }

    /// What `item` needs, in its own generics: as settled so far for an item of this crate,
    /// and as its crate wrote it for a linked one.
    pub(super) fn needs_of(
        &self,
        item: DefId,
        needs: &Needs<'tcx>,
    ) -> Result<Vec<LayoutNeed<'tcx>>, String> {
        if item.is_local() {
            return Ok(needs.get(&item).cloned().unwrap_or_default());
        }
        if let Some(rebuilt) = self.rebuilt_needs.borrow().get(&item) {
            return rebuilt.clone();
        }
        let rebuilt = self
            .symbol_of(item)
            .and_then(|symbol| self.linked_needs.get(&symbol))
            .map_or_else(
                || Ok(Vec::new()),
                |written| {
                    written
                        .iter()
                        .map(|need| {
                            super::portable::rebuild(self.tcx, &need.ty).map(|ty| LayoutNeed {
                                ty,
                                kind: need.kind,
                            })
                        })
                        .collect::<Result<Vec<_>, _>>()
                },
            );
        self.rebuilt_needs
            .borrow_mut()
            .insert(item, rebuilt.clone());
        rebuilt
    }

    /// What a site in `owner` hands on for `need`: its layout where it is known, and the need of
    /// `owner` that holds it otherwise.
    pub(super) fn handed(
        &self,
        owner: DefId,
        need: LayoutNeed<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<ArgumentLayout> {
        let ty = super::super::selection::reveal_opaque(self.tcx, need.ty);
        // A coroutine becomes the target runtime's future object. Its storage layout is absent
        // where only collection growth asks, but identity and other hard uses need the concrete
        // layout the caller knows.
        if need.kind == NeedKind::Soft
            && matches!(ty.kind(), rustc_middle::ty::TyKind::Coroutine(..))
        {
            return Some(ArgumentLayout::Unknown);
        }
        if ty.has_param() {
            // A back end that composes layouts is handed atoms and composes the rest of them.
            if self.reach.layouts == LayoutHanding::Composed
                && !composed_whole(need)
                && self.atoms(owner, ty) != [ty]
            {
                let recipe = self.recipe(owner, ty, needs, span)?;
                let identity = match need.kind {
                    NeedKind::Whole => Some(self.composed_identity(owner, ty, needs, span)?),
                    NeedKind::Soft | NeedKind::Hard => None,
                };
                return Some(ArgumentLayout::Composed(Box::new(ComposedLayout {
                    recipe,
                    identity,
                })));
            }
            let position = needs
                .get(&owner)
                .and_then(|needed| needed.iter().position(|need| need.ty == ty));
            if position.is_none() {
                self.error_in(owner, span, "rydshift: a layout its item is not handed");
            }
            return position.map(ArgumentLayout::Need);
        }
        let tcx = self.tcx;
        // An opaque result at a concrete call site was revealed above. A rebuilt coroutine from
        // another crate is concrete here and is laid out in a fully monomorphized environment.
        let typing_env = match ty.kind() {
            rustc_middle::ty::TyKind::Coroutine(..) => TypingEnv::fully_monomorphized(),
            _ => TypingEnv::post_analysis(tcx, owner),
        };
        self.type_layout(owner, typing_env, ty, span)
            .map(ArgumentLayout::Known)
    }
}
