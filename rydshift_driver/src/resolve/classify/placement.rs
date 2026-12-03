//! Where an item stands: what its needs are charged to, the body it is written in, and what
//! reaches it.

use std::collections::BTreeSet;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rydshift_ir::island::classification::{Owner, Reach};
use rydshift_ir::symbol::SymbolId;

use super::Found;

impl Found<'_, '_> {
    /// What a need in `def` is charged to: the nearest item around it that the IR has a
    /// symbol for, which a closure, a nested constant or a foreign block has none of.
    pub(super) fn owner(&self, def: LocalDefId) -> Owner {
        let mut current = def;
        loop {
            if let Some(symbol) = self.resolver.symbol_of(current.to_def_id()) {
                return Owner::Item(symbol);
            }
            if let Some(module) = self.resolver.module_of(current) {
                return Owner::Module(module);
            }
            current = self.resolver.tcx.local_parent(current);
        }
    }

    /// Whether `implementation` is an impl of a type declared in a body. Nothing outside
    /// that body can name the type, so nothing outside it can reach a method of the impl.
    pub(super) fn is_of_a_type_in_a_body(&self, implementation: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        let implemented = tcx
            .type_of(implementation)
            .instantiate_identity()
            .skip_normalization();
        implemented
            .ty_adt_def()
            .and_then(|adt| adt.did().as_local())
            .is_some_and(|adt| tcx.def_kind(tcx.local_parent(adt)) != DefKind::Mod)
    }

    /// The item whose body `def` is written in, if it is written in one. An item declared
    /// in a module or a trait is at item level and has none, and so has a method of an impl,
    /// unless the impl is of a type that is itself declared in a body. A closure, or the
    /// body of an `async fn`, stands between an item and the function around it without
    /// being an item itself, and is passed through.
    pub(super) fn enclosing(&self, def: LocalDefId) -> Option<SymbolId> {
        let tcx = self.resolver.tcx;
        let mut current = tcx.opt_local_parent(def)?;
        loop {
            let at_item_level = match tcx.def_kind(current) {
                DefKind::Trait => true,
                DefKind::Impl { .. } => !self.is_of_a_type_in_a_body(current),
                _ => self.resolver.module_of(current).is_some(),
            };
            if at_item_level {
                return None;
            }
            if let Some(symbol) = self.resolver.symbol_of(current.to_def_id()) {
                return Some(symbol);
            }
            current = tcx.opt_local_parent(current)?;
        }
    }

    /// What reaches `def`, which `named` names. A function, a constant or a static that
    /// code outside the crate cannot name is reached only by what names it, and one it can
    /// name by that code too; a method of a trait's impl is also reached through the trait, by
    /// whatever is generic over it. A binary's `main` is reached by what runs the program.
    /// A generic method of a trait's impl for a struct or an enum is in no vtable, so generic
    /// code reaches it only where something calls it with a bound that requires the trait of
    /// the type, and that is what reaches it.
    pub(super) fn reach(&self, def: LocalDefId, mut named: BTreeSet<Owner>) -> Reach {
        let tcx = self.resolver.tcx;
        if tcx
            .entry_fn(())
            .is_some_and(|(main, _)| main == def.to_def_id())
        {
            return Reach::Everywhere;
        }
        let generic_method = self.generic_method(def);
        if let Some(bound) = generic_method {
            named.extend(self.bound.get(&bound).into_iter().flatten().copied());
        }
        let only_by_name = generic_method.is_some()
            || match tcx.def_kind(def) {
                DefKind::Fn | DefKind::Const | DefKind::Static { .. } => true,
                DefKind::AssocFn | DefKind::AssocConst => matches!(
                    tcx.def_kind(tcx.local_parent(def)),
                    DefKind::Impl { of_trait: false }
                ),
                _ => false,
            };
        if !only_by_name {
            Reach::Everywhere
        } else if tcx.effective_visibilities(()).is_reachable(def) {
            Reach::Public(named)
        } else {
            Reach::Named(named)
        }
    }

    /// Of a generic method of a trait's impl for a struct or an enum, the trait and the type.
    fn generic_method(&self, def: LocalDefId) -> Option<(DefId, DefId)> {
        let tcx = self.resolver.tcx;
        if tcx.def_kind(def) != DefKind::AssocFn
            || !tcx.generics_of(def).own_requires_monomorphization()
        {
            return None;
        }
        let implementation = tcx.local_parent(def);
        if tcx.def_kind(implementation) != (DefKind::Impl { of_trait: true }) {
            return None;
        }
        let bound = tcx.impl_opt_trait_ref(implementation)?.skip_binder().def_id;
        let adt = tcx
            .type_of(implementation)
            .instantiate_identity()
            .skip_normalization()
            .ty_adt_def()?;
        Some((bound, adt.did()))
    }
}
