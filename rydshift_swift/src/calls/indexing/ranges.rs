//! The slice of an array, a vector or a slice at a range, checked as Rust's `Index` of the range
//! checks it: borrowed to read, an `ArraySlice` the runtime's `Slices` cuts, and borrowed to
//! change, the runtime's `MutSlice` of the elements in their place.

use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::std_item::{StdItem, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Indexed;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// How the slice at a range is borrowed: to read, or to change.
#[derive(Clone, Copy)]
pub(super) enum Lent {
    Shared,
    Mutable,
}

/// An end of a pair of `Bound`s written in place.
pub(super) enum End<'ir> {
    Included(&'ir Expression),
    Excluded(&'ir Expression),
    Unbounded,
}

impl<'ir> End<'ir> {
    fn of(bound: &'ir Expression) -> Option<End<'ir>> {
        let ExpressionKind::StdAdt {
            constructor: StdConstructor::Tagged(variant),
            fields,
        } = &bound.kind
        else {
            return None;
        };
        match (variant, fields.as_slice()) {
            (TaggedVariant::BoundIncluded, [value]) => Some(End::Included(value)),
            (TaggedVariant::BoundExcluded, [value]) => Some(End::Excluded(value)),
            (TaggedVariant::BoundUnbounded, []) => Some(End::Unbounded),
            (
                TaggedVariant::BoundIncluded
                | TaggedVariant::BoundExcluded
                | TaggedVariant::BoundUnbounded
                | TaggedVariant::PollReady
                | TaggedVariant::PollPending
                | TaggedVariant::CowBorrowed
                | TaggedVariant::CowOwned,
                _,
            ) => None,
        }
    }

    /// What the end holds, which is evaluated where the pair is.
    fn value(&self) -> Option<&'ir Expression> {
        match self {
            End::Included(value) | End::Excluded(value) => Some(*value),
            End::Unbounded => None,
        }
    }

    /// The runtime's `Bound` of the end, holding the next of `values` where it holds a value.
    fn bound(&self, values: &mut impl Iterator<Item = SwiftExpression>) -> Option<SwiftExpression> {
        let case = match self {
            End::Included(_) => "Included",
            End::Excluded(_) => "Excluded",
            End::Unbounded => return Some(SwiftExpression::Implicit("Unbounded".to_owned())),
        };
        let value = values.next()?;
        Some(SwiftExpression::Implicit(case.to_owned()).call(vec![value]))
    }
}

/// The range a slice is indexed by.
pub(super) enum Range<'ir> {
    /// `start..end`.
    Between(&'ir Expression, &'ir Expression),
    /// `start..=end`.
    Through(&'ir Expression, &'ir Expression),
    /// `start..`.
    From(&'ir Expression),
    /// `..end`.
    To(&'ir Expression),
    /// `..=end`.
    ToThrough(&'ir Expression),
    /// `..`.
    Full,
    /// A `Range` held as a value.
    Spanning(&'ir Expression),
    /// A `RangeInclusive` held as a value, which names nothing once spent.
    SpanningThrough(&'ir Expression),
    /// `(start, end)`, a pair of `Bound`s written in place.
    Bounded(End<'ir>, End<'ir>),
}

impl<'ir> Range<'ir> {
    /// The range `index` is: one written in place, or one of `usize` held as a value.
    pub(super) fn of(index: &'ir Expression) -> Option<Range<'ir>> {
        // Where the integers a function takes cross is the TypeScript back end's to read.
        if let ExpressionKind::IntegerCrossing { value, .. } = &index.kind {
            return Range::of(value);
        }
        if let Some(range) = Range::written(index) {
            return Some(range);
        }
        // A pair of bounds made a range view indexes as the pair does: the view gives its ends.
        if let ExpressionKind::Coerce {
            kind: CoercionKind::RangeBounds { .. },
            operand,
        } = &index.kind
            && let Some(range @ Range::Bounded(..)) = Range::of(operand)
        {
            return Some(range);
        }
        if let Type::Std(StdType::Range, arguments) = &index.ty
            && let [Type::Int(_)] = arguments.as_slice()
        {
            return Some(Range::Spanning(index));
        }
        if let Type::Std(StdType::RangeInclusive, arguments) = &index.ty
            && let [Type::Int(_)] = arguments.as_slice()
        {
            return Some(Range::SpanningThrough(index));
        }
        None
    }

    /// The range `index` writes in place, where it does.
    fn written(index: &'ir Expression) -> Option<Range<'ir>> {
        if let ExpressionKind::Range { start, end } = &index.kind {
            return Some(Range::Between(start, end));
        }
        if let ExpressionKind::StdAdt {
            constructor: StdConstructor::RangeFull,
            ..
        } = &index.kind
        {
            return Some(Range::Full);
        }
        if let ExpressionKind::Tuple(ends) = &index.kind {
            let [start, end] = ends.as_slice() else {
                return None;
            };
            return Some(Range::Bounded(End::of(start)?, End::of(end)?));
        }
        let ExpressionKind::Call { call, arguments } = &index.kind else {
            return None;
        };
        let CallItem::Std(StdItem::Range(function)) = &call.item else {
            return None;
        };
        let arguments = arguments.as_slice();
        match function {
            RangeFunction::Inclusive => {
                let [start, end] = arguments else { return None };
                Some(Range::Through(start, end))
            }
            RangeFunction::From => {
                let [start] = arguments else { return None };
                Some(Range::From(start))
            }
            RangeFunction::To => {
                let [end] = arguments else { return None };
                Some(Range::To(end))
            }
            RangeFunction::ToInclusive => {
                let [end] = arguments else { return None };
                Some(Range::ToThrough(end))
            }
            RangeFunction::Contains(_)
            | RangeFunction::IsEmpty(_)
            | RangeFunction::Start
            | RangeFunction::End
            | RangeFunction::IntoInner => None,
        }
    }

    /// The runtime's name of the slice at the range, and what the range holds that is
    /// evaluated, in order; none for `..`, which is the whole.
    fn member(&self) -> Option<(&'static str, Vec<&'ir Expression>)> {
        Some(match self {
            Range::Between(start, end) => ("range", vec![*start, *end]),
            Range::Through(start, end) => ("through", vec![*start, *end]),
            Range::From(start) => ("from", vec![*start]),
            Range::To(end) => ("to", vec![*end]),
            // `..=end` is `0..=end`.
            Range::ToThrough(end) => ("through", vec![*end]),
            Range::Spanning(range) => ("within", vec![*range]),
            Range::SpanningThrough(range) => ("inclusive", vec![*range]),
            Range::Bounded(start, end) => (
                "bounded",
                start.value().into_iter().chain(end.value()).collect(),
            ),
            Range::Full => return None,
        })
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The slice of `base` at the range `index`, borrowed as `lent` says: a shared one's `base`
    /// is what holds the elements, and a mutable one's a `&mut` of it.
    pub(super) fn sliced(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        lent: Lent,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((indexed, element)) = Indexed::of(&base.ty) else {
            return self.module.unsupported(Some(span), "an index of this type");
        };
        let Some(range) = Range::of(index) else {
            return self
                .module
                .unsupported(Some(span), "an index by this range");
        };
        let Some((member, bounds)) = range.member() else {
            let held = self.value(base, out)?;
            return self.lent_slice(held, indexed, &base.ty, lent, span);
        };
        let mut values = self
            .operands(std::iter::once(base).chain(bounds), out)?
            .into_iter();
        let Some(held) = values.next() else {
            self.module.error(span, "rydshift: an index with no base");
            return None;
        };
        let arguments = match &range {
            Range::Bounded(start, end) => {
                let (Some(start), Some(end)) = (start.bound(&mut values), end.bound(&mut values))
                else {
                    self.module
                        .error(span, "rydshift: a bound of a range without its value");
                    return None;
                };
                vec![start, end]
            }
            Range::ToThrough(_) => std::iter::once(SwiftExpression::Typed {
                literal: Literal::Integer {
                    magnitude: 0,
                    negative: false,
                },
                ty: SwiftType::named("Swift", &["UInt"]),
            })
            .chain(values)
            .collect(),
            Range::Between(..)
            | Range::Through(..)
            | Range::From(_)
            | Range::To(_)
            | Range::Full
            | Range::Spanning(_)
            | Range::SpanningThrough(_) => values.collect(),
        };
        let slice = self.lent_slice(held, indexed, &base.ty, lent, span)?;
        Some(match lent {
            Lent::Shared => {
                SwiftExpression::TypeName(Runtime::Slices.ty(vec![self.ty(element, span)?]))
                    .member(member)
                    .call(std::iter::once(slice).chain(arguments).collect())
                    .tried()
            }
            Lent::Mutable => slice.member(member).call(arguments).tried(),
        })
    }

    /// The elements `held`, the value of `base`, as a slice borrowed as `lent` says.
    fn lent_slice(
        &self,
        held: SwiftExpression,
        indexed: Indexed,
        base: &Type,
        lent: Lent,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match lent {
            Lent::Shared => Some(indexed.slice(held)),
            Lent::Mutable => {
                let Type::Reference {
                    mutable: true,
                    pointee,
                } = base
                else {
                    self.module.error(
                        span,
                        "rydshift: a mutable slice of what is no mutable reference",
                    );
                    return None;
                };
                self.mutable_slice(held, pointee, span)
            }
        }
    }
}
