//! What is known of a value of a trait object, an `impl Trait` or a future, as clauses of a type
//! parameter that stands for it, and the lifetimes it may borrow for.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, Clause, IsRigid, Region, Ty, TyCtxt, TypeFoldable, TypeFolder, TypeSuperFoldable,
    TypeVisitableExt, Upcast,
};

use super::super::super::path_named;
use super::super::shapes::{future_trait, opaque_bounds};

/// Writes one type for another.
pub(super) struct Replacing<'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) from: Ty<'tcx>,
    pub(super) to: Ty<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Replacing<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if ty == self.from {
            self.to
        } else {
            ty.super_fold_with(self)
        }
    }
}

/// The traits `clauses` bound by.
pub(super) fn traits_of<'tcx>(clauses: &[Clause<'tcx>]) -> Vec<ty::PolyTraitRef<'tcx>> {
    clauses
        .iter()
        .filter_map(|clause| clause.as_trait_clause())
        .map(|predicate| predicate.map_bound(|predicate| predicate.trait_ref))
        .collect()
}

/// That `parameter` is sized.
pub(in super::super) fn sized<'tcx>(
    tcx: TyCtxt<'tcx>,
    parameter: Ty<'tcx>,
) -> Option<Clause<'tcx>> {
    let sized = tcx.lang_items().sized_trait()?;
    Some(ty::TraitRef::new(tcx, sized, [parameter]).upcast(tcx))
}

/// What the traits of `object` ask of `parameter`, which stands for it.
pub(in super::super) fn object_clauses<'tcx>(
    tcx: TyCtxt<'tcx>,
    object: Ty<'tcx>,
    parameter: Ty<'tcx>,
) -> Vec<Clause<'tcx>> {
    match object.kind() {
        ty::Dynamic(predicates, _) => predicates
            .iter()
            .map(|predicate| predicate.with_self_ty(tcx, parameter))
            .collect(),
        _ => Vec::new(),
    }
}

/// What the bounds of `opaque`, an `impl Trait`, ask of `parameter`, which stands for it: an
/// associated type they fix to another `impl Trait` is bound by that one's bounds.
pub(super) fn opaque_clauses<'tcx>(
    tcx: TyCtxt<'tcx>,
    opaque: Ty<'tcx>,
    parameter: Ty<'tcx>,
) -> Vec<Clause<'tcx>> {
    let mut clauses = Vec::new();
    let mut pending = vec![(opaque, parameter)];
    while let Some((opaque, stands)) = pending.pop() {
        for clause in opaque_bounds(tcx, opaque).unwrap_or_default() {
            let clause = clause.fold_with(&mut Replacing {
                tcx,
                from: opaque,
                to: stands,
            });
            if let Some(projection) = clause.as_projection_clause()
                && let Some(projection) = projection.no_bound_vars()
                && let Some(term) = projection.term.as_type()
                && opaque_bounds(tcx, term).is_some()
            {
                let projected = Ty::new_projection_from_args(
                    tcx,
                    IsRigid::No,
                    projection.def_id(),
                    projection.projection_term.args,
                );
                pending.push((term, projected));
                continue;
            }
            clauses.push(clause);
        }
    }
    clauses
}

/// The lifetimes `ty` names, but for `'static`.
pub(in super::super) fn regions(ty: Ty<'_>) -> Vec<Region<'_>> {
    ty.walk()
        .filter_map(|part| part.as_region())
        .filter(|region| !region.is_static() && !region.has_escaping_bound_vars())
        .collect()
}

/// The lifetimes a value of `opaque`, an `impl Trait`, may borrow for.
pub(super) fn captured<'tcx>(tcx: TyCtxt<'tcx>, opaque: Ty<'tcx>) -> Vec<Region<'tcx>> {
    let ty::Alias(_, alias) = opaque.kind() else {
        return regions(opaque);
    };
    let ty::AliasTyKind::Opaque { def_id } = alias.kind else {
        return regions(opaque);
    };
    tcx.variances_of(def_id)
        .iter()
        .zip(alias.args.iter())
        .filter(|(variance, _)| **variance != ty::Variance::Bivariant)
        .flat_map(|(_, argument)| argument.walk())
        .filter_map(|part| part.as_region())
        .filter(|region| !region.is_static())
        .collect()
}

/// What `future`, a trait object, an `impl Trait` or a parameter's type, gives.
pub(in super::super) fn future_output<'tcx>(
    tcx: TyCtxt<'tcx>,
    future: Ty<'tcx>,
) -> Option<Ty<'tcx>> {
    let clauses = match future.kind() {
        ty::Dynamic(..) => object_clauses(tcx, future, tcx.types.unit),
        _ => opaque_bounds(tcx, future)?,
    };
    let future = future_trait(tcx)?;
    clauses.iter().find_map(|clause| {
        let projection = clause.as_projection_clause()?.no_bound_vars()?;
        (projection.trait_def_id(tcx) == future)
            .then(|| projection.term.as_type())
            .flatten()
    })
}

/// What `object` is bound by past its trait: each auto trait, and the lifetime it lasts for.
pub(super) fn extras(tcx: TyCtxt<'_>, object: Ty<'_>) -> Vec<String> {
    let ty::Dynamic(predicates, region) = object.kind() else {
        return Vec::new();
    };
    predicates
        .auto_traits()
        .map(|def: DefId| path_named(tcx, def))
        .chain([region.to_string()])
        .collect()
}

/// What an object written `object` is bound by, as a bound writes it.
pub(in super::super) fn bounded(object: &str) -> Option<String> {
    object
        .strip_prefix('(')
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(object)
        .strip_prefix("dyn ")
        .map(str::to_owned)
}
