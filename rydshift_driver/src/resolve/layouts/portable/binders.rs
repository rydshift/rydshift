//! Lifetimes and higher-ranked binders in types written for another rustc session.

use rustc_middle::ty::{self, TyCtxt};
use rustc_span::Symbol;
use rydshift_ir::link::{PortableBoundRegionKind, PortableRegion};

use super::item_key;
use super::rebuilt::item_of;

pub(super) fn portable_bound_regions<'tcx>(
    tcx: TyCtxt<'tcx>,
    variables: impl IntoIterator<Item = ty::BoundVariableKind<'tcx>>,
) -> Vec<PortableBoundRegionKind> {
    variables
        .into_iter()
        .filter_map(|variable| match variable {
            ty::BoundVariableKind::Region(kind) => Some(portable_bound_region_kind(tcx, kind)),
            ty::BoundVariableKind::Ty(_) | ty::BoundVariableKind::Const => None,
        })
        .collect()
}

pub(super) fn rebuild_bound_regions<'tcx>(
    tcx: TyCtxt<'tcx>,
    written: &[PortableBoundRegionKind],
) -> Result<Vec<ty::BoundVariableKind<'tcx>>, String> {
    written
        .iter()
        .map(|kind| rebuild_bound_region_kind(tcx, kind).map(ty::BoundVariableKind::Region))
        .collect()
}

pub(super) fn portable_region(tcx: TyCtxt<'_>, region: ty::Region<'_>) -> PortableRegion {
    match region.kind() {
        ty::ReErased => PortableRegion::Erased,
        ty::ReStatic => PortableRegion::Static,
        ty::ReBound(ty::BoundVarIndexKind::Bound(debruijn), bound) => PortableRegion::Bound {
            debruijn: debruijn.as_u32(),
            variable: bound.var.as_u32(),
            kind: portable_bound_region_kind(tcx, bound.kind),
        },
        ty::ReEarlyParam(_)
        | ty::ReBound(ty::BoundVarIndexKind::Canonical, _)
        | ty::ReLateParam(_)
        | ty::ReVar(_)
        | ty::RePlaceholder(_)
        | ty::ReError(_) => PortableRegion::Unportable(region.to_string()),
    }
}

pub(super) fn portable_bound_region_kind(
    tcx: TyCtxt<'_>,
    kind: ty::BoundRegionKind,
) -> PortableBoundRegionKind {
    match kind {
        ty::BoundRegionKind::Anon => PortableBoundRegionKind::Anon,
        ty::BoundRegionKind::NamedForPrinting(name) => {
            PortableBoundRegionKind::NamedForPrinting(name.to_string())
        }
        ty::BoundRegionKind::Named(def_id) => PortableBoundRegionKind::Named(item_key(tcx, def_id)),
        ty::BoundRegionKind::ClosureEnv => PortableBoundRegionKind::ClosureEnv,
    }
}

pub(super) fn rebuild_region<'tcx>(
    tcx: TyCtxt<'tcx>,
    written: &PortableRegion,
) -> Result<ty::Region<'tcx>, String> {
    match written {
        PortableRegion::Erased => Ok(tcx.lifetimes.re_erased),
        PortableRegion::Static => Ok(tcx.lifetimes.re_static),
        PortableRegion::Bound {
            debruijn,
            variable,
            kind,
        } => Ok(ty::Region::new_bound(
            tcx,
            ty::DebruijnIndex::from_u32(*debruijn),
            ty::BoundRegion {
                var: ty::BoundVar::from_u32(*variable),
                kind: rebuild_bound_region_kind(tcx, kind)?,
            },
        )),
        PortableRegion::Unportable(written) => Err(written.clone()),
    }
}

pub(super) fn rebuild_bound_region_kind<'tcx>(
    tcx: TyCtxt<'tcx>,
    written: &PortableBoundRegionKind,
) -> Result<ty::BoundRegionKind<'tcx>, String> {
    Ok(match written {
        PortableBoundRegionKind::Anon => ty::BoundRegionKind::Anon,
        PortableBoundRegionKind::NamedForPrinting(name) => {
            ty::BoundRegionKind::NamedForPrinting(Symbol::intern(name))
        }
        PortableBoundRegionKind::Named(item) => ty::BoundRegionKind::Named(item_of(tcx, *item)?),
        PortableBoundRegionKind::ClosureEnv => ty::BoundRegionKind::ClosureEnv,
    })
}
