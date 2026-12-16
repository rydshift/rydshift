//! The instances a crate registers of generic functions, held to what has code.

use std::borrow::Cow;
use std::collections::BTreeMap;

use super::{UnitIndex, Uses, units};
use crate::host::web::workers::EnclosingInstance;
use crate::references::calls::call_symbols;
use crate::symbol::{CrateKey, SymbolId};
use crate::{Crate, Origin};

/// The units of the crate and of those it links, each indexed once something asks of it.
struct Generated<'krate> {
    krate: &'krate Crate,
    indexed: BTreeMap<CrateKey, Option<UnitIndex<'krate>>>,
}

impl Generated<'_> {
    /// Whether `symbol` has code: an item that could not be translated or that only an island
    /// runs is in no unit of its crate. A published package is taken to have what it names.
    fn has(&mut self, symbol: SymbolId) -> bool {
        let krate = self.krate;
        self.indexed
            .entry(symbol.krate)
            .or_insert_with(|| {
                if symbol.krate == krate.key {
                    return Some(UnitIndex::of(Cow::Owned(units(
                        &krate.modules,
                        &krate.held,
                        &krate.island_objects,
                    ))));
                }
                krate
                    .linked
                    .iter()
                    .find(|linked| linked.key == symbol.krate)
                    .filter(|linked| matches!(linked.origin, Origin::Dependency { .. }))
                    .map(|linked| UnitIndex::of(Cow::Borrowed(&linked.units)))
            })
            .as_ref()
            .is_none_or(|units| units.unit(symbol).is_some())
    }

    /// Keeps the instances whose call names only what has code: nothing translated makes another.
    fn retain(&mut self, instances: &mut Vec<EnclosingInstance>) {
        instances.retain(|instance| {
            let mut uses = Uses::default();
            call_symbols(&instance.enclosing, &mut uses);
            uses.0.into_iter().all(|symbol| self.has(symbol))
        });
    }
}

/// Leaves out of what `krate` registers each function that has no code, and each instance that
/// names an item that has none: a function is found to make values or closures as it resolves,
/// and may fail after that with what it uses.
pub fn retain_generated_instances(krate: &mut Crate) {
    let mut closures = std::mem::take(&mut krate.closure_instances);
    let mut values = std::mem::take(&mut krate.value_instances);
    let mut linked_closures = std::mem::take(&mut krate.linked_closure_instances);
    let mut linked_values = std::mem::take(&mut krate.linked_value_instances);
    let mut generated = Generated {
        krate,
        indexed: BTreeMap::new(),
    };
    closures.retain_mut(|closure| {
        generated.retain(&mut closure.instances);
        generated.has(closure.enclosing)
    });
    values.retain_mut(|values| {
        generated.retain(&mut values.instances);
        generated.has(values.function)
    });
    linked_closures.retain_mut(|closure| {
        generated.retain(&mut closure.instances);
        !closure.instances.is_empty()
    });
    linked_values.retain_mut(|values| {
        generated.retain(&mut values.instances);
        !values.instances.is_empty() && generated.has(values.function)
    });
    krate.closure_instances = closures;
    krate.value_instances = values;
    krate.linked_closure_instances = linked_closures;
    krate.linked_value_instances = linked_values;
}
