//! What each call of a trait's method hands it (`Layouts::requirements`): the layouts of the types
//! built from the method's own type parameters that its default, or a local impl's method for it,
//! needs. Only the call knows those parameters, so a call through the trait demands them as a
//! call of a generic function demands its callee's needs, and the member of a record that meets
//! the method reads them from what the call handed.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{EarlyBinder, GenericArgs, Ty};

use super::{LayoutNeed, Needs, below, mentions_below, portable};
use crate::resolve::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// The trait method `function` meets, as a default of it or an impl's method for it, and
    /// `need`, one of `function`'s built from its own type parameters, in the method's generics.
    /// None for any other need, and for one an impl's method builds from the impl's parameters as
    /// well, which the call cannot rebuild.
    pub(super) fn requirement_of(
        &self,
        function: DefId,
        need: LayoutNeed<'tcx>,
    ) -> Option<(DefId, LayoutNeed<'tcx>)> {
        let tcx = self.tcx;
        let parent = tcx.generics_of(function).parent_count;
        if below(need.ty, parent) {
            return None;
        }
        // A default is the method itself.
        if tcx.trait_of_assoc(function).is_some() {
            return Some((function, need));
        }
        // Any function but a method of an impl meets no trait's method.
        tcx.impl_of_assoc(function)?;
        let method = tcx.associated_item(function).trait_item_def_id()?;
        if !own_only(need.ty, parent) {
            return None;
        }
        // The impl's method's own parameters stand for the method's by position.
        let declared = GenericArgs::identity_for_item(tcx, method);
        let declared_parent = tcx.generics_of(method).parent_count;
        let own = GenericArgs::identity_for_item(tcx, function);
        if own.len().checked_sub(parent) != declared.len().checked_sub(declared_parent) {
            return None;
        }
        let arguments = tcx.mk_args_from_iter(
            own.iter()
                .take(parent)
                .chain(declared.iter().skip(declared_parent)),
        );
        let ty = EarlyBinder::bind(tcx, need.ty)
            .instantiate(tcx, arguments)
            .skip_normalization();
        Some((
            method,
            LayoutNeed {
                ty: tcx.erase_and_anonymize_regions(ty),
                kind: need.kind,
            },
        ))
    }

    /// What each call of each of the crate's traits' methods hands it, from what the defaults and
    /// the impls' methods need so far.
    pub(super) fn settled_requirements(&self, needs: &Needs<'tcx>) -> Needs<'tcx> {
        let mut requirements: Needs<'tcx> = Needs::default();
        for (function, needed) in needs {
            for need in needed {
                let Some((method, need)) = self.requirement_of(*function, *need) else {
                    continue;
                };
                let required = requirements.entry(method).or_default();
                match required.iter_mut().find(|known| known.ty == need.ty) {
                    Some(known) => known.kind = known.kind.max(need.kind),
                    None => required.push(need),
                }
            }
        }
        requirements
    }

    /// What each call of the trait method `method` hands it: as settled for a method of this
    /// crate, and as its crate wrote it for a linked one.
    pub(super) fn requirements_of(
        &self,
        method: DefId,
        requirements: &Needs<'tcx>,
    ) -> Result<Vec<LayoutNeed<'tcx>>, String> {
        if method.is_local() {
            return Ok(requirements.get(&method).cloned().unwrap_or_default());
        }
        if let Some(rebuilt) = self.rebuilt_requirements.borrow().get(&method) {
            return rebuilt.clone();
        }
        let rebuilt = self
            .symbol_of(method)
            .and_then(|symbol| self.linked_requirements.get(&symbol))
            .map_or_else(
                || Ok(Vec::new()),
                |written| {
                    written
                        .iter()
                        .map(|need| {
                            portable::rebuild(self.tcx, &need.ty).map(|ty| LayoutNeed {
                                ty,
                                kind: need.kind,
                            })
                        })
                        .collect::<Result<Vec<_>, _>>()
                },
            );
        self.rebuilt_requirements
            .borrow_mut()
            .insert(method, rebuilt.clone());
        rebuilt
    }
}

/// Whether every parameter `ty` is built from is one at or after `count`, an item's own.
fn own_only(ty: Ty<'_>, count: usize) -> bool {
    !mentions_below(ty, count)
}
