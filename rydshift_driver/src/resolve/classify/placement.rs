//! Where an item stands: what its needs are charged to, the body it is written in, and what
//! reaches it.

use std::collections::BTreeSet;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_span::sym;
use rydshift_ir::island::classification::{Owner, Reach};
use rydshift_ir::symbol::SymbolId;

use super::Found;

impl Found<'_, '_> {
    /// What a need in `def` is charged to: the nearest item around it that the IR has a
    /// symbol for, which a closure, a nested constant or a foreign block has none of.
    pub(super) fn owner(&self, def: LocalDefId) -> Owner {
        let mut current = def;
        loop {
            // The body an adapted function has in the crate is its island function's.
            if let Some(symbol) = self
                .resolver
                .original_of(current)
                .or_else(|| self.resolver.symbol_of(current.to_def_id()))
            {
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
            if let Some(symbol) = self
                .resolver
                .original_of(current)
                .or_else(|| self.resolver.symbol_of(current.to_def_id()))
            {
                return Some(symbol);
            }
            current = tcx.opt_local_parent(current)?;
        }
    }

    /// What reaches `def`, which `named` names. A function, a constant or a static that
    /// code outside the crate cannot name is reached only by what names it, and one it can
    /// name by that code too. A method of a trait's impl is reached as well through the trait,
    /// by generic code, but only where something calls that code with a bound that requires
    /// the trait of the impl's type, or makes a trait object of the trait of a value of the
    /// type, or where such a bound requires it in turn (`implied`): those reach it too. A
    /// destructor is reached wherever a value is dropped, and a binary's `main` by what runs the
    /// program. What only a derive can name is reached by nothing (`only_derived`).
    pub(super) fn reach(&self, def: LocalDefId, mut named: BTreeSet<Owner>) -> Reach {
        let tcx = self.resolver.tcx;
        if self.only_derived(def) {
            return Reach::Named(BTreeSet::new());
        }
        if tcx
            .entry_fn(())
            .is_some_and(|(main, _)| main == def.to_def_id())
        {
            return Reach::Everywhere;
        }
        let only_by_name = match tcx.def_kind(def) {
            DefKind::Fn | DefKind::Const | DefKind::Static { .. } => true,
            DefKind::AssocFn => match self.implemented(def) {
                Some(Implemented::Destructor) => false,
                Some(Implemented::Trait(bound)) => {
                    let implementation = tcx.local_parent(def).to_def_id();
                    named.extend(self.required.answered_by(tcx, implementation, bound));
                    true
                }
                None => {
                    named.extend(self.implementors(def));
                    true
                }
            },
            DefKind::AssocConst => matches!(
                tcx.def_kind(tcx.local_parent(def)),
                DefKind::Impl { of_trait: false }
            ),
            _ => false,
        };
        if !only_by_name {
            Reach::Everywhere
        } else if self.outside(def) {
            Reach::Public(named)
        } else {
            Reach::Named(named)
        }
    }

    /// Whether `def` is a method of an impl of `Eq` that only `#[derive(Eq)]` writes: one unstable
    /// under a feature the crate does not enable, which only checks the type's fields and which
    /// nothing calls, as `assert_fields_are_eq`.
    fn only_derived(&self, def: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        if tcx.def_kind(def) != DefKind::AssocFn {
            return false;
        }
        let Some(declared) = tcx.associated_item(def).trait_item_def_id() else {
            return false;
        };
        tcx.trait_of_assoc(declared)
            .is_some_and(|declaring| tcx.is_diagnostic_item(sym::Eq, declaring))
            && tcx.lookup_stability(declared).is_some_and(|stability| {
                stability.is_unstable() && !self.resolver.enables(stability.feature)
            })
    }

    /// Whether code outside the crate can reach `def`: an item it can name, or a method of an
    /// impl of a trait it can name for a type it can name, which rustc's visibilities leave
    /// out.
    fn outside(&self, def: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        let visibilities = tcx.effective_visibilities(());
        let implementation = tcx.local_parent(def);
        if tcx.def_kind(implementation) != (DefKind::Impl { of_trait: true }) {
            return visibilities.is_reachable(def);
        }
        let named = |item: DefId| {
            item.as_local()
                .is_none_or(|local| visibilities.is_reachable(local))
        };
        let bound = tcx
            .impl_opt_trait_ref(implementation)
            .is_some_and(|bound| named(bound.skip_binder().def_id));
        bound
            && tcx
                .type_of(implementation)
                .instantiate_identity()
                .skip_normalization()
                .walk()
                .filter_map(|part| part.as_type())
                .filter_map(|part| part.ty_adt_def())
                .all(|adt| named(adt.did()))
    }

    /// Of a method of a trait's impl, the trait. `None` for a method of a type's own impl.
    /// The methods of the crate's impls that implement `def`, a method a trait declares: an impl
    /// translated code reaches declares it among the trait's requirements, which it implements.
    fn implementors(&self, def: LocalDefId) -> Vec<Owner> {
        let tcx = self.resolver.tcx;
        let declaring = tcx.local_parent(def);
        if tcx.def_kind(declaring) != DefKind::Trait {
            return Vec::new();
        }
        tcx.local_trait_impls(declaring)
            .iter()
            .filter_map(|implementation| {
                tcx.impl_item_implementor_ids(implementation.to_def_id())
                    .get(&def.to_def_id())
                    .copied()
            })
            .filter_map(|implementor| self.resolver.symbol_of(implementor))
            .map(Owner::Item)
            .collect()
    }

    fn implemented(&self, def: LocalDefId) -> Option<Implemented> {
        let tcx = self.resolver.tcx;
        let implementation = tcx.local_parent(def);
        if tcx.def_kind(implementation) != (DefKind::Impl { of_trait: true }) {
            return None;
        }
        let bound = tcx.impl_opt_trait_ref(implementation)?.skip_binder().def_id;
        if tcx.lang_items().drop_trait() == Some(bound) {
            return Some(Implemented::Destructor);
        }
        Some(Implemented::Trait(bound))
    }
}

/// What a method of a trait's impl implements.
enum Implemented {
    Destructor,
    Trait(DefId),
}
