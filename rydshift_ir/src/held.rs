//! What a crate's session keeps of its own items once each is resolved and its bodies are written
//! out to the crate's file of bodies (`link::BodyWriter`), so that a session never holds the
//! bodies of the whole crate: each function becomes its declaration, which says where its body is
//! (`Code::Declared`), and what the passes after resolution read of the bodies is kept here. The
//! generation of the crate reads the bodies back (`link::restore_bodies`).

use std::collections::HashMap;

use crate::body::Body;
use crate::capacity::CapacityReads;
use crate::host::swift::isolation::BodyFacts;
use crate::host::web::workers::closure_captures;
use crate::item::{Code, Item};
use crate::reach::{ReachUnit, reach_units};
use crate::symbol::{SpanId, SymbolId};
use crate::types::Type;

#[derive(Default, Debug)]
pub struct HeldItems {
    /// The units of each item whose bodies were written out, by the item's symbol, as
    /// `reach_units` gave them with its bodies.
    units: HashMap<SymbolId, Vec<ReachUnit>>,
    /// What each body written out says of the main actor.
    facts: HashMap<SymbolId, BodyFacts>,
    /// The types of what each closure written in a body written out captures, by the function
    /// and the span it is written at.
    captured: HashMap<(SymbolId, SpanId), Vec<Type>>,
    /// What the bodies written out read of capacities.
    capacity: CapacityReads,
}

impl HeldItems {
    /// Writes the body of each of `item`'s functions with `write`, which gives where it is among
    /// the crate's bodies, and keeps what the passes after resolution read of them. The bodies
    /// before one `write` fails for are written out; that one and those after it stay.
    pub fn hold(
        &mut self,
        item: &mut Item,
        write: &mut dyn FnMut(&Body) -> Result<u32, String>,
    ) -> Result<(), String> {
        let functions = item.functions();
        if !functions
            .iter()
            .any(|function| matches!(function.code, Code::Body { .. }))
        {
            return Ok(());
        }
        for function in functions {
            if let Some(facts) = BodyFacts::of(function) {
                self.facts.insert(function.symbol, facts);
            }
            for (span, captured) in closure_captures(function) {
                self.captured.insert((function.symbol, span), captured);
            }
        }
        self.units.insert(item.symbol(), reach_units(item));
        self.capacity = self.capacity.with(CapacityReads::of_item(item));
        let mut failed = None;
        item.functions_mut(&mut |function| {
            if failed.is_some() {
                return;
            }
            let Code::Body { body, .. } = &function.code else {
                return;
            };
            let index = match write(body) {
                Ok(index) => index,
                Err(message) => {
                    failed = Some(message);
                    return;
                }
            };
            let declared = Code::Declared {
                params: Vec::new(),
                erased: Vec::new(),
                held: Some(index),
            };
            if let Code::Body { params, body } = std::mem::replace(&mut function.code, declared) {
                function.code = Code::Declared {
                    params,
                    erased: body.erased,
                    held: Some(index),
                };
            }
        });
        failed.map_or(Ok(()), Err)
    }

    /// The units of `item`: those its bodies gave where they were written out, of what the item
    /// still declares, and those `reach_units` gives otherwise.
    pub fn units_of(&self, item: &Item) -> Vec<ReachUnit> {
        let Some(units) = self.units.get(&item.symbol()) else {
            return reach_units(item);
        };
        let declared = item.declared_symbols();
        units
            .iter()
            .filter(|unit| declared.contains(&unit.symbol))
            .cloned()
            .collect()
    }

    /// What the body of `function`, written out, says of the main actor.
    pub fn facts(&self, function: SymbolId) -> Option<&BodyFacts> {
        self.facts.get(&function)
    }

    /// The types of what the closure written at `span` in `function`, whose body was written
    /// out, captures.
    pub fn captured(&self, function: SymbolId, span: SpanId) -> Option<Vec<Type>> {
        self.captured.get(&(function, span)).cloned()
    }

    /// What the bodies written out read of capacities.
    pub fn capacity(&self) -> CapacityReads {
        self.capacity
    }
}

#[cfg(test)]
mod tests;
