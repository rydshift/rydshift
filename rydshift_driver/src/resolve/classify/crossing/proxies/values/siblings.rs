//! The method's other own type parameters a family's bounds name, each an island value of its
//! own family (`docs/whitepaper/generic-islands.md`).

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Clause, Ty, TyCtxt};
use rydshift_ir::island::classification::refusals::UnproxiedMethod;

use super::super::printed;
use super::{Family, family_within, key_of};

/// Another of the method's own type parameters a family's bounds name.
#[derive(Clone)]
pub(in crate::resolve) struct Sibling<'tcx> {
    /// The parameter as the method names it.
    pub(in crate::resolve) ty: Ty<'tcx>,
    pub(in crate::resolve) family: Family<'tcx>,
    /// Where each of its family's lifetimes is among those of the family that names it.
    pub(in crate::resolve) lifetimes: Vec<usize>,
    /// Where each slot type its family names is among those of the family that names it.
    pub(in crate::resolve) mentioned: Vec<usize>,
    /// Where each of its family's siblings is among those of the family that names it.
    pub(in crate::resolve) siblings: Vec<usize>,
}

/// What the name of each type parameter of a family's tables that stands for a sibling's
/// island type starts with.
const SIBLING_PREFIX: &str = "__RydshiftSibling";

/// The name of the tables' type parameter for the sibling at `index`.
pub(in crate::resolve) fn sibling_name(index: usize) -> String {
    format!("{SIBLING_PREFIX}{index}")
}

/// Where `item` is in `list`, as `same` tells it, pushed at the end where it is not.
fn index_of<T>(list: &mut Vec<T>, item: T, same: impl Fn(&T) -> bool) -> usize {
    if let Some(index) = list.iter().position(same) {
        return index;
    }
    list.push(item);
    list.len().saturating_sub(1)
}

impl<'tcx> Family<'tcx> {
    /// The family of each of `own`, and of theirs in turn, each lifetime and slot type of
    /// theirs taken into this family's. A sibling whose family names this one, or one of
    /// `within`, is refused, as no table of either can be made before the other's.
    pub(super) fn siblings_of(
        &mut self,
        tcx: TyCtxt<'tcx>,
        method: DefId,
        clauses: &[Clause<'tcx>],
        home: &[Clause<'tcx>],
        own: &[Ty<'tcx>],
        within: &[Ty<'tcx>],
    ) -> Result<(), UnproxiedMethod> {
        if own.is_empty() {
            return Ok(());
        }
        let root = self.nodes.first().map_or(tcx.types.unit, |node| node.ty);
        let mut enclosing = within.to_vec();
        enclosing.push(root);
        let mut found: Vec<(Ty<'tcx>, Family<'tcx>)> = Vec::new();
        let mut pending: Vec<Ty<'tcx>> = own.iter().rev().copied().collect();
        while let Some(ty) = pending.pop() {
            if found.iter().any(|(known, _)| *known == ty) {
                continue;
            }
            if enclosing.contains(&ty) {
                return Err(UnproxiedMethod::Mentions {
                    parameter: self.parameter.clone(),
                    bound: format!("{}, whose bounds name it in turn", printed(ty)),
                });
            }
            let family = family_within(tcx, method, ty, clauses, home, &enclosing)?;
            pending.extend(family.siblings.iter().rev().map(|sibling| sibling.ty));
            found.push((ty, family));
        }
        // Each lifetime and slot type of a sibling's is one of this family's, where it was not.
        let mut maps = Vec::new();
        for (_, family) in &found {
            let lifetimes: Vec<usize> = family
                .lifetimes
                .iter()
                .map(|region| index_of(&mut self.lifetimes, *region, |known| known == region))
                .collect();
            let mentioned: Vec<usize> = family
                .mentioned
                .iter()
                .map(|slot| {
                    index_of(&mut self.mentioned, *slot, |known| {
                        key_of(tcx, *known) == key_of(tcx, *slot)
                    })
                })
                .collect();
            maps.push((lifetimes, mentioned));
        }
        let siblings = found
            .iter()
            .zip(maps)
            .map(|((ty, family), (lifetimes, mentioned))| {
                // Every sibling of a sibling was found in turn.
                let siblings = family
                    .siblings
                    .iter()
                    .map(|sibling| found.iter().position(|(known, _)| *known == sibling.ty))
                    .collect::<Option<Vec<usize>>>()
                    .ok_or_else(|| UnproxiedMethod::Mentions {
                        parameter: self.parameter.clone(),
                        bound: format!(
                            "{}, whose siblings rydshift lost; this is a bug in rydshift",
                            printed(*ty)
                        ),
                    })?;
                Ok(Sibling {
                    ty: *ty,
                    family: family.clone(),
                    lifetimes,
                    mentioned,
                    siblings,
                })
            })
            .collect::<Result<Vec<_>, UnproxiedMethod>>()?;
        self.siblings = siblings;
        Ok(())
    }

    /// The sibling `ty` is, or an associated type of, and the place of that island value in the
    /// sibling's family.
    pub(in crate::resolve) fn sibling_place(
        &self,
        tcx: TyCtxt<'tcx>,
        ty: Ty<'tcx>,
    ) -> Option<(usize, usize)> {
        self.siblings
            .iter()
            .enumerate()
            .find_map(|(index, sibling)| sibling.family.place(tcx, ty).map(|place| (index, place)))
    }

    /// The sibling whose family holds the island value called `name`, and its place there.
    pub(in crate::resolve) fn sibling_named(&self, name: &str) -> Option<(usize, usize)> {
        self.siblings
            .iter()
            .enumerate()
            .find_map(|(index, sibling)| {
                sibling
                    .family
                    .nodes
                    .iter()
                    .position(|node| node.name == name)
                    .map(|place| (index, place))
            })
    }
}
