//! Impls: an impl of no trait adds its functions to its type, and a trait impl is a namespace of
//! its methods, named for the impl, which a proof that selects it names.

use rydshift_ir::item::Impl;
use rydshift_ir::types::Type;

use super::Placed;
use crate::ModuleCodegen;
use crate::index::witness_name;
use crate::swift::Declaration;
use crate::types::parameter;

impl<'ir> ModuleCodegen<'ir> {
    pub(crate) fn implementation(&self, implementation: &'ir Impl) -> Option<Placed> {
        let span = self.symbol_span(implementation.symbol);
        let mut members = Vec::new();
        for function in &implementation.functions {
            members.push(self.function(function, &implementation.generics)?);
        }
        if implementation.trait_ref.is_some() {
            if !implementation.generics.params.is_empty() {
                return self.unsupported(span, "a generic impl of a trait");
            }
            return Some(Placed::Member(Declaration::Namespace {
                name: witness_name(implementation.symbol),
                members,
            }));
        }
        let Type::Adt(symbol, arguments) = &implementation.self_ty else {
            return self.unsupported(span, "an impl of a type that is not the crate's");
        };
        // An impl of a generic type adds to the type as Swift declares it, so it is of the type's
        // own parameters, in their order.
        let Some(adt) = self.context.index.adt(*symbol) else {
            self.error_at(span, "rydshift: an impl of a type the crate does not have");
            return None;
        };
        let declared = adt.generics.params.iter().map(|param| parameter(&param.id));
        let given = arguments.iter().map(|argument| {
            if let Type::Parameter(id) = argument {
                Some(parameter(id))
            } else {
                None
            }
        });
        let same = arguments.len() == adt.generics.params.len()
            && declared
                .zip(given)
                .all(|(declared, given)| given.as_deref() == Some(declared.as_str()));
        if !same || implementation.generics.params.len() != arguments.len() {
            return self.unsupported(span, "an impl of a type at other than its own parameters");
        }
        let Some(path) = self
            .context
            .index
            .type_path(self.context.krate, &implementation.self_ty)
        else {
            self.error_at(
                span,
                "rydshift: an impl of a type the Swift back end cannot name",
            );
            return None;
        };
        Some(Placed::FileScope(Declaration::Extension { path, members }))
    }
}
