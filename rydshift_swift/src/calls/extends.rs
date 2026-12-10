//! `Extend::extend` of vectors, text, collections and tuples.

use rydshift_ir::call::TraitId;
use rydshift_ir::call::{Call, Proof};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::extension::ReferencedItems;
use rydshift_ir::std_item::proc_macro::StreamExtension;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// The iterator an `extend` of a standard collection takes, made of `value`, what it is
    /// handed, and wrapped in what Rust's impl of `Extend` of references steps it through:
    /// `cloned`, by the `Clone` the impl's proof carries, `copied`, or a `map` of each pair to
    /// itself.
    pub(super) fn extended_iterator(
        &mut self,
        value: SwiftExpression,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let iterable = arguments.get(1)?;
        let iterator = self.iterator_of(value, &iterable.ty, &call.proofs, span)?;
        let Some(extended) = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        else {
            return Some(iterator);
        };
        let Some(proof) = call.proofs.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend)
                && proof.trait_ref.self_ty == *extended
        }) else {
            return Some(iterator);
        };
        let Some(element) = proof.trait_ref.types().next() else {
            return Some(iterator);
        };
        let Some(kind) = ReferencedItems::of(extended, element) else {
            return Some(iterator);
        };
        Some(match kind {
            ReferencedItems::Cloned => {
                let Type::Reference { pointee, .. } = element else {
                    return Some(iterator);
                };
                let Some(clone) = proof.nested.iter().find(|nested| {
                    nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
                        && nested.trait_ref.self_ty == **pointee
                }) else {
                    self.module.error(
                        span,
                        "rydshift: an `Extend` of references without its items' `Clone`",
                    );
                    return None;
                };
                let witness = self.module.witness_type(clone, span)?;
                iterator
                    .member("cloned")
                    .call(vec![SwiftExpression::Metatype(witness)])
            }
            ReferencedItems::Copied => iterator.member("copied").call(Vec::new()),
            ReferencedItems::Mapped => {
                let pair = self.module.swift_type(element, Some(span))?;
                iterator.member("map").call(vec![SwiftExpression::Closure {
                    params: vec![("pair".to_owned(), pair.clone())],
                    throws: Some(panics()),
                    output: pair,
                    body: vec![Statement::Return(Some(SwiftExpression::name("pair")))],
                }])
            }
        })
    }

    pub(super) fn extend_call(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Some(kind) = arguments
            .first()
            .and_then(|receiver| CollectionKind::of(&receiver.ty))
        {
            let method = CollectionCall {
                kind,
                operation: CollectionOperation::Extend,
            };
            return self.collection_method(method, call, arguments, output, span, out);
        }
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let (Some(extended), Some(value), Some(iterable)) =
            (values.next(), values.next(), arguments.get(1))
        else {
            self.module
                .error(span, "rydshift: an `extend` without what it extends by");
            return None;
        };
        let iterator = self.extended_iterator(value.clone(), call, arguments, span)?;
        match arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            Some(Type::Std(StdType::Vec, _)) => {
                Some(extended.member("extend").call(vec![iterator]).tried())
            }
            // An array of `&str` handed by value reserves for all of its items at once.
            Some(Type::Std(StdType::String, _))
                if matches!(
                    &iterable.ty,
                    Type::Array { element, .. }
                        if matches!(element.as_ref(), Type::Reference { pointee, .. } if **pointee == Type::Str)
                ) =>
            {
                Some(extended.member("extendStrArray").call(vec![value]).tried())
            }
            Some(Type::Std(StdType::String, _)) => {
                let item = super::iterators::iterable_item(&iterable.ty)?;
                // A string extends by characters, text, strings, boxed text and `Cow`s of text.
                let Some(method) = text_extension(&item) else {
                    self.module.error(
                        span,
                        "rydshift: the standard library's `Extend` of a string by what it has none of",
                    );
                    return None;
                };
                Some(extended.member(method).call(vec![iterator]).tried())
            }
            Some(Type::Tuple(fields)) => {
                // A tuple extends each field by the part of a tuple of as many parts.
                let Type::Tuple(items) = super::iterators::iterable_item(&iterable.ty)? else {
                    self.module.error(
                        span,
                        "rydshift: the standard library's `Extend` of a tuple by what is no tuple",
                    );
                    return None;
                };
                if fields.len() != items.len() {
                    self.module.error(
                        span,
                        "rydshift: the standard library's `Extend` of a tuple by a tuple of other parts",
                    );
                    return None;
                }
                let witnesses = fields
                    .iter()
                    .zip(&items)
                    .map(|(field, item)| {
                        let synthesized;
                        let proof = if let Some(proof) = super::iterators::trait_proof_for(
                            &call.proofs,
                            StdTrait::Extend,
                            field,
                            item,
                        ) {
                            proof
                        } else {
                            synthesized = Proof::standard_extend(field.clone(), item.clone());
                            &synthesized
                        };
                        self.module.witness_type(proof, span)
                    })
                    .collect::<Option<Vec<_>>>()?;
                let witness = self.module.tuple_extend_type(witnesses, &items, span)?;
                Some(
                    SwiftExpression::TypeName(witness)
                        .member("extendIterator")
                        .call(vec![extended, iterator])
                        .tried(),
                )
            }
            // A stream makes room for the hint's lower bound, then takes each item.
            Some(stream @ Type::Std(StdType::ProcMacro(_), _))
                if let Some(taken) = super::iterators::iterable_item(&iterable.ty)
                    .and_then(|item| StreamExtension::of(stream, &item)) =>
            {
                let name = match taken {
                    StreamExtension::Trees => "extendTrees",
                    StreamExtension::Streams => "extendStreams",
                    StreamExtension::Items => "extendItems",
                };
                Some(
                    iterator
                        .member(name)
                        .call_with(vec![Argument {
                            label: Some("into".to_owned()),
                            value: extended,
                        }])
                        .tried(),
                )
            }
            // `()` extends by units, each of which its `for_each` takes and drops.
            Some(Type::Unit) => Some(
                iterator
                    .member("extendUnit")
                    .call_with(vec![Argument {
                        label: Some("into".to_owned()),
                        value: extended,
                    }])
                    .tried(),
            ),
            // The standard library extends nothing else the driver models.
            Some(_) | None => {
                self.module.error(
                    span,
                    "rydshift: the standard library's `Extend` of a type it has none of",
                );
                None
            }
        }
    }
}

fn text_extension(item: &Type) -> Option<&'static str> {
    Some(match item.peel_references() {
        Type::Char => "extendChars",
        Type::Str => "extendStrs",
        Type::Std(StdType::String, _) => "extendStrings",
        Type::Std(StdType::Box, parts) if parts.first() == Some(&Type::Str) => "extendBoxes",
        Type::Std(StdType::Cow, parts)
            if matches!(parts.as_slice(), [Type::Str, Type::Std(StdType::String, _)]) =>
        {
            "extendCows"
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => return None,
    })
}
