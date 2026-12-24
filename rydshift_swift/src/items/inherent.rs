//! Impls of no trait: one adds its functions to its type, an extension of it, and one of a type
//! of the platform's or of a trait object is a namespace of its own. One of a type at some types its own parameters
//! are not adds to every instance of the type, whose functions a call names at those types, each
//! declaring the impl's type parameters that are not the type's own in their places.

use rydshift_ir::item::Impl;
use rydshift_ir::types::Type;

use super::{Member, Placed};
use crate::SwiftCodegen;
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::type_params;
use crate::swift::{Declaration, Relation, Requirement, Type as SwiftType};
use crate::types::parameter;

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn inherent_impl(&self, implementation: &'ir Impl) -> Option<Vec<Placed>> {
        let span = self.symbol_span(implementation.symbol);
        // The platform's type is not extended: what the crate adds to it is a namespace of its
        // own, which nothing of the framework's can collide with. Nor is a trait object, which
        // Swift has no declaration of to extend.
        if let Type::Host(_) | Type::TraitObject(_) = &implementation.self_ty {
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
        let Type::Adt(symbol, arguments, _) = &implementation.self_ty else {
            self.error_at(
                span,
                "rydshift: rustc analysis handed an inherent impl whose self type is not a local ADT, a trait object or a host type",
            );
            return None;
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
        if arguments.len()
            != adt
                .type_argument_count()
                .saturating_add(adt.projections.len())
        {
            self.error_at(
                span,
                "rydshift: an inherent impl has other than its ADT's type and projection arguments",
            );
            return None;
        }
        let unplaced: Vec<_> = type_params(&implementation.generics)
            .map(|param| param.id.clone())
            .filter(|id| !placed.contains(id))
            .collect();
        let renamed: Vec<_> = unplaced
            .iter()
            .filter(|id| declared.contains(&parameter(id)))
            .map(|id| (id.clone(), format!("Impl{}", parameter(id))))
            .collect();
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
        let mut requirements = Vec::new();
        for (argument, declared) in arguments.iter().zip(&declared) {
            let mut named = Vec::new();
            argument.collect_parameters(&mut named);
            if named.iter().any(|id| unplaced.contains(id)) {
                continue;
            }
            if matches!(argument, Type::Parameter(id) if parameter(id) == *declared) {
                continue;
            }
            requirements.push(Requirement {
                left: SwiftType::Named {
                    path: vec![declared.clone()],
                    arguments: Vec::new(),
                },
                relation: Relation::Same,
                right: self.swift_type(argument, span)?,
            });
        }
        // What the type holds of its projections its functions name as the type's parameters.
        let projections = arguments
            .get(adt.type_argument_count()..)
            .unwrap_or_default();
        let outer_unplaced = self.unplaced.replace(unplaced);
        let outer_renamed = self.renamed.replace(renamed);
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
        self.renamed.replace(outer_renamed);
        let members = members?;
        Some(vec![Placed::FileScope(Declaration::Extension {
            path,
            requirements,
            members,
        })])
    }

    /// Whether `implementation`, an impl of no trait, is of its type at some types its own
    /// parameters are not: its functions are called on the type at the types the call names.
    pub(crate) fn specializes(&self, implementation: &Impl) -> bool {
        implementation.trait_ref.is_none()
            && matches!(&implementation.self_ty, Type::Adt(symbol, arguments, _)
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
}
