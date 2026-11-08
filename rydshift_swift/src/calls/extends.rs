//! `Extend::extend` of vectors, text, collections and tuples.

use rydshift_ir::call::{Call, Proof};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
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
        let iterator = self.iterator_of(value, &iterable.ty, &call.proofs, span)?;
        match arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            Some(Type::Std(StdType::Vec, _)) => {
                Some(extended.member("extend").call(vec![iterator]).tried())
            }
            Some(Type::Std(StdType::String, _)) => {
                let item = super::iterators::iterable_item(&iterable.ty)?;
                let Some(method) = text_extension(&item) else {
                    return self.module.unsupported(
                        Some(span),
                        "the standard library's `Extend` of this text item",
                    );
                };
                Some(extended.member(method).call(vec![iterator]).tried())
            }
            Some(Type::Tuple(fields)) => {
                let Type::Tuple(items) = super::iterators::iterable_item(&iterable.ty)? else {
                    return self.module.unsupported(
                        Some(span),
                        "the standard library's `Extend` of this tuple item",
                    );
                };
                if fields.len() != items.len() {
                    return self
                        .module
                        .unsupported(Some(span), "the standard library's `Extend` of this tuple");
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
                Some(
                    SwiftExpression::TypeName(Runtime::TupleExtend.ty(witnesses))
                        .member("extendIterator")
                        .call(vec![extended, iterator])
                        .tried(),
                )
            }
            Some(_) | None => self
                .module
                .unsupported(Some(span), "the standard library's `Extend` of this type"),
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
        _ => return None,
    })
}
