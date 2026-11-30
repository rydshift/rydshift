//! Where generated code runs. A declaration of what `rydshift_ir`'s `host/swift/isolation` puts on
//! the main actor is marked so, a witness's conformances with it, and everything else runs on any
//! thread, which a thread's closure calls.

use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SymbolId;

use super::Placed;
use crate::SwiftCodegen;
use crate::swift::Declaration;

/// `declaration`, of the main actor's.
fn on_main_actor(declaration: Declaration) -> Declaration {
    Declaration::MainActor(Box::new(declaration))
}

impl<'ir> SwiftCodegen<'ir> {
    /// `declaration`, of the function, method or constant `symbol`, of the main actor's where the
    /// item runs there.
    pub(crate) fn isolated(&self, symbol: SymbolId, declaration: Declaration) -> Declaration {
        if self.context.main_actor.runs_on_main(symbol) {
            on_main_actor(declaration)
        } else {
            declaration
        }
    }

    /// `declaration`, of the requirement `method` of a trait, of the main actor's where the trait
    /// stands for a protocol a type conforms to itself and the requirement runs there.
    pub(crate) fn isolated_requirement(
        &self,
        method: SymbolId,
        declaration: Declaration,
    ) -> Declaration {
        if self.context.main_actor.requires_main(method) {
            on_main_actor(declaration)
        } else {
            declaration
        }
    }

    /// `declaration`, of a static or shared constant whose initializer runs on the main actor.
    pub(crate) fn isolated_made(&self, symbol: SymbolId, declaration: Declaration) -> Declaration {
        if self.context.main_actor.made_on_main(symbol) {
            on_main_actor(declaration)
        } else {
            declaration
        }
    }

    /// The `_drop` of the struct or enum `adt`, of the main actor's where its glue runs there.
    pub(crate) fn isolated_drop(&self, adt: SymbolId, declaration: Declaration) -> Declaration {
        if self.context.main_actor.drops_on_main(adt) {
            on_main_actor(declaration)
        } else {
            declaration
        }
    }

    /// What `implementation` places, of the main actor's where its witness conforms there: the
    /// witness, and the conformance of a type to a protocol of Swift's.
    pub(crate) fn isolated_impl(&self, implementation: &Impl, placed: Vec<Placed>) -> Vec<Placed> {
        if implementation.trait_ref.is_none()
            || !self
                .context
                .main_actor
                .conforms_on_main(implementation.symbol)
        {
            return placed;
        }
        placed
            .into_iter()
            .map(|placed| match placed {
                Placed::Member(declaration) => Placed::Member(on_main_actor(declaration)),
                Placed::FileScope(declaration) => Placed::FileScope(on_main_actor(declaration)),
            })
            .collect()
    }

    /// The enums of the glues the module hands on, each of the main actor's where the glue it
    /// runs is.
    pub(crate) fn isolated_glues(&self) -> Vec<Declaration> {
        self.drop_glues
            .take()
            .into_iter()
            .filter_map(|(ty, declaration)| declaration.map(|declaration| (ty, declaration)))
            .map(|(ty, declaration)| {
                if self.context.main_actor.glue_on_main(&ty) {
                    on_main_actor(declaration)
                } else {
                    declaration
                }
            })
            .collect()
    }
}
