//! The item whose types are being resolved, and the item that declares each generic parameter
//! they name.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericParamDef, TypingEnv};
use rustc_span::{Span, Symbol, kw};
use rydshift_ir::generics::{GenericParamId, ParamOwner};

use super::{Resolver, item_key};

/// Restores the item that was being resolved before the one it was made for.
pub struct OwnerGuard<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    previous: Option<DefId>,
    charged: Option<DefId>,
    following: Option<DefId>,
}

impl Drop for OwnerGuard<'_, '_> {
    fn drop(&mut self) {
        self.resolver.owner.set(self.previous);
        self.resolver.charged.set(self.charged);
        self.resolver.following.set(self.following);
    }
}

impl<'tcx> Resolver<'tcx> {
    /// Resolves `owner` until the guard is dropped.
    pub fn enter(&self, owner: DefId) -> OwnerGuard<'_, 'tcx> {
        OwnerGuard {
            resolver: self,
            previous: self.owner.replace(Some(owner)),
            charged: self.charged.replace(Some(owner)),
            following: self.following.replace(None),
        }
    }

    /// Resolves the declaration of `declaring`, another item's than the one being resolved, until
    /// the guard is dropped: its types name its own parameters and hold under its own bounds,
    /// and what cannot be translated in them is still charged to the item being resolved.
    pub fn declaring(&self, declaring: DefId) -> OwnerGuard<'_, 'tcx> {
        OwnerGuard {
            resolver: self,
            previous: self.owner.replace(Some(declaring)),
            charged: self.charged.get(),
            following: self.following.replace(None),
        }
    }

    /// Resolves, in the item being resolved, types that name the own parameters of `following`
    /// past every parameter of that item's generics, each at its place among them moved there,
    /// until the guard is dropped: an impl's arguments of a trait's associated type whose
    /// default the impl takes, then the type's own parameters (`items/traits.rs`), which no one
    /// item declares.
    pub fn following(&self, following: DefId) -> OwnerGuard<'_, 'tcx> {
        OwnerGuard {
            resolver: self,
            previous: self.owner.get(),
            charged: self.charged.get(),
            following: self.following.replace(Some(following)),
        }
    }

    /// The typing environment of the item being resolved.
    pub fn typing_env(&self) -> TypingEnv<'tcx> {
        match self.owner.get() {
            Some(owner) => TypingEnv::post_analysis(self.tcx, owner),
            None => TypingEnv::fully_monomorphized(),
        }
    }

    /// `def_id`, as the IR names the item that declares a generic parameter: by its symbol where
    /// it is an item of the crate or of one it links, and by rustc's hash of its path otherwise.
    pub(in crate::resolve) fn param_owner(&self, def_id: DefId) -> ParamOwner {
        match self.symbol_of(def_id) {
            Some(symbol) => ParamOwner::Item(symbol),
            None => ParamOwner::Library(item_key(self.tcx, def_id)),
        }
    }

    /// The parameter at `index` named `name` that the types being resolved name: one of the
    /// generics of the item they are of, or of an item it is nested in. Reported as a defect, and
    /// none, where those generics have no such parameter: the types are another item's, resolved
    /// in the wrong item, and no owner for it would be exact.
    pub(in crate::resolve) fn param_id(
        &self,
        index: u32,
        name: Symbol,
        span: Span,
    ) -> Option<GenericParamId> {
        let Some((owner, definition)) = self.param_def(index, name) else {
            self.error(
                span,
                format!(
                    "rydshift: the generic parameter `{name}` at {index} is not of the item whose types are resolved; this is a bug in rydshift"
                ),
            );
            return None;
        };
        Some(GenericParamId {
            index: definition.index,
            name: name.to_string(),
            is_self: name == kw::SelfUpper,
            owner: self.param_owner(owner),
        })
    }

    /// The definition of the parameter at `index` named `name` among the generics of the item
    /// whose types are resolved, or of the item whose own parameters follow them, and the item
    /// whose own parameters hold it.
    pub(in crate::resolve) fn param_def(
        &self,
        index: u32,
        name: Symbol,
    ) -> Option<(DefId, &'tcx GenericParamDef)> {
        let position = usize::try_from(index).ok()?;
        let mut item = self.owner.get()?;
        if let Some(following) = self.following.get()
            && let Some(own) = position.checked_sub(self.tcx.generics_of(item).count())
        {
            let definition = self.tcx.generics_of(following).own_params.get(own)?;
            return (definition.name == name).then_some((following, definition));
        }
        loop {
            let generics = self.tcx.generics_of(item);
            match position.checked_sub(generics.parent_count) {
                Some(own) => {
                    let definition = generics.own_params.get(own)?;
                    return (definition.name == name).then_some((item, definition));
                }
                None => item = generics.parent?,
            }
        }
    }
}
