//! The sites of the proofs of an associated type's bounds in an impl, where the type is generic
//! over parameters of its own. The proofs name those parameters past the impl's, and what a site
//! demands of them no one builds the impl's record with: each use of a bound of the type hands
//! it, as a call of a trait's method hands what the method's own type parameters build
//! (`requirements.rs`). What the proofs need of the type's own parameters, and of the trait's
//! arguments with them, is the declaration's requirement, in its generics, which the record's
//! member of the bound is handed by the use and hands the site.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Const, GenericArgKind, GenericArgs, Ty, TypeFoldable};
use rydshift_ir::layout::ArgumentLayout;
use rydshift_ir::link::NeedKind;

use super::requirements::Rebasing;
use super::{Demand, LayoutNeed, Needs};
use crate::resolve::Resolver;

/// An associated type generic over parameters of its own, a bound of which an impl's proof
/// proves.
#[derive(Clone, Copy)]
pub(in crate::resolve) struct ProvedAssociated {
    /// The trait's declaration of the type.
    pub(in crate::resolve) declaration: DefId,
    /// The impl's item that gives the type its value, whose own parameters follow the impl's;
    /// none where the impl takes the trait's default, whose own parameters follow the impl's in
    /// their place (`Resolver::following`).
    pub(in crate::resolve) value: Option<DefId>,
}

/// What the uses of a bound hand a site of its proof being settled, in `owner`, the impl.
#[derive(Clone)]
pub(super) struct RequirementScope<'tcx> {
    owner: DefId,
    proved: ProvedAssociated,
    required: Vec<LayoutNeed<'tcx>>,
}

/// Restores the associated type whose bounds' proofs were being made before.
pub(in crate::resolve) struct ProvingGuard<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    previous: Option<ProvedAssociated>,
}

impl Drop for ProvingGuard<'_, '_> {
    fn drop(&mut self) {
        self.resolver.layout_demands.borrow_mut().proving = self.previous;
    }
}

/// Why a need of a site past its owner's parameters has no holder.
pub(super) enum Unheld<'tcx> {
    /// A part of it is built of the impl's parameters a use of the bound cannot name, and of
    /// the type's own, which the impl's record does not know.
    Mixed(Ty<'tcx>),
    /// The site proves no bound of an associated type.
    Unowned,
}

impl<'tcx> Resolver<'tcx> {
    /// Makes each demand of a site until the guard is dropped one of the proof of a bound of
    /// `proved`.
    pub(in crate::resolve) fn proving(&self, proved: ProvedAssociated) -> ProvingGuard<'_, 'tcx> {
        let previous = self.layout_demands.borrow_mut().proving.replace(proved);
        ProvingGuard {
            resolver: self,
            previous,
        }
    }

    /// `ty`, of `owner`'s generics with `proved`'s own parameters past them, in the generics of
    /// the type's declaration: the trait's arguments as the impl gives them, then the type's own
    /// parameters. None where it is built of a parameter of the impl's that names no trait
    /// argument.
    pub(super) fn to_declaration(
        &self,
        owner: DefId,
        proved: ProvedAssociated,
        ty: Ty<'tcx>,
    ) -> Option<Ty<'tcx>> {
        let tcx = self.tcx;
        let past = tcx.generics_of(owner).count();
        let declared = GenericArgs::identity_for_item(tcx, proved.declaration);
        let parent = tcx.generics_of(proved.declaration).parent_count;
        let implemented = tcx
            .impl_opt_trait_ref(owner)?
            .instantiate_identity()
            .skip_normalization();
        let own = self.own_past(proved, past)?;
        let mut rebasing = Rebasing::new(tcx, past);
        rebasing.extend(implemented.args.iter(), declared.iter().take(parent));
        rebasing.extend(own.into_iter(), declared.iter().skip(parent));
        let moved = ty.fold_with(&mut rebasing);
        (!rebasing.unexpressed_parent).then(|| tcx.erase_and_anonymize_regions(moved))
    }

    /// The type's own parameters as the sites of the proofs of its bounds in `owner` name them,
    /// past its `past` parameters.
    fn own_past(&self, proved: ProvedAssociated, past: usize) -> Option<Vec<ty::GenericArg<'tcx>>> {
        let tcx = self.tcx;
        if let Some(value) = proved.value {
            let parent = tcx.generics_of(value).parent_count;
            return Some(
                GenericArgs::identity_for_item(tcx, value)
                    .iter()
                    .skip(parent)
                    .collect(),
            );
        }
        let declared = GenericArgs::identity_for_item(tcx, proved.declaration);
        let parent = tcx.generics_of(proved.declaration).parent_count;
        let past = u32::try_from(past).ok()?;
        declared
            .iter()
            .skip(parent)
            .zip(0_u32..)
            .map(|(argument, place)| {
                let index = past.checked_add(place)?;
                Some(match argument.kind() {
                    GenericArgKind::Type(ty) => match ty.kind() {
                        ty::TyKind::Param(param) => Ty::new_param(tcx, index, param.name).into(),
                        _ => argument,
                    },
                    GenericArgKind::Const(constant) => match constant.kind() {
                        ty::ConstKind::Param(param) => Const::new_param(
                            tcx,
                            ty::ParamConst {
                                index,
                                name: param.name,
                            },
                        )
                        .into(),
                        _ => argument,
                    },
                    GenericArgKind::Lifetime(_) => tcx.lifetimes.re_erased.into(),
                })
            })
            .collect()
    }

    /// Where each part of `need`, which `demand` demands, is held: one built of the owner's
    /// parameters by the owner, and one built of the own parameters of the associated type a
    /// bound of which the site proves by the type's declaration, which each use of the bound
    /// hands it. A type's identity is no function of its parts' and is held whole.
    pub(super) fn split_past(
        &self,
        demand: &Demand<'tcx>,
        need: LayoutNeed<'tcx>,
    ) -> Result<Vec<(DefId, LayoutNeed<'tcx>)>, Unheld<'tcx>> {
        let owner = demand.owner;
        if !self.past_owner(owner, need.ty) {
            return Ok(self
                .needed(owner, need)
                .into_iter()
                .map(|need| (owner, need))
                .collect());
        }
        let proved = demand.associated.ok_or(Unheld::Unowned)?;
        let parts = match need.kind {
            NeedKind::Whole => vec![need],
            NeedKind::Soft | NeedKind::Hard => self.needed(owner, need),
        };
        parts
            .into_iter()
            .map(|part| {
                if !self.past_owner(owner, part.ty) {
                    return Ok((owner, part));
                }
                let moved = self
                    .to_declaration(owner, proved, part.ty)
                    .ok_or(Unheld::Mixed(part.ty))?;
                Ok((
                    proved.declaration,
                    LayoutNeed {
                        ty: moved,
                        kind: part.kind,
                    },
                ))
            })
            .collect()
    }

    /// What a site of the proof of a bound of an associated type in an impl hands for `need`,
    /// built of the type's own parameters: composed of what the impl's record and the use of the
    /// bound hand, and an identity as the use hands it whole.
    pub(super) fn handed_past(
        &self,
        demand: &Demand<'tcx>,
        need: LayoutNeed<'tcx>,
        needs: &Needs<'tcx>,
        requirements: &Needs<'tcx>,
    ) -> Option<ArgumentLayout> {
        let owner = demand.owner;
        let proved = match (self.split_past(demand, need), demand.associated) {
            (Ok(_), Some(proved)) => proved,
            (Err(Unheld::Mixed(ty)), _) => {
                self.error_in(
                    owner,
                    demand.span,
                    format!(
                        "rydshift: the impl that proves this bound of an associated type generic over parameters of its own needs the layout of `{ty}`, built of those parameters and of the impl's own, which neither the impl's record nor a use of the bound knows whole"
                    ),
                );
                return None;
            }
            (Ok(_) | Err(Unheld::Unowned), None) | (Err(Unheld::Unowned), Some(_)) => {
                self.error_in(
                    owner,
                    demand.span,
                    "rydshift: a site demands a layout of parameters past its item's, and proves no bound of an associated type; this is a bug in rydshift",
                );
                return None;
            }
        };
        let required = match self.requirements_of(proved.declaration, requirements) {
            Ok(required) => required,
            Err(written) => {
                self.error_in(
                    owner,
                    demand.span,
                    format!(
                        "rydshift: what this calls is handed whole the layout of a type with `{written}` in it, which a crate that calls it cannot rebuild to hand on"
                    ),
                );
                return None;
            }
        };
        if need.kind == NeedKind::Whole {
            let position = self
                .to_declaration(owner, proved, need.ty)
                .and_then(|moved| required.iter().position(|known| known.ty == moved));
            if position.is_none() {
                self.error_in(
                    owner,
                    demand.span,
                    "rydshift: a layout its item is not handed",
                );
            }
            return position.map(ArgumentLayout::Requirement);
        }
        self.layout_demands.borrow_mut().scope = Some(RequirementScope {
            owner,
            proved,
            required,
        });
        let handed = self.handed(owner, need, needs, demand.span);
        self.layout_demands.borrow_mut().scope = None;
        handed
    }

    /// Where the site being settled proves a bound of an associated type in `owner` and `atom` is
    /// built of the type's own parameters: the position of what the uses of the bound hand of it
    /// among the declaration's requirements, none where they hand nothing of it. None otherwise.
    pub(super) fn scoped_requirement(&self, owner: DefId, atom: Ty<'tcx>) -> Option<Option<usize>> {
        let scope = self.layout_demands.borrow().scope.clone()?;
        if scope.owner != owner || !self.past_owner(owner, atom) {
            return None;
        }
        Some(
            self.to_declaration(owner, scope.proved, atom)
                .and_then(|moved| scope.required.iter().position(|need| need.ty == moved)),
        )
    }

    /// Runs `resolving` where the types a site of `demand` names resolve: in its owner's
    /// declaration, with the own parameters of the associated type a bound of which it proves
    /// past its owner's.
    pub(super) fn resolving_demand<Resolved>(
        &self,
        demand: &Demand<'tcx>,
        resolving: impl FnOnce() -> Resolved,
    ) -> Resolved {
        match demand.associated {
            Some(ProvedAssociated {
                value: Some(value), ..
            }) => {
                let _declaration = self.declaring(value);
                resolving()
            }
            Some(ProvedAssociated {
                declaration,
                value: None,
            }) => {
                let _owner = self.declaring(demand.owner);
                let _following = self.following(declaration);
                resolving()
            }
            None => {
                let _declaration = self.declaring(demand.owner);
                resolving()
            }
        }
    }
}
