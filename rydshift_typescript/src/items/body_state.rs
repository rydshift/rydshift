//! The state a body is compiled in: the item it is of, its names and its decisions.

use std::collections::HashMap;

use rydshift_ir::body::Body;
use rydshift_ir::places::formatted_elements;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::translation::Bounds;

use super::super::TsCodegen;
use crate::decisions::Decided;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// Starts the code of `body`, a function's or a constant's: none of the locals, flags and
    /// dictionaries of the last body it compiled.
    pub(crate) fn start_body(&self, body: &'ir Body) {
        *self.locals.borrow_mut() = HashMap::new();
        self.drop_flags.borrow_mut().clear();
        self.part_flags.borrow_mut().clear();
        self.matched_alternatives.borrow_mut().clear();
        self.proof_dictionaries.borrow_mut().clear();
        self.body.set(Some(body));
        self.unread.replace(formatted_elements(body));
        self.start_addressed_locals();
        self.start_place_addresses(body);
    }

    /// Starts a function's names from the module's, with no locals bound.
    pub(super) fn start_function_names(&self) {
        let mut scope = self
            .naming
            .scopes
            .get(&self.module.id)
            .map(|parent| crate::names::NameScope::child(std::rc::Rc::clone(parent)))
            .unwrap_or_default();
        // What the module imports is bound for the whole module from the first function that
        // names it, so no later function may bind its name to something else.
        for local in self
            .imports
            .borrow()
            .values()
            .chain(self.type_imports.borrow().values())
            .chain(self.record_imports.borrow().values())
            .chain(self.lambda_imports.borrow().values())
            .chain(self.island_local.borrow().as_ref())
            .chain(self.linked_islands.borrow().values())
        {
            scope.reserve(local);
        }
        *self.names.borrow_mut() = scope;
    }

    /// Generates `body` as the code of `item`, whose translation decides what it does.
    pub(crate) fn within_item<T>(&self, item: SymbolId, body: impl FnOnce() -> T) -> T {
        let outer = self.item.replace(Some(item));
        let generated = body();
        self.item.set(outer);
        generated
    }

    /// What the item being generated is translated with.
    pub(crate) fn decided(&self) -> Decided {
        self.decisions.at(self.item.get())
    }

    /// Whether the item being generated indexes and unwraps on its author's word.
    pub(crate) fn unchecked(&self) -> bool {
        self.decided().bounds == Bounds::Unchecked
    }
}
