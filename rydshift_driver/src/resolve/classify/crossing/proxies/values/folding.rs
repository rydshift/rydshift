//! The folders that write a family's types: each island value by its name, each slot type it
//! names as its parameter, and each associated type its bounds fix as what they fix it to.

use rustc_middle::ty::{self, Region, Ty, TyCtxt, TypeFolder, TypeSuperFoldable};
use rustc_span::Symbol;

use super::written::{lifetime_name, sibling_type, value_type};
use super::{Associated, Family, key_of, mention_name};

/// Writes each associated type of a family's island value that its bounds fix as what they fix
/// it to.
pub(super) struct Fixing<'family, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) family: &'family Family<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Fixing<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if let ty::Alias(_, alias) = ty.kind()
            && let Some(associated) = Associated::projected(self.tcx, *alias)
            && let Some(owner) = key_of(self.tcx, alias.self_ty())
            && let Some(value) = self.family.nodes.iter().find_map(|node| {
                (key_of(self.tcx, node.ty) == Some(owner))
                    .then(|| node.fixed_at(&associated))
                    .flatten()
            })
        {
            return self.fold_ty(value);
        }
        ty.super_fold_with(self)
    }
}

/// Writes each island value of a family as its name.
pub(super) struct Writing<'family, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) family: &'family Family<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Writing<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        let key = key_of(self.tcx, ty);
        if key.is_some() {
            for (place, node) in self.family.nodes.iter().enumerate() {
                if key_of(self.tcx, node.ty) == key {
                    let index = u32::MAX.saturating_sub(u32::try_from(place).unwrap_or(u32::MAX));
                    // A parameter printed as the island value's type, lifetimes and all.
                    let written = value_type(self.family, place);
                    return Ty::new_param(self.tcx, index, Symbol::intern(&written));
                }
            }
            // A sibling, or an associated type of one, is the island value of its family.
            if let Some((index, place)) = self.family.sibling_place(self.tcx, ty) {
                let at = u32::MAX
                    .saturating_sub(u32::try_from(self.family.nodes.len()).unwrap_or(u32::MAX))
                    .saturating_sub(u32::try_from(self.family.mentioned.len()).unwrap_or(u32::MAX))
                    .saturating_sub(1);
                let written = sibling_type(self.tcx, self.family, index, place);
                return Ty::new_param(self.tcx, at, Symbol::intern(&written));
            }
            // A slot's type is the family's parameter for it.
            if let Some(index) = self
                .family
                .mentioned
                .iter()
                .position(|slot| key_of(self.tcx, *slot) == key)
            {
                let at = u32::MAX
                    .saturating_sub(u32::try_from(self.family.nodes.len()).unwrap_or(u32::MAX))
                    .saturating_sub(u32::try_from(index).unwrap_or(u32::MAX))
                    .saturating_sub(1);
                return Ty::new_param(self.tcx, at, Symbol::intern(&mention_name(index)));
            }
            // An associated type a bound fixes is what it fixes it to.
            if let ty::Alias(_, alias) = ty.kind()
                && let Some(associated) = Associated::projected(self.tcx, *alias)
            {
                let owner = alias.self_ty();
                for node in &self.family.nodes {
                    if key_of(self.tcx, node.ty) == key_of(self.tcx, owner)
                        && let Some(value) = node.fixed_at(&associated)
                    {
                        return self.fold_ty(value);
                    }
                }
            }
        }
        ty.super_fold_with(self)
    }

    fn fold_region(&mut self, region: Region<'tcx>) -> Region<'tcx> {
        match self
            .family
            .lifetimes
            .iter()
            .position(|known| *known == region)
        {
            Some(index) => Region::new_early_param(
                self.tcx,
                ty::EarlyParamRegion {
                    index: u32::MAX.saturating_sub(u32::try_from(index).unwrap_or(u32::MAX)),
                    name: Symbol::intern(&lifetime_name(index)),
                },
            ),
            None => region,
        }
    }
}
