//! The sites of the proofs of an associated type's bounds in an impl, where the type is generic
//! over parameters of its own. The proofs name those parameters past the impl's, and what a site
//! demands of them no one builds the impl's record with: each use of a bound of the type hands
//! it, as a call of a trait's method hands what the method's own type parameters build
//! (`requirements.rs`). What the proofs need of the type's own parameters, and of the trait's
//! arguments with them, is the declaration's requirement, in its generics, which the record's
//! member of the bound is handed by the use and hands the site.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, Const, GenericArg, GenericArgKind, GenericArgs, Ty, TyCtxt, TypeFoldable,
};
use rustc_span::Span;
use rydshift_ir::layout::{ArgumentLayout, ComposedIdentity, Layouts};
use rydshift_ir::link::NeedKind;

use super::requirements::Rebasing;
use super::{Demand, LayoutNeed, Needs};
use crate::resolve::Resolver;

/// An associated type generic over parameters of its own, a bound of which an impl's proof
/// proves.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

/// The parameters `ty` is built of, which key its instances in the program's table: a const
/// parameter as `[(); N]`, a type whose identity is a function of `N`.
pub(super) fn keyed_parameters<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Vec<Ty<'tcx>> {
    let mut parameters = Vec::new();
    for part in ty.walk() {
        let parameter = match part.kind() {
            GenericArgKind::Type(ty) if matches!(ty.kind(), ty::TyKind::Param(_)) => ty,
            GenericArgKind::Const(constant)
                if matches!(constant.kind(), ty::ConstKind::Param(_)) =>
            {
                Ty::new_array_with_const_len(tcx, tcx.types.unit, constant)
            }
            GenericArgKind::Type(_) | GenericArgKind::Const(_) | GenericArgKind::Lifetime(_) => {
                continue;
            }
        };
        if !parameters.contains(&parameter) {
            parameters.push(parameter);
        }
    }
    parameters
}

/// Whether `ty` holds a projection of a type that holds a projection, as
/// `<<T as Trait>::Next as Trait>::Next`. An impl whose bound's proof builds its own record at a
/// projection of its parameter needs one deeper each time, so the program's table holds these.
pub(super) fn projects_projection(ty: Ty<'_>) -> bool {
    let projection = |part: Ty<'_>| matches!(part.kind(), ty::TyKind::Alias(_, alias) if matches!(alias.kind, ty::AliasTyKind::Projection { .. }));
    ty.walk().filter_map(GenericArg::as_type).any(|part| {
        let ty::TyKind::Alias(_, alias) = part.kind() else {
            return false;
        };
        projection(part)
            && alias
                .args
                .iter()
                .flat_map(GenericArg::walk)
                .filter_map(GenericArg::as_type)
                .any(projection)
    })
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

    /// The associated type whose bounds' proofs each demand made now is of.
    pub(in crate::resolve) fn proved_associated(&self) -> Option<ProvedAssociated> {
        self.layout_demands.borrow().proving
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
    /// hands it. One neither holds is looked up in the program's table by the identities of its
    /// parameters, which each holds of its own. A type's identity is no function of its parts'
    /// and is held whole. None where the site proves no bound of an associated type.
    pub(super) fn split_past(
        &self,
        demand: &Demand<'tcx>,
        need: LayoutNeed<'tcx>,
    ) -> Option<Vec<(DefId, LayoutNeed<'tcx>)>> {
        let owner = demand.owner;
        if !self.past_owner(owner, need.ty) {
            return Some(
                self.needed(owner, need)
                    .into_iter()
                    .map(|need| (owner, need))
                    .collect(),
            );
        }
        let proved = demand.associated?;
        let parts = match need.kind {
            NeedKind::Whole => vec![need],
            NeedKind::Soft | NeedKind::Hard => self.needed(owner, need),
        };
        let mut held = Vec::new();
        for part in parts {
            if !self.past_owner(owner, part.ty) {
                held.push((owner, part));
                continue;
            }
            if let Some(moved) = self.required_past(owner, proved, part.ty) {
                held.push((
                    proved.declaration,
                    LayoutNeed {
                        ty: moved,
                        kind: part.kind,
                    },
                ));
                continue;
            }
            for parameter in keyed_parameters(self.tcx, part.ty) {
                let holder = if self.past_owner(owner, parameter) {
                    (
                        proved.declaration,
                        self.to_declaration(owner, proved, parameter)?,
                    )
                } else {
                    (owner, parameter)
                };
                held.push((
                    holder.0,
                    LayoutNeed {
                        ty: holder.1,
                        kind: NeedKind::Whole,
                    },
                ));
            }
        }
        Some(held)
    }

    /// `ty`, built of `proved`'s own parameters, in the generics of its declaration, where a use
    /// of the bound hands it: a declaration of the crate's requires it of each use, and another
    /// crate's where its crate settled it. None where it is built of an impl parameter no trait
    /// argument names, or another crate's declaration requires it of no use.
    pub(super) fn required_past(
        &self,
        owner: DefId,
        proved: ProvedAssociated,
        ty: Ty<'tcx>,
    ) -> Option<Ty<'tcx>> {
        let moved = self.to_declaration(owner, proved, ty)?;
        if proved.declaration.is_local() {
            return Some(moved);
        }
        self.requirements_of(proved.declaration, &Needs::default())
            .ok()?
            .iter()
            .any(|need| need.ty == moved)
            .then_some(moved)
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
        let (Some(_), Some(proved)) = (self.split_past(demand, need), demand.associated) else {
            self.error_in(
                owner,
                demand.span,
                "rydshift: a site demands a layout of parameters past its item's, and proves no bound of an associated type; this is a bug in rydshift",
            );
            return None;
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
        let scope = RequirementScope {
            owner,
            proved,
            required,
        };
        if need.kind == NeedKind::Whole {
            return self.past_atom(&scope, need.ty, needs, demand.span);
        }
        self.layout_demands.borrow_mut().scope = Some(scope);
        let handed = self.handed(owner, need, needs, demand.span);
        self.layout_demands.borrow_mut().scope = None;
        handed
    }

    /// What a site in `scope` hands for `atom`, built of its associated type's own parameters:
    /// what the uses of the bound hand of it, or its layout in the program's table, by the
    /// identities of its parameters, which the impl's record and the use each hand of their own.
    fn past_atom(
        &self,
        scope: &RequirementScope<'tcx>,
        atom: Ty<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<ArgumentLayout> {
        let owner = scope.owner;
        let required = |ty: Ty<'tcx>| scope.required.iter().position(|need| need.ty == ty);
        if let Some(position) = self
            .required_past(owner, scope.proved, atom)
            .and_then(required)
        {
            return Some(ArgumentLayout::Requirement(position));
        }
        let parameters = keyed_parameters(self.tcx, atom);
        let Some(layouts) = self.keyed_layouts(scope, &parameters, needs) else {
            self.error_in(owner, span, "rydshift: a layout its item is not handed");
            return None;
        };
        let template = self.owned_template(
            (owner, Some(scope.proved.declaration)),
            atom,
            parameters,
            true,
            false,
        );
        Some(ArgumentLayout::Tabled(Box::new(ComposedIdentity {
            template,
            atoms: layouts,
        })))
    }

    /// Where the site being settled proves a bound of an associated type in `owner` and `atom` is
    /// built of the type's own parameters, what it hands for `atom` (`past_atom`). None otherwise.
    pub(super) fn scoped_atom(
        &self,
        owner: DefId,
        atom: Ty<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<Option<ArgumentLayout>> {
        let scope = self.layout_demands.borrow().scope.clone()?;
        if scope.owner != owner || !self.past_owner(owner, atom) {
            return None;
        }
        Some(self.past_atom(&scope, atom, needs, span))
    }

    /// Adds to the codecs the record of `owner`, an impl, looks up in the program's table the
    /// codec of `atom`, which a site of the proof of a bound of `proved` hands: built of the
    /// type's own parameters and of the impl's, or of the type's own that another crate's
    /// declaration requires of no use, keyed by the identities of its parameters, which the
    /// record and the use each hand of their own.
    pub(super) fn tabled_past_codec(
        &self,
        (owner, proved): (DefId, ProvedAssociated),
        atom: Ty<'tcx>,
        (needs, requirements): (&Needs<'tcx>, &Needs<'tcx>),
        layouts: &mut Layouts,
    ) {
        let span = self.tcx.def_span(owner);
        let Some(symbol) = self.symbol_of(owner) else {
            return;
        };
        let required = self
            .requirements_of(proved.declaration, requirements)
            .unwrap_or_default();
        let scope = RequirementScope {
            owner,
            proved,
            required,
        };
        let parameters = keyed_parameters(self.tcx, atom);
        let Some(keyed) = self.keyed_layouts(&scope, &parameters, needs) else {
            self.error_in(owner, span, "rydshift: a layout its item is not handed");
            return;
        };
        let template = self.owned_template(
            (owner, Some(proved.declaration)),
            atom,
            parameters,
            false,
            true,
        );
        let resolved = self.resolving_in(owner, Some(proved), || self.resolve_type(atom, span));
        layouts.tabled_codecs.entry(symbol).or_default().push((
            resolved,
            ComposedIdentity {
                template,
                atoms: keyed,
            },
        ));
    }

    /// What a site in `scope` hands of each of `parameters`, which key a type in the program's
    /// table: what the impl's record holds of the impl's, and what the use of the bound hands of
    /// the type's own.
    fn keyed_layouts(
        &self,
        scope: &RequirementScope<'tcx>,
        parameters: &[Ty<'tcx>],
        needs: &Needs<'tcx>,
    ) -> Option<Vec<ArgumentLayout>> {
        let owner = scope.owner;
        parameters
            .iter()
            .map(|parameter| {
                if self.past_owner(owner, *parameter) {
                    let moved = self.to_declaration(owner, scope.proved, *parameter)?;
                    scope
                        .required
                        .iter()
                        .position(|need| need.ty == moved)
                        .map(ArgumentLayout::Requirement)
                } else {
                    needs
                        .get(&owner)
                        .and_then(|needed| needed.iter().position(|need| need.ty == *parameter))
                        .map(ArgumentLayout::Need)
                }
            })
            .collect()
    }

    /// Runs `resolving` where the types a site of `demand` names resolve: in its owner's
    /// declaration, with the own parameters of the associated type a bound of which it proves
    /// past its owner's.
    pub(super) fn resolving_demand<Resolved>(
        &self,
        demand: &Demand<'tcx>,
        resolving: impl FnOnce() -> Resolved,
    ) -> Resolved {
        self.resolving_in(demand.owner, demand.associated, resolving)
    }

    /// Runs `resolving` where the types `owner` names resolve, with the own parameters of
    /// `associated`, a bound of which it proves, past its own.
    pub(super) fn resolving_in<Resolved>(
        &self,
        owner: DefId,
        associated: Option<ProvedAssociated>,
        resolving: impl FnOnce() -> Resolved,
    ) -> Resolved {
        match associated {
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
                let _owner = self.declaring(owner);
                let _following = self.following(declaration);
                resolving()
            }
            None => {
                let _declaration = self.declaring(owner);
                resolving()
            }
        }
    }
}
