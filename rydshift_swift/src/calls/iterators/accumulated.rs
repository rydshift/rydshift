//! What an iterator's items are summed or multiplied into by the standard library's `Sum` or
//! `Product`: every number the IR admits by its operation, a `Duration` through the iterator's
//! `next`, an option or a result by a shunt of what it holds, and a type of the crate's, or one a
//! bound hands in, nested in an option or a result, by its own impl. These exhaust the standard
//! library's impls after the driver rejects float widths the IR does not admit.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::operator::Overflow;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::IteratorsSite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::{IntType, Type};

use super::collect::Stops;
use crate::body::Lowering;
use crate::body::locations::std_location;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};
use crate::types::{float, integer};
use crate::witnesses::calls::handed;

/// What a sum or a product starts from and combines with: the identity and the operation.
struct Folding {
    identity: SwiftExpression,
    operation: SwiftExpression,
}

impl<'ir> Lowering<'ir, '_> {
    /// `sum` or `product` of `iterator`, whose items are `item`s, into `output`, by the impl
    /// `proof` selects: an option's or a result's is `try_process` of what it holds, ended at the
    /// first `None` or `Err`, the total it made dropped where one ended it, as Rust's drops it.
    pub(crate) fn accumulated(
        &self,
        function: IterFunction,
        iterator: SwiftExpression,
        output: &Type,
        item: Option<&Type>,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let sum = function == IterFunction::Sum;
        if let Some(proof) = proof
            && handed(proof)
        {
            let Some(item) = item else {
                self.module.error(
                    span,
                    "rydshift: a sum or a product by an impl without the items it takes",
                );
                return None;
            };
            let item = self.ty(item, span)?;
            let stepping =
                Runtime::IteratingAs.ty(vec![item.clone(), Runtime::Iter.ty(vec![item])]);
            // `sum` and `product` call the impl's where one that tracks reports.
            let (member, site) = if sum {
                ("sum", IteratorsSite::SumSum)
            } else {
                ("product", IteratorsSite::ProductProduct)
            };
            return Some(
                self.witness(proof, span)?
                    .member(member)
                    .call_with(vec![
                        Argument {
                            label: None,
                            value: iterator,
                        },
                        Argument {
                            label: None,
                            value: SwiftExpression::Metatype(stepping),
                        },
                        Argument {
                            label: Some("at".to_owned()),
                            value: std_location(StdPanicSite::Iterators(site)),
                        },
                    ])
                    .tried(),
            );
        }
        let (stops, held) = Stops::of(output);
        // One option or result of numbers or durations folds the shunt itself.
        if let Some(Folding {
            identity,
            operation,
        }) = self.folding(function, held)
        {
            let fold = match stops {
                Stops::Never => "accumulate",
                Stops::AtNone => "foldSome",
                Stops::AtErr => "foldOk",
            };
            return Some(
                iterator
                    .member(fold)
                    .call(vec![identity, operation])
                    .tried(),
            );
        }
        if sum && let Type::Std(StdType::Duration, _) = held {
            let method = match stops {
                Stops::Never => "sumDurations",
                Stops::AtNone => "sumDurationsSome",
                Stops::AtErr => "sumDurationsOk",
            };
            return Some(iterator.member(method).call(Vec::new()).tried());
        }
        let method = match stops {
            Stops::Never => {
                // Every standard impl whose type reaches the back end returned above, and an
                // impl of the crate's or a bound's returned through its witness.
                self.module.error(
                    span,
                    "rydshift: a sum or a product of a type the standard library has no impl of it for",
                );
                return None;
            }
            Stops::AtNone => "collectOption",
            Stops::AtErr => "collectResult",
        };
        // What the shunt gives is what each item holds, made what the option or result holds.
        let Some(Type::Std(StdType::Option | StdType::Result, parts)) =
            item.map(Type::peel_references)
        else {
            self.module.error(
                span,
                "rydshift: a sum or a product into an option or a result of items that are neither",
            );
            return None;
        };
        let Some(payload) = parts.first() else {
            self.module.error(
                span,
                "rydshift: a sum or a product into an option or a result of items that are neither",
            );
            return None;
        };
        let accumulating = TraitId::Std(if sum {
            StdTrait::Sum
        } else {
            StdTrait::Product
        });
        let inner = proof.and_then(|proof| {
            proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == accumulating)
        });
        let payloads = "payloads";
        let total = self.accumulated(
            function,
            SwiftExpression::name(payloads),
            held,
            Some(payload),
            inner,
            span,
        )?;
        let gather = SwiftExpression::Closure {
            params: vec![(
                payloads.to_owned(),
                Runtime::Iter.ty(vec![self.ty(payload, span)?]),
            )],
            throws: Some(panics()),
            output: self.ty(held, span)?,
            body: vec![Statement::Return(Some(total))],
        };
        let abandon = self
            .glue_drop(held, span)?
            .unwrap_or(SwiftExpression::Literal(Literal::Nil));
        Some(iterator.member(method).call(vec![gather, abandon]).tried())
    }

    /// What `function`, a sum or a product, of `number`s starts from and combines with, where it
    /// is a number: in a crate without overflow checks an integer's wraps, and a `Wrapping`'s or a
    /// `Saturating`'s is its own operator's from zero or one, as the integer Swift holds it as.
    fn folding(&self, function: IterFunction, number: &Type) -> Option<Folding> {
        let sum = function == IterFunction::Sum;
        let identity = |int: IntType| SwiftExpression::Typed {
            literal: Literal::Integer {
                magnitude: if sum { 0 } else { 1 },
                negative: false,
            },
            ty: integer(int),
        };
        match number {
            Type::Std(wrapper @ (StdType::Wrapping | StdType::Saturating), held)
                if let Some(Type::Int(int)) = held.first() =>
            {
                let operation = match (*wrapper == StdType::Wrapping, sum) {
                    (true, true) => "wrappingAdd",
                    (true, false) => "wrappingMul",
                    (false, true) => "saturatingAdd",
                    (false, false) => "saturatingMul",
                };
                Some(Folding {
                    identity: identity(*int),
                    operation: SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*int)]))
                        .member(operation),
                })
            }
            Type::Int(int) => {
                let wraps = match self.overflow() {
                    Overflow::Checked => false,
                    Overflow::Wrapping | Overflow::Unchecked => true,
                };
                let operation = match (sum, wraps) {
                    (true, false) => "sumAdd",
                    (true, true) => "wrappingAdd",
                    (false, false) => "productMul",
                    (false, true) => "wrappingMul",
                };
                Some(Folding {
                    identity: identity(*int),
                    operation: SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*int)]))
                        .member(operation),
                })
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
                Some(Folding {
                    identity,
                    operation: floating.member(if sum { "add" } else { "mul" }),
                })
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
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
            | Type::Host(_) => None,
        }
    }
}
