//! What the crate is analysed with: the code of island values written into it, its bodies written
//! out as each item is resolved, and the features it enables itself.

use std::collections::BTreeSet;

use rydshift_ir::island::shim::values::Families;
use rydshift_ir::symbol::SymbolId;

use super::Resolver;

impl Resolver<'_> {
    /// The crate is analysed with `injected`, the code of island values.
    pub fn analysed_with(&self, injected: Families) {
        let mut values = self.island_values.borrow_mut();
        values.injected = injected.code.into_keys().collect();
        values.injected_features = injected.features;
        values.adapting.analysed = injected.adapters;
    }

    /// Each item's bodies are written out with `bodies` once it is resolved.
    pub fn writing_bodies(&self, bodies: rydshift_ir::link::BodyWriter) {
        self.bodies.replace(Some(bodies));
    }

    /// Writes out the bodies of `item`, resolved, where the crate's are written out, and keeps
    /// what the passes after resolution read of them.
    pub(in crate::resolve) fn hold(&self, item: &mut rydshift_ir::item::Item) {
        let mut bodies = self.bodies.borrow_mut();
        let Some(writer) = bodies.as_mut() else {
            return;
        };
        let held = self
            .held
            .borrow_mut()
            .hold(item, &mut |body| writer.write(body));
        if let Err(message) = held {
            self.error_unplaced(format!(
                "rydshift: cannot write out the bodies of the crate: {message}"
            ));
        }
    }

    /// Whether the crate enables the unstable feature `feature` itself, not for the code of
    /// island values the driver writes into it.
    pub(in crate::resolve) fn enables(&self, feature: rustc_span::Symbol) -> bool {
        self.tcx.features().enabled(feature)
            && !self
                .island_values
                .borrow()
                .injected_features
                .contains(feature.as_str())
    }

    /// Whether the crate was analysed with the program's code of every family of island values a
    /// generic function among `exported` found, and with what its adapters stand on.
    pub fn settled_island_values(&self, exported: &BTreeSet<SymbolId>) -> bool {
        self.island_values.borrow().settled(exported)
    }

    /// What the crate is analysed again with.
    pub fn analysed_next(&self, exported: &BTreeSet<SymbolId>) -> Families {
        self.island_values.borrow().analysed_next(self, exported)
    }
}
