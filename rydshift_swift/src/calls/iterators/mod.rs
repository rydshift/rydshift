//! Iterator sources, adapters and consumers, and what `collect`, `sum` and `product` gather.

mod accumulated;
mod coerced;
mod collect;
mod given_up;
mod methods;
pub(in crate::calls) mod owning;
mod receivers;
mod sources;

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::IteratorsSite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::{ArrayLength, IntType, Type};

use self::methods::Method;
use self::owning::Called;
use self::receivers::trait_proof;
use crate::body::Lowering;
use crate::runtime::{Runtime, panics};
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::{changed_in_place, integer, mutable_reference_is_object, yielded};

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
        let mut values = self.operands(arguments.iter(), out)?;
        self.called_through(&mut values, arguments, span, out)?;
        let mut owned = self.owned_closures(
            &mut values,
            arguments,
            Some(function),
            Called::ByReference,
            span,
            out,
        )?;
        // `max_by_key` and `min_by_key` drop their closure before the key of the item they give.
        // Hand its owning wrapper to the runtime so that cleanup remains inside the method.
        if matches!(function, IterFunction::MaxByKey | IterFunction::MinByKey)
            && let Some(owner) = owned.pop()
        {
            values.push(SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: vec![Statement::Expression(
                    owner.member("drop").call(Vec::new()).tried(),
                )],
            });
        }
        let mut values = values.into_iter();
        if function == IterFunction::IntoIter {
            let (Some(value), Some(iterable)) = (values.next(), arguments.first()) else {
                self.module
                    .error(span, "rydshift: `into_iter` without what it is of");
                return None;
            };
            return self.owned_into_iter(value, &iterable.ty, &call.proofs, span, out);
        }
        if let Some(source) = self.iter_source(function, call, output, &mut values, span) {
            let made = held_by(source?, owned);
            return match yielded(output) {
                Some(item) => self.module.items_dropped(made, &item, span),
                None => Some(made),
            };
        }
        let (Some(receiver_value), Some(receiver)) = (values.next(), arguments.first()) else {
            self.module
                .error(span, "rydshift: an iterator method without its iterator");
            return None;
        };
        // A bound hands in how an iterator of its own is stepped, which is called as it is.
        let stepped_by = if function == IterFunction::Next {
            Some((StdTrait::Iterator, "next"))
        } else if function == IterFunction::SizeHint {
            Some((StdTrait::Iterator, "sizeHint"))
        } else if function == IterFunction::NextBack {
            Some((StdTrait::DoubleEndedIterator, "nextBack"))
        } else {
            None
        };
        if let Some((stepping, method)) = stepped_by
            && yielded(receiver.ty.peel_references()).is_none()
            && !matches!(receiver.ty.peel_references(), Type::Std(StdType::Box, parts)
                if parts.first().and_then(yielded).is_some())
        {
            if matches!(
                receiver.ty.peel_references(),
                Type::TraitObject(object) if matches!(object.trait_id, rydshift_ir::call::TraitId::User(_))
            ) {
                let base = self.object_base(Some(&receiver.ty), receiver_value, span)?;
                return Some(
                    base.member("borrowedIterator")
                        .call(Vec::new())
                        .member(method)
                        .call(Vec::new())
                        .tried(),
                );
            }
            let Some(proof) = trait_proof(&call.proofs, stepping, receiver.ty.peel_references())
            else {
                return self
                    .module
                    .unsupported(Some(span), "an iterator of this type");
            };
            let witness = self.module.witness_type(proof, span)?;
            // `size_hint` takes a shared borrow, which is the iterator, unless it borrows a
            // `&mut` of one: then the iterator is what the `MutRef` refers to.
            let value = if function == IterFunction::SizeHint
                && let Type::Reference {
                    mutable: false,
                    pointee,
                } = &receiver.ty
                && let Type::Reference {
                    mutable: true,
                    pointee: held,
                } = &**pointee
                && !mutable_reference_is_object(held)
            {
                receiver_value.member("value")
            } else {
                receiver_value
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
        // A method that takes the iterator by value and gives none drops it once it is done,
        // and as it panics, with what it holds of values with a destructor.
        let consumes = takes_by_value(function)
            && yielded(output).is_none()
            && !matches!(receiver.ty, Type::Reference { .. })
            && self.module.has_glue(&receiver.ty, span)?;
        if consumes {
            iterator = self.spill(iterator, out);
        }
        let mut rest = rest.into_iter();
        let mut dropped = Vec::new();
        let other = if compares_iterators(function) {
            let other = self.other_iterator(rest.next(), others, call, span)?;
            let owned = others
                .first()
                .filter(|other| !matches!(other.ty, Type::Reference { .. }));
            let owned_glue = match owned {
                Some(other) => self.module.has_glue(&other.ty, span)?,
                None => false,
            };
            if owned_glue {
                let held = self.spill(other, out);
                dropped.push(held.clone());
                Some(held)
            } else {
                Some(other)
            }
        } else {
            None
        };
        // Function arguments drop from last to first: closures handed after the receiver, then
        // the iterator itself. Iterator comparisons put their other iterator before both.
        if yielded(output).is_none() {
            dropped.extend(owned.iter().cloned());
        }
        // Rust's comparisons drop the other iterator, then their own: their parameters.
        if consumes {
            dropped.push(iterator.clone());
        }
        // An adapter holds the closure it calls until it drops; a consumer drops it once it ends.
        let owned = if yielded(output).is_some() {
            owned
        } else {
            Vec::new()
        };
        let made = self.iter_method(
            Method {
                function,
                iterator,
                other,
                rest: rest.collect(),
                others,
                receiver,
            },
            call,
            output,
            span,
        )?;
        // An adapter of items with a destructor drops those it passes over.
        let made = match yielded(output) {
            Some(item) => self
                .module
                .items_dropped(held_by(made, owned), &item, span)?,
            None => made,
        };
        // The location is the method's, not that of the cleanup that drops after it.
        let made = match call.caller.or_else(|| boxed_last(function, &receiver.ty)) {
            Some(caller) if !self.caller_consumed => {
                self.caller_consumed = true;
                self.hand_runtime_caller(made, caller, span)?
            }
            Some(_) | None => made,
        };
        if dropped.is_empty() {
            return Some(made);
        }
        self.dropping_after_made(made, dropped, output, span)
    }

    /// The second iterable a method takes, made an iterator: `value`.
    pub(super) fn other_iterator(
        &self,
        value: Option<SwiftExpression>,
        others: &[Expression],
        call: &Call,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Some(value), Some(other)) = (value, others.first()) else {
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
        let made = self.flattened_iterator(
            SwiftExpression::Name(name.clone()),
            inner,
            &item,
            output,
            &call.proofs,
            span,
        )?;
        let into = SwiftExpression::Closure {
            params: vec![(name, self.ty(inner, span)?)],
            throws: Some(panics()),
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

/// `made`, an iterator of the runtime's, holding each of `owned`, the closures it calls, which it
/// drops as it drops.
fn held_by(made: SwiftExpression, owned: Vec<SwiftExpression>) -> SwiftExpression {
    owned.into_iter().fold(made, |made, closure| {
        made.member("holding").call(vec![closure])
    })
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

/// Whether the method walks two iterators side by side, consuming both.
fn compares_iterators(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::Eq
            | IterFunction::Ne
            | IterFunction::Cmp
            | IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
    )
}

/// Whether `output` is a pair of vectors, which `partition` and `unzip` gather into.
pub(super) fn gathers_vectors(output: &Type) -> bool {
    matches!(output, Type::Tuple(parts)
        if parts.len() == 2 && parts.iter().all(|part| matches!(part, Type::Std(StdType::Vec, _))))
}

impl<'ir> Lowering<'ir, '_> {
    /// `values`, each a closure that calls through the reference where its argument is a `&mut`
    /// of a closure: the runtime calls what it is handed, as Rust's `FnMut` of `&mut F` calls `F`.
    pub(crate) fn called_through(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for (value, argument) in values.iter_mut().zip(arguments) {
            let Type::Reference {
                mutable: true,
                pointee,
            } = &argument.ty
            else {
                continue;
            };
            // A closure, or a type parameter generic code takes as a function type.
            let (params, output) = match &**pointee {
                Type::Function { params, output, .. } => (params.clone(), (**output).clone()),
                Type::Parameter(param) => {
                    let erased = self.module.erased.borrow();
                    let Some(erased) = erased.iter().find(|erased| erased.param == *param) else {
                        continue;
                    };
                    (erased.params.clone(), erased.output.clone())
                }
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::TraitObject(_)
                | Type::Host(_) => continue,
            };
            // The reference is made where Rust makes it, before the call.
            let reference = if self.settled(value) {
                value.clone()
            } else {
                self.spill(value.clone(), out)
            };
            let mut taken = Vec::new();
            for param in &params {
                taken.push((self.fresh("argument"), self.ty(param, span)?));
            }
            let handed = taken
                .iter()
                .map(|(name, _)| SwiftExpression::Name(name.clone()))
                .collect();
            *value = SwiftExpression::Closure {
                params: taken,
                throws: Some(panics()),
                output: self.ty(&output, span)?,
                body: vec![Statement::Return(Some(
                    if self.module.is_owning(pointee) {
                        reference.member("value").member("call")
                    } else {
                        reference.member("value")
                    }
                    .call(handed)
                    .tried(),
                ))],
            };
        }
        Some(())
    }
}

/// What `last` of a `Box<I>` hands `I`'s own, which Rust calls at its line where `I` is sized; a
/// boxed trait object's folds instead.
fn boxed_last(function: IterFunction, receiver: &Type) -> Option<CallerLocation> {
    let Type::Std(StdType::Box, parts) = receiver else {
        return None;
    };
    let sized = parts
        .first()
        .is_some_and(|held| !matches!(held, Type::TraitObject(_)));
    (function == IterFunction::Last && sized).then_some(CallerLocation::Std(
        StdPanicSite::Iterators(IteratorsSite::BoxLastSource),
    ))
}
