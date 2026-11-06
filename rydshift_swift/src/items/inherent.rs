//! Impls of no trait: one adds its functions to its type, an extension of it, and one of a type
//! of the platform's is a namespace of its own. One of a type at some types its own parameters
//! are not adds to every instance of the type, whose functions a call names at those types, each
//! declaring the impl's type parameters that are not the type's own in their places.

use rydshift_ir::generics::{GenericParamKind, Generics};
use rydshift_ir::item::{Impl, Item};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::type_params;
use crate::swift::Declaration;
use crate::types::parameter;

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn inherent_impl(&self, implementation: &'ir Impl) -> Option<Vec<Placed>> {
        let span = self.symbol_span(implementation.symbol);
        // The platform's type is not extended: what the crate adds to it is a namespace of its
        // own, which nothing of the framework's can collide with.
        if let Type::Host(_) = &implementation.self_ty {
            let mut members = Vec::new();
            for function in implementation
                .functions
                .iter()
                .filter(|function| self.context.items.includes(function.symbol))
            {
                members.push(self.function(function, Member::Platform(&implementation.generics))?);
            }
            for constant in implementation
                .associated_constants
                .iter()
                .filter(|constant| self.context.items.includes(constant.symbol))
            {
                members.push(self.constant(constant)?);
            }
            return Some(vec![Placed::Member(Declaration::Namespace {
                name: self
                    .context
                    .index
                    .item_name(self.context.krate, implementation.symbol)?,
                members,
            })]);
        }
        let Type::Adt(symbol, arguments) = &implementation.self_ty else {
            return self.unsupported(span, "an impl of a type that is not the crate's");
        };
        // An impl of a generic type adds to the type as Swift declares it: a type parameter of the
        // impl's in its place is the type's own, and any other each function declares itself, as
        // the type it is called on names it; a const parameter of each of the type's its functions
        // are handed.
        let Some(adt) = self.context.index.adt(*symbol) else {
            self.error_at(span, "rydshift: an impl of a type the crate does not have");
            return None;
        };
        let declared: Vec<String> = type_params(&adt.generics)
            .map(|param| parameter(&param.id))
            .collect();
        let placed: Vec<_> = type_params(&implementation.generics)
            .filter(|param| {
                arguments.iter().zip(&declared).any(|(argument, declared)| {
                    matches!(argument, Type::Parameter(id) if *id == param.id)
                        && parameter(&param.id) == *declared
                })
            })
            .map(|param| param.id.clone())
            .collect();
        let consts = |generics: &Generics| {
            generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .count()
        };
        if arguments.len()
            != adt
                .type_argument_count()
                .saturating_add(adt.projections.len())
            || consts(&implementation.generics) != consts(&adt.generics)
        {
            return self.unsupported(span, "an impl of a type at other than its own parameters");
        }
        let unplaced: Vec<_> = type_params(&implementation.generics)
            .map(|param| param.id.clone())
            .filter(|id| !placed.contains(id))
            .collect();
        // An impl of the type at some types adds to every instance of it, which a call names at
        // those types, and nothing else of its can be named.
        if self.specializes(implementation) {
            if !implementation.associated_constants.is_empty() {
                return self.unsupported(
                    span,
                    "an associated constant of an impl of a type at some of its arguments",
                );
            }
            if self.shares_a_name(implementation, *symbol) {
                return self.unsupported(
                    span,
                    "an impl of a type at some of its arguments with a function another impl of it names",
                );
            }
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
        // What the type holds of its projections its functions name as the type's parameters.
        let projections = arguments
            .get(adt.type_argument_count()..)
            .unwrap_or_default();
        let outer_unplaced = self.unplaced.replace(unplaced);
        let members = self.holding_projections(projections, || {
            let mut members = Vec::new();
            for function in implementation
                .functions
                .iter()
                .filter(|function| self.context.items.includes(function.symbol))
            {
                members.push(self.function(function, Member::Inherent(&implementation.generics))?);
            }
            for constant in implementation
                .associated_constants
                .iter()
                .filter(|constant| self.context.items.includes(constant.symbol))
            {
                members.push(self.constant(constant)?);
            }
            Some(members)
        });
        self.unplaced.replace(outer_unplaced);
        let members = members?;
        Some(vec![Placed::FileScope(Declaration::Extension {
            path,
            members,
        })])
    }

    /// Whether `implementation`, an impl of no trait, is of its type at some types its own
    /// parameters are not: its functions are called on the type at the types the call names.
    pub(crate) fn specializes(&self, implementation: &Impl) -> bool {
        implementation.trait_ref.is_none()
            && matches!(&implementation.self_ty, Type::Adt(symbol, arguments)
                if self
                    .type_arguments(*symbol, arguments)
                    .iter()
                    .any(|argument| !matches!(argument, Type::Parameter(_))))
    }

    /// Whether a call of a function of `implementation`, an impl of no trait, names the type at
    /// the types the call names: an impl at some types its own parameters are not, and one that
    /// takes a parameter as a function type, which its functions name in place of the parameter,
    /// so Swift infers no argument of the type from them.
    pub(crate) fn named_at_arguments(&self, implementation: &Impl) -> bool {
        self.specializes(implementation)
            || (implementation.trait_ref.is_none()
                && !erased(&implementation.generics, ErasedOf::Parent).is_empty())
    }

    /// Whether a function of `implementation`, an impl of the type `adt`, is named as one of
    /// another impl of no trait of the type, which Swift could not tell apart.
    fn shares_a_name(&self, implementation: &Impl, adt: SymbolId) -> bool {
        let names = |of: &Impl| -> Vec<Option<String>> {
            of.functions
                .iter()
                .map(|function| self.symbol_name(function.symbol))
                .collect()
        };
        let own = names(implementation);
        self.context
            .krate
            .all_modules()
            .flat_map(|module| &module.items)
            .filter_map(|item| match item {
                Item::Impl(other) => Some(other),
                Item::Function(_)
                | Item::Adt(_)
                | Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Trait(_) => None,
            })
            .filter(|other| {
                other.symbol != implementation.symbol
                    && other.trait_ref.is_none()
                    && matches!(&other.self_ty, Type::Adt(symbol, _) if *symbol == adt)
            })
            .any(|other| names(other).iter().any(|name| own.contains(name)))
    }
}
