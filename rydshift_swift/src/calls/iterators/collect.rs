//! What an iterator's items are gathered into: a collection by its `FromIterator`, and a number
//! by its `Sum` or its `Product`.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::operator::Overflow;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::receivers::iterable_item;
use crate::body::Lowering;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::{float, integer};

/// What a gathering stops at: nothing, a `None`, or an `Err`.
#[derive(Clone, Copy)]
enum Stops {
    Never,
    AtNone,
    AtErr,
}

impl Stops {
    /// What `output` is gathered as, and where it gathers into an `Option` or a `Result`, what
    /// it holds.
    fn of(output: &Type) -> (Stops, &Type) {
        match output {
            Type::Std(StdType::Option, parts) if let [held] = parts.as_slice() => {
                (Stops::AtNone, held)
            }
            Type::Std(StdType::Result, parts) if let [held, _] = parts.as_slice() => {
                (Stops::AtErr, held)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => (Stops::Never, output),
        }
    }

    /// The runtime's method that gathers into what `name` names, as this stops: `collectVec`,
    /// `collectOptionVec`, `collectResultVec`.
    fn method(self, name: &str) -> String {
        match self {
            Stops::Never => format!("collect{name}"),
            Stops::AtNone => format!("collectOption{name}"),
            Stops::AtErr => format!("collectResult{name}"),
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `collect` of `iterator`, whose items are those of `iterable`, into `output`, by `built`, a
    /// call of the standard impl of `FromIterator`, whose proof is handed what a collection of
    /// `std::collections` is built with and which names the layout it sorts or grows by.
    pub(crate) fn gathered(
        &self,
        iterator: SwiftExpression,
        output: &Type,
        iterable: &Type,
        built: Option<&Call>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (stops, collection) = Stops::of(output);
        if let (Stops::Never, Some(call)) = (stops, built)
            && let Some(proof) = call.proofs.first()
            && CollectionKind::of(collection).is_some()
        {
            return self.gathered_collection(
                iterator,
                collection,
                &proof.nested,
                call.layouts,
                span,
            );
        }
        let item = iterable_item(iterable);
        // What is gathered is each item, or what each holds where an item may stop it.
        let gathered_item = match stops {
            Stops::Never => item.as_ref(),
            Stops::AtNone | Stops::AtErr => {
                if let Some(Type::Std(StdType::Option | StdType::Result, parts)) = &item {
                    parts.first()
                } else {
                    None
                }
            }
        };
        // A collection of `std::collections` gathered from what each item holds, by the impl of
        // `FromIterator` the impl of the option's or the result's is handed.
        if let (Stops::AtNone | Stops::AtErr, Some(call), Some(payload)) =
            (stops, built, gathered_item)
            && CollectionKind::of(collection).is_some()
            && let Some(inner) = call.proofs.first().and_then(|proof| {
                proof.nested.iter().find(|nested| {
                    nested.trait_ref.trait_id == TraitId::Std(StdTrait::FromIterator)
                })
            })
        {
            let payloads = "payloads";
            let collected = self.gathered_collection(
                SwiftExpression::name(payloads),
                collection,
                &inner.nested,
                inner.layouts.or(call.layouts),
                span,
            )?;
            let gather = SwiftExpression::Closure {
                params: vec![(
                    payloads.to_owned(),
                    Runtime::Iter.ty(vec![self.ty(payload, span)?]),
                )],
                throws: Some(panic_type()),
                output: self.ty(collection, span)?,
                body: vec![Statement::Return(Some(collected))],
            };
            let abandon = self
                .glue_drop(collection, span)?
                .unwrap_or(SwiftExpression::Literal(Literal::Nil));
            let method = if let Stops::AtNone = stops {
                "collectOption"
            } else {
                "collectResult"
            };
            return Some(iterator.member(method).call(vec![gather, abandon]).tried());
        }
        let name = match collection {
            Type::Std(StdType::Vec, _) => "Vec",
            Type::Unit => "Unit",
            // Text is made of characters, `&str`s or `String`s.
            Type::Std(StdType::String, _)
                if gathered_item.is_some_and(|part| {
                    matches!(
                        part.peel_references(),
                        Type::Char | Type::Str | Type::Std(StdType::String, _)
                    )
                }) =>
            {
                "String"
            }
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                return self
                    .module
                    .unsupported(Some(span), "gathering an iterator into this type");
            }
        };
        Some(
            iterator
                .member(&stops.method(name))
                .call(Vec::new())
                .tried(),
        )
    }

    /// `sum` or `product` of `iterator` into `output`: a fold from the operation's identity, in
    /// a crate without overflow checks a fold that wraps.
    pub(crate) fn accumulated(
        &self,
        function: IterFunction,
        iterator: SwiftExpression,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let sum = function == IterFunction::Sum;
        let (stops, number) = Stops::of(output);
        let (identity, operation) = match number {
            Type::Int(int) => {
                let wraps = match self.overflow() {
                    Overflow::Checked => false,
                    Overflow::Wrapping | Overflow::Unchecked => true,
                };
                let operation = match (sum, wraps) {
                    (true, false) => "add",
                    (true, true) => "wrappingAdd",
                    (false, false) => "mul",
                    (false, true) => "wrappingMul",
                };
                let identity = SwiftExpression::Typed {
                    literal: Literal::Integer {
                        magnitude: if sum { 0 } else { 1 },
                        negative: false,
                    },
                    ty: integer(*int),
                };
                (
                    identity,
                    SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*int)]))
                        .member(operation),
                )
            }
            // Durations add as Rust's `sum_durations!` does, through the iterator's `next`.
            Type::Std(StdType::Duration, _) if sum => {
                let method = match stops {
                    Stops::Never => "sumDurations",
                    Stops::AtNone => "sumDurationsSome",
                    Stops::AtErr => "sumDurationsOk",
                };
                return Some(iterator.member(method).call(Vec::new()).tried());
            }
            Type::Float(float_type) => {
                let floating =
                    SwiftExpression::TypeName(Runtime::Floating.ty(vec![float(*float_type)]));
                // A float's sum starts at negative zero, and its product at one.
                let identity = if sum {
                    floating.clone().member("sumIdentity")
                } else {
                    SwiftExpression::Typed {
                        literal: Literal::Integer {
                            magnitude: 1,
                            negative: false,
                        },
                        ty: float(*float_type),
                    }
                };
                (identity, floating.member(if sum { "add" } else { "mul" }))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                return self
                    .module
                    .unsupported(Some(span), "a sum or a product of other than numbers");
            }
        };
        let fold = match stops {
            Stops::Never => "fold",
            Stops::AtNone => "foldSome",
            Stops::AtErr => "foldOk",
        };
        Some(
            iterator
                .member(fold)
                .call(vec![identity, operation])
                .tried(),
        )
    }
}
