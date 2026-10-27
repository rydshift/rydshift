//! Iterators: the sources of `iter`, and the adapters and consumers of `Iterator`, each a method
//! of the runtime's `Iter` on the iterator it is called on; and what `collect`, `sum` and
//! `product` gather.

mod collect;
mod receivers;
mod sources;

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{ArrayLength, IntType, Type};

use self::receivers::iterator_proof;
use crate::body::Lowering;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};
use crate::types::{changed_in_place, integer, yielded};

/// How a method of the runtime's `Iter` is called: whether it may panic, and so is tried.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Panics {
    Never,
    May,
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn iter_call(
        &mut self,
        function: IterFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        let output = &expression.ty;
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        if function == IterFunction::IntoIter {
            let (Some(value), Some(iterable)) = (values.next(), arguments.first()) else {
                self.module
                    .error(span, "rydshift: `into_iter` without what it is of");
                return None;
            };
            return self.iterator_of(value, &iterable.ty, &call.proofs, span);
        }
        if let Some(source) = self.iter_source(function, call, output, &mut values, span) {
            return source;
        }
        let (Some(receiver_value), Some(receiver)) = (values.next(), arguments.first()) else {
            self.module
                .error(span, "rydshift: an iterator method without its iterator");
            return None;
        };
        // A bound hands in how an iterator of its own is stepped, which is called as it is.
        if matches!(function, IterFunction::Next | IterFunction::SizeHint)
            && yielded(receiver.ty.peel_references()).is_none()
        {
            let Some(proof) = iterator_proof(&call.proofs, receiver.ty.peel_references()) else {
                return self
                    .module
                    .unsupported(Some(span), "an iterator of this type");
            };
            let witness = self.module.witness_type(proof, span)?;
            let (method, value) = if function == IterFunction::Next {
                ("next", receiver_value)
            } else {
                ("sizeHint", receiver_value.member("value"))
            };
            return Some(
                SwiftExpression::TypeName(witness)
                    .member(method)
                    .call(vec![value])
                    .tried(),
            );
        }
        if function == IterFunction::ByRef {
            return Some(receiver_value);
        }
        let mut iterator = self.as_iter(receiver_value, &receiver.ty, &call.proofs, span)?;
        // A method that takes the iterator by value, called through a `&mut` of one of the
        // standard library's, steps it as Rust's `impl Iterator for &mut I` does.
        if let Type::Reference {
            mutable: true,
            pointee,
        } = &receiver.ty
            && yielded(pointee).is_some()
            && takes_by_value(function)
        {
            iterator = iterator.member("byRef").call(Vec::new());
        }
        let rest: Vec<SwiftExpression> = values.collect();
        let others = arguments.get(1..).unwrap_or_default();
        let call_method = |name: &str, arguments: Vec<SwiftExpression>, panics: Panics| {
            let called = iterator.clone().member(name).call(arguments);
            match panics {
                Panics::Never => called,
                Panics::May => called.tried(),
            }
        };
        let witness = |lowering: &Self, by: StdTrait| -> Option<SwiftExpression> {
            let Some(proof) = proof_of(&call.proofs, by) else {
                lowering.module.error(
                    span,
                    "rydshift: an iterator method without the impl it handles its items by",
                );
                return None;
            };
            Some(SwiftExpression::Metatype(
                lowering.module.witness_type(proof, span)?,
            ))
        };
        let compare = |lowering: &Self,
                       name: &str,
                       by: StdTrait,
                       rest: Vec<SwiftExpression>|
         -> Option<SwiftExpression> {
            let compared = witness(lowering, by)?;
            let other = lowering.other_iterator(rest, others, call, span)?;
            Some(
                iterator
                    .clone()
                    .member(name)
                    .call(vec![other, compared])
                    .tried(),
            )
        };
        Some(match function {
            IterFunction::Map => call_method("map", rest, Panics::Never),
            IterFunction::Filter => call_method("filter", rest, Panics::Never),
            IterFunction::FilterMap => call_method("filterMap", rest, Panics::Never),
            IterFunction::MapWhile => call_method("mapWhile", rest, Panics::Never),
            IterFunction::Enumerate => call_method("enumerate", rest, Panics::Never),
            IterFunction::Take => call_method("take", rest, Panics::Never),
            IterFunction::Skip => call_method("skip", rest, Panics::Never),
            IterFunction::TakeWhile => call_method("takeWhile", rest, Panics::Never),
            IterFunction::SkipWhile => call_method("skipWhile", rest, Panics::Never),
            IterFunction::StepBy => call_method("stepBy", rest, Panics::May),
            IterFunction::Rev => call_method("rev", rest, Panics::Never),
            IterFunction::Inspect => call_method("inspect", rest, Panics::Never),
            IterFunction::Fuse | IterFunction::FuseFused => {
                call_method("fuse", rest, Panics::Never)
            }
            IterFunction::Peekable => call_method("peekable", rest, Panics::Never),
            IterFunction::Copied => call_method("copied", rest, Panics::Never),
            IterFunction::Cloned => call_method(
                "cloned",
                vec![witness(self, StdTrait::Clone)?],
                Panics::Never,
            ),
            IterFunction::Zip | IterFunction::Chain => {
                let other = self.other_iterator(rest, others, call, span)?;
                // A zip reads how many each side holds where it reads them by position.
                let (name, panics) = if function == IterFunction::Zip {
                    ("zip", Panics::May)
                } else {
                    ("chain", Panics::Never)
                };
                call_method(name, vec![other], panics)
            }
            IterFunction::Scan => {
                let state = others.first().map(|state| &state.ty);
                if state.is_some_and(changed_in_place) {
                    return self.module.unsupported(
                        Some(span),
                        "a `scan` whose state is an object of the runtime's",
                    );
                }
                call_method("scan", rest, Panics::Never)
            }
            IterFunction::Flatten
            | IterFunction::FlattenFused
            | IterFunction::FlatMap
            | IterFunction::FlatMapFused => {
                let (into, holds) = self.flattened(function, output, call, span)?;
                let mut called = rest
                    .into_iter()
                    .map(Argument::unlabelled)
                    .collect::<Vec<_>>();
                called.push(Argument::unlabelled(into));
                called.push(Argument::unlabelled(holds));
                let name = if function.maps_then_flattens() {
                    "flatMap"
                } else {
                    "flatten"
                };
                SwiftExpression::Call {
                    callee: Box::new(iterator.member(name)),
                    arguments: called,
                }
            }
            IterFunction::Count => call_method("count", rest, Panics::May),
            IterFunction::Last => call_method("last", rest, Panics::May),
            IterFunction::Fold => call_method("fold", rest, Panics::May),
            IterFunction::Rfold => call_method("rfold", rest, Panics::May),
            IterFunction::Reduce => call_method("reduce", rest, Panics::May),
            IterFunction::ForEach => call_method("forEach", rest, Panics::May),
            IterFunction::All => call_method("all", rest, Panics::May),
            IterFunction::Any => call_method("any", rest, Panics::May),
            IterFunction::Find => call_method("find", rest, Panics::May),
            IterFunction::Rfind => call_method("rfind", rest, Panics::May),
            IterFunction::FindMap => call_method("findMap", rest, Panics::May),
            IterFunction::Position => call_method("position", rest, Panics::May),
            IterFunction::Rposition => call_method("rposition", rest, Panics::May),
            IterFunction::MaxBy => call_method("maxBy", rest, Panics::May),
            IterFunction::MinBy => call_method("minBy", rest, Panics::May),
            IterFunction::Max => {
                call_method("max", vec![witness(self, StdTrait::Ord)?], Panics::May)
            }
            IterFunction::Min => {
                call_method("min", vec![witness(self, StdTrait::Ord)?], Panics::May)
            }
            IterFunction::MaxByKey | IterFunction::MinByKey => {
                let mut handed = rest;
                handed.push(witness(self, StdTrait::Ord)?);
                let name = if function == IterFunction::MaxByKey {
                    "maxByKey"
                } else {
                    "minByKey"
                };
                call_method(name, handed, Panics::May)
            }
            IterFunction::Partition | IterFunction::Unzip => {
                if !gathers_vectors(output) {
                    return self.module.unsupported(
                        Some(span),
                        &format!("`{function:?}` into other than vectors"),
                    );
                }
                let name = if function == IterFunction::Partition {
                    "partition"
                } else {
                    "unzip"
                };
                call_method(name, rest, Panics::May)
            }
            IterFunction::TryFoldOption => call_method("tryFoldOption", rest, Panics::May),
            IterFunction::TryFoldResult => call_method("tryFoldResult", rest, Panics::May),
            IterFunction::TryForEachOption => call_method("tryForEachOption", rest, Panics::May),
            IterFunction::TryForEachResult => call_method("tryForEachResult", rest, Panics::May),
            IterFunction::IsSortedBy => call_method("isSortedBy", rest, Panics::May),
            IterFunction::IsSorted => call_method(
                "isSorted",
                vec![witness(self, StdTrait::PartialOrd)?],
                Panics::May,
            ),
            IterFunction::IsSortedByKey => {
                let mut handed = rest;
                handed.push(witness(self, StdTrait::PartialOrd)?);
                call_method("isSortedByKey", handed, Panics::May)
            }
            IterFunction::Eq => compare(self, "eq", StdTrait::PartialEq, rest)?,
            IterFunction::Ne => compare(self, "ne", StdTrait::PartialEq, rest)?,
            IterFunction::Cmp => compare(self, "cmp", StdTrait::Ord, rest)?,
            IterFunction::PartialCmp => compare(self, "partialCmp", StdTrait::PartialOrd, rest)?,
            IterFunction::Lt => compare(self, "lt", StdTrait::PartialOrd, rest)?,
            IterFunction::Le => compare(self, "le", StdTrait::PartialOrd, rest)?,
            IterFunction::Gt => compare(self, "gt", StdTrait::PartialOrd, rest)?,
            IterFunction::Ge => compare(self, "ge", StdTrait::PartialOrd, rest)?,
            IterFunction::Next => call_method("next", rest, Panics::May),
            IterFunction::NextBack => call_method("nextBack", rest, Panics::May),
            IterFunction::Nth => call_method("nth", rest, Panics::May),
            IterFunction::NthBack => call_method("nthBack", rest, Panics::May),
            IterFunction::SizeHint => call_method("sizeHint", rest, Panics::May),
            IterFunction::Len => call_method("len", rest, Panics::May),
            IterFunction::Peek => call_method("peek", rest, Panics::May),
            IterFunction::NextIf => call_method("nextIf", rest, Panics::May),
            IterFunction::NextIfEq => {
                let mut handed = rest;
                handed.push(witness(self, StdTrait::PartialEq)?);
                call_method("nextIfEq", handed, Panics::May)
            }
            IterFunction::Sum | IterFunction::Product => {
                return self.accumulated(function, iterator, output, span);
            }
            IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::CollectString
            | IterFunction::CollectOptionString
            | IterFunction::CollectResultString
            | IterFunction::CollectUnit
            | IterFunction::CollectOptionUnit
            | IterFunction::CollectResultUnit => {
                return self.gathered(iterator, output, &receiver.ty, None, span);
            }
            IterFunction::Cycle => {
                return self
                    .module
                    .unsupported(Some(span), "`cycle`, which clones an iterator");
            }
            IterFunction::TryFold | IterFunction::TryForEach => {
                self.module
                    .error(span, "rydshift: a `try_` method without its residual");
                return None;
            }
            IterFunction::ByRef
            | IterFunction::IntoIter
            | IterFunction::RepeatN
            | IterFunction::Repeat
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::Successors => {
                self.module.error(
                    span,
                    "rydshift: an iterator method generated as a source of iterators",
                );
                return None;
            }
        })
    }

    /// The second iterable a method takes, made an iterator: the first of `values`.
    fn other_iterator(
        &self,
        values: Vec<SwiftExpression>,
        others: &[Expression],
        call: &Call,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Some(value), Some(other)) = (values.into_iter().next(), others.first()) else {
            self.module.error(
                span,
                "rydshift: a method of two iterators without the second",
            );
            return None;
        };
        self.iterator_of(value, &other.ty, &call.proofs, span)
    }

    /// What `flatten` or `flat_map` makes each item an iterator by, and what the runtime's
    /// `Holds` says each item holds.
    fn flattened(
        &mut self,
        function: IterFunction,
        output: &Type,
        call: &Call,
        span: SpanId,
    ) -> Option<(SwiftExpression, SwiftExpression)> {
        // `flatten` names what the iterator it adapts gives, and `flat_map` what its closure
        // gives after that.
        let position = if function.maps_then_flattens() { 2 } else { 1 };
        let named = if let Type::Std(_, arguments) = output {
            arguments.get(position)
        } else {
            None
        };
        let (Some(item), Some(inner)) = (yielded(output), named) else {
            self.module
                .error(span, "rydshift: a flattening without what it flattens");
            return None;
        };
        let name = self.fresh("inner");
        let made = self.iterator_of(
            SwiftExpression::Name(name.clone()),
            inner,
            &call.proofs,
            span,
        )?;
        let into = SwiftExpression::Closure {
            params: vec![(name, self.ty(inner, span)?)],
            throws: Some(panic_type()),
            output: Runtime::Iter.ty(vec![self.ty(&item, span)?]),
            body: vec![Statement::Return(Some(made))],
        };
        let holds = self.holds(inner);
        Some((into, holds))
    }
}

impl Lowering<'_, '_> {
    /// What each item of `inner` holds, as Rust's flattening tells from its type: as many as an
    /// array's length, or at most one for an option, a result or an array of no item or one
    /// given up.
    fn holds(&self, inner: &Type) -> SwiftExpression {
        let holds = SwiftExpression::TypeName(Runtime::Holds.ty(Vec::new()));
        let length = |length: u64| SwiftExpression::Typed {
            literal: Literal::Integer {
                magnitude: u128::from(length),
                negative: false,
            },
            ty: integer(IntType::Usize),
        };
        // An array given up of no item or one is read without its iterator being held; a
        // borrowed one is a slice's iterator, which is.
        if let Type::Array {
            length: ArrayLength::Constant(size),
            ..
        } = inner
            && *size <= 1
        {
            return holds
                .member("atMostOne")
                .call_labelled("fixed", length(*size));
        }
        match inner.peel_references() {
            Type::Array {
                length: ArrayLength::Constant(size),
                ..
            } => holds.member("fixed").call(vec![length(*size)]),
            Type::Std(StdType::Option | StdType::Result, _) => holds
                .member("atMostOne")
                .call_labelled("fixed", SwiftExpression::Literal(Literal::Nil)),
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
            | Type::Host(_) => holds.member("many"),
        }
    }
}

/// The proof among `proofs` of `by` for the items a method compares or clones.
pub(super) fn proof_of(proofs: &[Proof], by: StdTrait) -> Option<&Proof> {
    proofs
        .iter()
        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(by))
}

/// Whether the method takes the iterator by value, where every other takes it through a `&mut`
/// or a `&`.
fn takes_by_value(function: IterFunction) -> bool {
    !matches!(
        function,
        IterFunction::Next
            | IterFunction::NextBack
            | IterFunction::Nth
            | IterFunction::NthBack
            | IterFunction::Find
            | IterFunction::Rfind
            | IterFunction::FindMap
            | IterFunction::All
            | IterFunction::Any
            | IterFunction::Position
            | IterFunction::Rposition
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult
            | IterFunction::Peek
            | IterFunction::NextIf
            | IterFunction::NextIfEq
            | IterFunction::SizeHint
            | IterFunction::Len
            | IterFunction::ByRef
            | IterFunction::IntoIter
    )
}

/// Whether `output` is a pair of vectors, which `partition` and `unzip` gather into.
fn gathers_vectors(output: &Type) -> bool {
    matches!(output, Type::Tuple(parts)
        if parts.len() == 2 && parts.iter().all(|part| matches!(part, Type::Std(StdType::Vec, _))))
}
