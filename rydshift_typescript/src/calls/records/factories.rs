//! The record an impl of the crate's makes, and the type arguments of a call of its factory.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::super::super::TsCodegen;
use super::super::super::runtime::types::RuntimeType;
use super::super::instantiate::instantiate_type;
use super::members::runtime_bound;
use crate::items::impl_records::holds_supertraits;

impl<'a> TsCodegen<'_, 'a> {
    /// The record an impl of the crate's, `symbol`, makes where `bound` proves it: the record
    /// itself, or what its factory makes of the records of its bounds and supertraits.
    pub(super) fn local_record(
        &self,
        symbol: SymbolId,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let alike = self.impl_held_alike(symbol, bound);
        let mut arguments: Vec<_> = bound
            .const_arguments
            .iter()
            .map(|argument| self.const_argument(argument, span))
            .collect();
        for proof in bound
            .nested
            .iter()
            .filter(|proof| runtime_bound(proof.trait_ref.trait_id))
        {
            arguments.push(self.trait_record(proof, span)?);
        }
        // An impl at no parameters of its own holds its supertraits' records.
        if matches!(bound.trait_ref.trait_id, TraitId::User(_))
            && !self
                .index
                .implementation_of(symbol)
                .is_some_and(holds_supertraits)
        {
            for proof in bound
                .supertraits
                .iter()
                .filter(|proof| runtime_bound(proof.trait_ref.trait_id))
            {
                arguments.push(self.trait_record(proof, span)?);
            }
        }
        arguments.extend(self.site_layouts(bound.layouts, span));
        arguments.extend(self.site_codecs(bound.layouts, span));
        if let Some(implementation) = self.index.implementation_of(symbol) {
            arguments.extend(self.glue_arguments(
                None,
                &implementation.generics,
                &bound.type_arguments,
            ));
        }
        let record = self.symbol(symbol, span);
        let factory = !bound.type_arguments.is_empty() || !arguments.is_empty();
        // A factory that declares the associated types its bounds name leaves its type
        // arguments to be inferred, as a generic function's call does.
        let inferred = self
            .index
            .implementation_of(symbol)
            .is_some_and(|implementation| {
                !self
                    .bound_projections(None, &implementation.generics)
                    .is_empty()
            });
        let record = if !factory {
            record
        } else if inferred {
            match self.factory_type_arguments(symbol, bound) {
                Some(types) => self.js.call_typed(record, types, arguments),
                None => self.js.call(record, arguments),
            }
        } else {
            // After its own type arguments, the types of the associated types the type it
            // is for names, which its factory declares.
            let projected = self
                .index
                .implementation_of(symbol)
                .map(|implementation| {
                    self.factory_projections(implementation, &bound.trait_ref.self_ty)
                })
                .unwrap_or_default();
            let Some(nested) = self.factory_nested_arguments(symbol, bound) else {
                self.error(
                    span,
                    "rydshift: the associated types of an impl's bounds' associated types are not known where its record is made; this is a bug in rydshift",
                );
                return None;
            };
            self.js.call_typed(
                record,
                bound
                    .type_arguments
                    .iter()
                    .chain(&projected)
                    .map(|ty| self.generic_argument_type(ty))
                    .chain(nested)
                    .collect(),
                arguments,
            )
        };
        // The impl's types say its references are places or values, and what is handed here says
        // which.
        Some(if alike {
            self.js.as_type(record, self.record_type(&bound.trait_ref))
        } else {
            record
        })
    }

    /// Has the impl `symbol`, where `bound` selects it, hold each reference to what its type
    /// parameters name as this crate holds one to what they stand for here: whether some keep
    /// their places.
    fn impl_held_alike(&self, symbol: SymbolId, bound: &Proof) -> bool {
        let Some(implementation) = self.index.implementation_of(symbol) else {
            return false;
        };
        let mut alike = false;
        for (declared, actual) in implementation.handed_references(&bound.type_arguments) {
            if !self.addressed_pointee(&actual) {
                continue;
            }
            alike = true;
            if self.addressed.alike(symbol.krate) && !self.addressed.own().holds(&declared) {
                self.addresses.borrow_mut().alike(declared);
            }
        }
        alike
    }

    /// The type arguments of the factory of the impl `symbol` where `bound` proves it: the impl's
    /// own, then each associated type the factory declares, as the impls of its bounds give it,
    /// then the nested types of each bound that has some.
    /// None where one is a type those proofs do not show, which the call leaves to inference.
    pub(super) fn factory_type_arguments(
        &self,
        symbol: SymbolId,
        bound: &Proof,
    ) -> Option<Vec<TSType<'a>>> {
        let implementation = self.index.implementation_of(symbol)?;
        let associated: Option<Vec<TSType<'a>>> = self
            .factory_projection_keys(implementation)
            .iter()
            .map(|projection| {
                let key = self.projection_key(&instantiate_type(
                    projection,
                    &implementation.generics,
                    &bound.type_arguments,
                ));
                if self.is_family(projection) {
                    return Some(
                        self.family_argument(&key, &bound.nested)
                            .unwrap_or_else(|| self.runtime_type(RuntimeType::TypeLambda)),
                    );
                }
                self.proved_argument(&key, &bound.nested)
                    .map(|value| self.generic_argument_type(&value))
            })
            .collect();
        let nested = self.factory_nested_arguments(symbol, bound)?;
        Some(
            bound
                .type_arguments
                .iter()
                .map(|ty| self.generic_argument_type(ty))
                .chain(associated?)
                .chain(nested)
                .collect(),
        )
    }

    /// What the factory of the impl `symbol` where `bound` proves it is given for each type
    /// parameter of nested types it declares, as the proofs of its bounds give them.
    pub(super) fn factory_nested_arguments(
        &self,
        symbol: SymbolId,
        bound: &Proof,
    ) -> Option<Vec<TSType<'a>>> {
        let implementation = self.index.implementation_of(symbol)?;
        self.nested_arguments(
            &implementation.generics.bounds,
            |declared| {
                declared.map_types(|ty| {
                    instantiate_type(ty, &implementation.generics, &bound.type_arguments)
                })
            },
            &bound.nested,
        )
    }
}
