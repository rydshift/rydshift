//! The slice of an array, a vector or a slice at a range, checked as Rust's `Index` of the range
//! checks it: borrowed to read, an `ArraySlice` the runtime's `Slices` cuts, and borrowed to
//! change, the runtime's `MutSlice` of the elements in their place. Text is cut at the same
//! ranges, by the runtime's members of the same names.

use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Indexed;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};

/// How the slice at a range is borrowed: to read, to change, to read where the crate reads where
/// it lies, of a `MutSlice` that keeps that, or to read by `get`, which gives none where indexing
/// panics.
#[derive(Clone, Copy)]
pub(super) enum Lent {
    Shared,
    Mutable,
    Viewed,
    Got,
    GotMutable,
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
                | TaggedVariant::CowOwned
                | TaggedVariant::TryLockPoisoned
                | TaggedVariant::TryLockWouldBlock
                | TaggedVariant::IpV4
                | TaggedVariant::IpV6
                | TaggedVariant::SocketV4
                | TaggedVariant::SocketV6
                | TaggedVariant::SeekStart
                | TaggedVariant::SeekEnd
                | TaggedVariant::SeekCurrent
                | TaggedVariant::ComponentPrefix
                | TaggedVariant::ComponentRootDir
                | TaggedVariant::ComponentCurDir
                | TaggedVariant::ComponentParentDir
                | TaggedVariant::ComponentNormal
                | TaggedVariant::PrefixVerbatim
                | TaggedVariant::PrefixVerbatimUnc
                | TaggedVariant::PrefixVerbatimDisk
                | TaggedVariant::PrefixDeviceNs
                | TaggedVariant::PrefixUnc
                | TaggedVariant::PrefixDisk
                | TaggedVariant::VarErrorNotPresent
                | TaggedVariant::VarErrorNotUnicode
                | TaggedVariant::FsTryLockError
                | TaggedVariant::FsTryLockWouldBlock
                | TaggedVariant::FromBytesInteriorNul
                | TaggedVariant::FromBytesNotNulTerminated,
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

/// The range a slice or text is indexed by.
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
    /// A pair of `Bound`s of `usize` held as a value, whose two ends are read.
    HeldBounds(&'ir Expression),
    /// A `RangeFrom`, a `RangeTo` or a `RangeToInclusive` held as a value, whose one end is read.
    Held(&'ir Expression, Shape),
    /// A `RangeFull` held as a value, which is evaluated and names the whole.
    HeldFull(&'ir Expression),
}

/// Which end a range with one end has.
pub(super) enum Shape {
    /// `start..`.
    From,
    /// `..end`.
    To,
    /// `..=end`.
    ToThrough,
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
            && let Some(range @ (Range::Bounded(..) | Range::HeldBounds(_))) = Range::of(operand)
        {
            return Some(range);
        }
        if let Type::Tuple(ends) = &index.ty
            && let [
                Type::Std(StdType::Bound, start),
                Type::Std(StdType::Bound, end),
            ] = ends.as_slice()
            && matches!(start.as_slice(), [Type::Int(_)])
            && matches!(end.as_slice(), [Type::Int(_)])
        {
            return Some(Range::HeldBounds(index));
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
        if let Type::Std(StdType::RangeFull, _) = &index.ty {
            return Some(Range::HeldFull(index));
        }
        let (shape, arguments) = if let Type::Std(StdType::RangeFrom, arguments) = &index.ty {
            (Shape::From, arguments)
        } else if let Type::Std(StdType::RangeTo, arguments) = &index.ty {
            (Shape::To, arguments)
        } else if let Type::Std(StdType::RangeToInclusive, arguments) = &index.ty {
            (Shape::ToThrough, arguments)
        } else {
            return None;
        };
        matches!(arguments.as_slice(), [Type::Int(_)]).then_some(Range::Held(index, shape))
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

    /// The runtime's name of the slice or the text at the range, and what the range holds that
    /// is evaluated, in order; none for `..`, which is the whole.
    pub(super) fn member(&self) -> Option<(&'static str, Vec<&'ir Expression>)> {
        Some(match self {
            Range::Between(start, end) => ("range", vec![*start, *end]),
            Range::Through(start, end) => ("through", vec![*start, *end]),
            Range::From(start) => ("from", vec![*start]),
            Range::To(end) => ("to", vec![*end]),
            Range::ToThrough(end) => ("through", vec![*end]),
            Range::Spanning(range) => ("within", vec![*range]),
            Range::SpanningThrough(range) => ("inclusive", vec![*range]),
            Range::Bounded(start, end) => (
                "bounded",
                start.value().into_iter().chain(end.value()).collect(),
            ),
            Range::HeldBounds(pair) => ("bounded", vec![*pair]),
            Range::Held(range, Shape::From) => ("from", vec![*range]),
            Range::Held(range, Shape::To) => ("to", vec![*range]),
            Range::Held(range, Shape::ToThrough) => ("through", vec![*range]),
            Range::Full | Range::HeldFull(_) => return None,
        })
    }

    /// What the runtime's member is handed of `values`, what `member` says is evaluated: a
    /// pair's ends as bounds, a held range's end read from it, and `..=end` as `0..=end`.
    fn arguments(
        &self,
        mut values: impl Iterator<Item = SwiftExpression>,
    ) -> Option<Vec<SwiftExpression>> {
        let zero = || SwiftExpression::Typed {
            literal: Literal::Integer {
                magnitude: 0,
                negative: false,
            },
            ty: SwiftType::named("Swift", &["UInt"]),
        };
        Some(match self {
            Range::Bounded(start, end) => vec![start.bound(&mut values)?, end.bound(&mut values)?],
            Range::HeldBounds(_) => {
                let pair = values.next()?;
                vec![pair.clone().member("0"), pair.member("1")]
            }
            Range::ToThrough(_) => vec![zero(), values.next()?],
            Range::Held(_, Shape::From) => vec![values.next()?.member("start")],
            Range::Held(_, Shape::To) => vec![values.next()?.member("end")],
            Range::Held(_, Shape::ToThrough) => vec![zero(), values.next()?.member("end")],
            Range::Between(..)
            | Range::Through(..)
            | Range::From(_)
            | Range::To(_)
            | Range::Full
            | Range::HeldFull(_)
            | Range::Spanning(_)
            | Range::SpanningThrough(_) => values.collect(),
        })
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// What the runtime's member of `range` is handed of `values`, what `member` says is
    /// evaluated: a held pair of bounds is read twice, so it is settled first.
    pub(super) fn range_arguments(
        &mut self,
        range: &Range<'ir>,
        values: impl Iterator<Item = SwiftExpression>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let values: Vec<SwiftExpression> = values
            .map(|value| match range {
                Range::HeldBounds(_) if !self.settled(&value) => self.spill(value, out),
                Range::HeldBounds(_)
                | Range::Between(..)
                | Range::Through(..)
                | Range::From(_)
                | Range::To(_)
                | Range::ToThrough(_)
                | Range::Full
                | Range::Spanning(_)
                | Range::SpanningThrough(_)
                | Range::Bounded(..)
                | Range::Held(..)
                | Range::HeldFull(_) => value,
            })
            .collect();
        range.arguments(values.into_iter())
    }

    /// The slice of `base` at the range `index`, borrowed as `lent` says: a shared one's `base`
    /// is what holds the elements, and a mutable one's a `&mut` of it. Either panics at
    /// `location`, the index's, where the range is out of bounds; `get` gives none.
    pub(super) fn sliced(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        lent: Lent,
        location: Option<SwiftExpression>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((indexed, element)) = Indexed::of(&base.ty) else {
            self.module.error(
                span,
                "rydshift: an index of what is no array, vector or slice",
            );
            return None;
        };
        let Some(range) = Range::of(index) else {
            self.module.error(
                span,
                "rydshift: an index of a slice by what is no range of positions",
            );
            return None;
        };
        let Some((member, bounds)) = range.member() else {
            let held = self.whole(base, &range, span, out)?;
            let slice = self.lent_slice(held, indexed, &base.ty, lent, span)?;
            return Some(match lent {
                Lent::Got | Lent::GotMutable => {
                    SwiftExpression::Implicit("some".to_owned()).call(vec![slice])
                }
                Lent::Shared | Lent::Mutable | Lent::Viewed => slice,
            });
        };
        let mut values = self
            .operands(std::iter::once(base).chain(bounds), out)?
            .into_iter();
        let Some(held) = values.next() else {
            self.module.error(span, "rydshift: an index with no base");
            return None;
        };
        let Some(arguments) = self.range_arguments(&range, values, out) else {
            self.module
                .error(span, "rydshift: an end of a range without its value");
            return None;
        };
        let slice = self.lent_slice(held, indexed, &base.ty, lent, span)?;
        let located = |arguments: Vec<SwiftExpression>, lowering: &Self| {
            let Some(location) = location.clone() else {
                lowering.module.error(
                    span,
                    "rydshift: a checked index without its caller location",
                );
                return None;
            };
            let mut handed: Vec<Argument> =
                arguments.into_iter().map(Argument::unlabelled).collect();
            handed.push(Argument {
                label: Some("at".to_owned()),
                value: location,
            });
            Some(handed)
        };
        Some(match lent {
            Lent::Shared => {
                let handed = located(std::iter::once(slice).chain(arguments).collect(), self)?;
                SwiftExpression::TypeName(Runtime::Slices.ty(vec![self.ty(element, span)?]))
                    .member(member)
                    .call_with(handed)
                    .tried()
            }
            Lent::Mutable | Lent::Viewed => slice
                .member(member)
                .call_with(located(arguments, self)?)
                .tried(),
            Lent::Got => {
                SwiftExpression::TypeName(Runtime::Slices.ty(vec![self.ty(element, span)?]))
                    .member(&super::got(member))
                    .call(std::iter::once(slice).chain(arguments).collect())
            }
            Lent::GotMutable => slice.member(&super::got(member)).call(arguments),
        })
    }

    /// The value of `base`, indexed by `range`, the whole of it: a `..` held as a value is
    /// evaluated after it, and gives nothing the index reads.
    pub(super) fn whole(
        &mut self,
        base: &'ir Expression,
        range: &Range<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Range::HeldFull(full) = range else {
            return self.value(base, out);
        };
        let mut values = self.operands([base, *full].into_iter(), out)?.into_iter();
        let (Some(held), Some(full)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a range",
            );
            return None;
        };
        let held = if self.settled(&held) {
            held
        } else {
            self.spill(held, out)
        };
        out.push(Statement::Assign {
            target: SwiftExpression::name("_"),
            value: full,
        });
        Some(held)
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
            Lent::Shared | Lent::Got => Some(indexed.slice(held)),
            // A vector's range is a window of every element it holds, and an array's of the
            // array, which keeps no place.
            Lent::Viewed => Some(match indexed {
                Indexed::Slice => held,
                Indexed::Vector => Runtime::MutSlice.value().call_labelled("vector", held),
                Indexed::Array => Runtime::MutSlice.value().call_labelled(
                    "array",
                    Runtime::RawPointers
                        .value()
                        .member("fixed")
                        .call(vec![held]),
                ),
            }),
            Lent::Mutable | Lent::GotMutable => {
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
