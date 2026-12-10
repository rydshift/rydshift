//! What each impl's method meets of the codecs a call of its trait's method hands, and the codecs
//! each item is handed, as the codecs settle them.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, Ty};
use rydshift_ir::link::NeedKind;

use super::codecs::{CodecNeeds, add_need};
use super::{LayoutNeed, below};
use crate::resolve::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// Each method of this crate's impls of traits, with the method of a crate's trait it meets,
    /// where it meets one: a standard trait's method is called by the runtime, which hands none.
    pub(super) fn local_meets(&self) -> Vec<(DefId, Option<DefId>)> {
        let tcx = self.tcx;
        tcx.hir_crate_items(())
            .definitions()
            .filter(|local| tcx.def_kind(*local) == DefKind::AssocFn)
            .filter_map(|local| {
                let function = local.to_def_id();
                let implementation = tcx.impl_of_assoc(function)?;
                matches!(
                    tcx.def_kind(implementation),
                    DefKind::Impl { of_trait: true }
                )
                .then(|| (function, self.met_method(function)))
            })
            .collect()
    }

    /// Adds to what each call of a trait's method hands it the codecs its default and the impls'
    /// methods need of what its own type parameters build, to what an impl's record is built with
    /// those its methods need of what the impl's type parameters build, and to what each impl's
    /// method is handed what any call hands: whether anything was added.
    pub(super) fn required_codecs(
        &self,
        needs: &mut CodecNeeds<'tcx>,
        meets: &[(DefId, Option<DefId>)],
    ) -> bool {
        let tcx = self.tcx;
        let mut changed = false;
        let known: Vec<(DefId, Vec<Ty<'tcx>>)> = needs
            .iter()
            .map(|(owner, owned)| (*owner, owned.clone()))
            .collect();
        for (owner, owned) in known {
            if let Some(implementation) = self.trait_impl_of(owner) {
                let parent = tcx.generics_of(owner).parent_count;
                for need in owned.iter().filter(|need| below(**need, parent)) {
                    changed |= add_need(needs, implementation, *need);
                }
            }
            let Some(method) = self.met_method(owner) else {
                continue;
            };
            for need in owned {
                let Some((required_of, required)) = self.requirement_of(
                    owner,
                    LayoutNeed {
                        ty: need,
                        kind: NeedKind::Hard,
                    },
                ) else {
                    continue;
                };
                if required_of == method {
                    changed |= add_need(needs, method, required.ty);
                }
            }
        }
        for (function, method) in meets {
            let required = method
                .and_then(|method| needs.get(&method).cloned())
                .unwrap_or_default();
            for need in required {
                changed |= add_need(needs, *function, self.met_codec(*function, need));
            }
        }
        changed
    }

    /// The impl of a trait `function` is a method of, where it is one.
    pub(super) fn trait_impl_of(&self, function: DefId) -> Option<DefId> {
        let tcx = self.tcx;
        let implementation = tcx.impl_of_assoc(function)?;
        matches!(
            tcx.def_kind(implementation),
            DefKind::Impl { of_trait: true }
        )
        .then_some(implementation)
    }

    /// The method of a trait of a crate that `function` meets: itself where it is a trait's
    /// method or default, the method an impl's method is for otherwise.
    pub(super) fn met_method(&self, function: DefId) -> Option<DefId> {
        let tcx = self.tcx;
        let method = if tcx.trait_of_assoc(function).is_some() {
            function
        } else {
            tcx.impl_of_assoc(function)?;
            tcx.associated_item(function).trait_item_def_id()?
        };
        // A standard trait's method is met as a crate's is: a call of the program's hands an
        // impl's own the codecs it needs where it is one of `hands_codecs`, and the runtime's
        // own calls hand none, which the impl's method holds handles in place of.
        Some(method)
    }

    /// `need`, written in the generics of the trait's method `function` meets, in `function`'s:
    /// the trait's arguments as the impl gives them, then its own parameters.
    pub(super) fn met_codec(&self, function: DefId, need: Ty<'tcx>) -> Ty<'tcx> {
        let tcx = self.tcx;
        let Some(trait_ref) = tcx
            .impl_of_assoc(function)
            .and_then(|implementation| tcx.impl_opt_trait_ref(implementation))
        else {
            return need;
        };
        let parent = tcx.generics_of(function).parent_count;
        let arguments = tcx.mk_args_from_iter(
            trait_ref
                .instantiate_identity()
                .skip_normalization()
                .args
                .iter()
                .chain(
                    GenericArgs::identity_for_item(tcx, function)
                        .iter()
                        .skip(parent),
                ),
        );
        self.codec_at(need, arguments, function)
    }

    /// Whether `owner`, a method of a trait or of an impl of one, needs a codec nothing can hand
    /// it: one of what its own type parameters build where a standard trait's method is called
    /// by the runtime, or one built of the parameters of both its impl and its own.
    pub(super) fn unhanded_codecs(&self, owner: DefId, types: &[Ty<'tcx>]) -> bool {
        let tcx = self.tcx;
        let implementation = self.trait_impl_of(owner);
        if tcx.trait_of_assoc(owner).is_none() && implementation.is_none() {
            return false;
        }
        // A default of a trait of a crate is the method itself: each call of it hands the codecs
        // of what the trait's arguments build, as of what its own type parameters build.
        if self.met_method(owner) == Some(owner) {
            return false;
        }
        let parent = tcx.generics_of(owner).parent_count;
        let method = self.met_method(owner);
        types.iter().any(|need| {
            if implementation.is_some() && below(*need, parent) {
                return false;
            }
            let Some(method) = method else {
                return true;
            };
            self.requirement_of(
                owner,
                LayoutNeed {
                    ty: *need,
                    kind: NeedKind::Hard,
                },
            )
            .is_none_or(|(required_of, _)| required_of != method)
        })
    }

    /// What `item` is handed the codecs of, in its own generics: as settled so far for an item
    /// of this crate, and as its crate wrote it for a linked one, or what of that cannot be
    /// rebuilt here.
    pub(super) fn codec_needs_of(
        &self,
        item: DefId,
        needs: &CodecNeeds<'tcx>,
    ) -> Result<Vec<Ty<'tcx>>, String> {
        // A standard method an impl of the crate meets is required what that impl needs.
        if item.is_local() || needs.contains_key(&item) {
            return Ok(needs.get(&item).cloned().unwrap_or_default());
        }
        if let Some(cached) = self.caches.rebuilt_codec_needs.borrow().get(&item) {
            return cached.clone();
        }
        let extras = match self.symbol_of(item) {
            Some(symbol) => self.linked_extras(symbol)?,
            None => None,
        };
        let rebuilt = match extras {
            None => Ok(Vec::new()),
            Some(written) => written
                .codec_needs
                .iter()
                .map(|ty| super::portable::rebuilt::rebuild(self.tcx, ty))
                .collect(),
        };
        self.caches
            .rebuilt_codec_needs
            .borrow_mut()
            .insert(item, rebuilt.clone());
        rebuilt
    }
}
