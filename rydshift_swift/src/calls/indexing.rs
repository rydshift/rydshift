//! Indexing: the element of an array, a vector or a slice at a position, checked to be in
//! bounds as Rust's indexing is, and the slice of one at a range, checked as Rust's `Index` of a
//! range checks it.

use rydshift_ir::call::CallItem;
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::std_item::{StdItem, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::translation::Bounds;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::changed_in_place;

/// What an index is lowered for: a value read, or a place written. An array is a Swift value,
/// so a write indexes its place where a read may index a copy.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    Read,
    Write,
}

/// What an array, a vector or a slice holds its elements in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Indexed {
    Array,
    Vector,
    Slice,
}

impl Indexed {
    fn of(ty: &Type) -> Option<(Indexed, &Type)> {
        match ty.peel_references() {
            Type::Array { element, .. } => Some((Indexed::Array, element)),
            Type::Std(StdType::Vec, arguments) => {
                arguments.first().map(|element| (Indexed::Vector, element))
            }
            Type::Slice(element) => Some((Indexed::Slice, element)),
            Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => None,
        }
    }

    /// The elements of `value` as a slice.
    fn slice(self, value: SwiftExpression) -> SwiftExpression {
        match self {
            Indexed::Array => SwiftExpression::Whole(Box::new(value)),
            Indexed::Vector => SwiftExpression::Whole(Box::new(value.member("elements"))),
            Indexed::Slice => value,
        }
    }
}

/// How text is sliced at a range: `index`, which panics where the range does not slice it, or
/// `get`, which gives none.
#[derive(Clone, Copy)]
pub(crate) enum TextSlice {
    Index,
    Get,
}

/// The runtime's `get` of text at the range its `index` is `member`: `getRange` of `range`.
fn got(member: &str) -> String {
    let mut name = "get".to_owned();
    let mut characters = member.chars();
    if let Some(first) = characters.next() {
        name.extend(first.to_uppercase());
        name.push_str(characters.as_str());
    }
    name
}

/// The bounds of a range a slice is indexed by.
enum Range<'ir> {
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
}

impl<'ir> Range<'ir> {
    /// The range `index` writes, where it is one written in place.
    fn of(index: &'ir Expression) -> Option<Range<'ir>> {
        // Where the integers a function takes cross is the TypeScript back end's to read.
        if let ExpressionKind::IntegerCrossing { value, .. } = &index.kind {
            return Range::of(value);
        }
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
}

impl<'ir> Lowering<'ir, '_> {
    /// The element of `base` at `index`, or the slice of it at `index`, a range.
    pub(crate) fn indexed(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        access: Access,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if let Type::Str | Type::Std(StdType::String, _) = base.ty.peel_references() {
            return self.text_sliced(base, index, TextSlice::Index, span, out);
        }
        let Some((indexed, element)) = Indexed::of(&base.ty) else {
            return self.module.unsupported(Some(span), "an index of this type");
        };
        if !matches!(index.ty.peel_references(), Type::Int(_)) {
            return self.sliced(base, indexed, element, index, span, out);
        }
        // The place of an array written, which evaluates nothing, is the array itself; anything
        // else is held, as the base is read again for its count.
        let (base, position) = if access == Access::Write && indexed == Indexed::Array {
            let place = self.place(base, out)?;
            (place, self.value(index, out)?)
        } else {
            let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
            let (Some(base), Some(position)) = (values.next(), values.next()) else {
                self.module.error(
                    span,
                    "rydshift: an index with other than a base and a position",
                );
                return None;
            };
            (self.spill(base, out), position)
        };
        let unchecked = self.module.decided(self.item).bounds == Bounds::Unchecked;
        if indexed == Indexed::Slice {
            if unchecked {
                let start = base.clone().member("startIndex");
                return Some(SwiftExpression::Subscript {
                    base: Box::new(base),
                    index: Box::new(SwiftExpression::Binary {
                        operator: "+",
                        lhs: Box::new(start),
                        rhs: Box::new(
                            SwiftExpression::TypeName(SwiftType::named("Swift", &["Int"]))
                                .call(vec![position]),
                        ),
                    }),
                });
            }
            let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
            return Some(
                SwiftExpression::TypeName(slices)
                    .member("element")
                    .call(vec![base, position])
                    .tried(),
            );
        }
        let elements = match indexed {
            Indexed::Vector => base.clone().member("elements"),
            Indexed::Array | Indexed::Slice => base.clone(),
        };
        let checked = if unchecked {
            SwiftExpression::TypeName(SwiftType::named("Swift", &["Int"])).call(vec![position])
        } else {
            Runtime::Bounds
                .value()
                .member("checked")
                .call(vec![position, elements.clone().member("count")])
                .tried()
        };
        let position = self.spill(checked, out);
        Some(SwiftExpression::Subscript {
            base: Box::new(elements),
            index: Box::new(position),
        })
    }

    /// The slice of `base`, which holds elements of `element`, at the range `index`.
    fn sliced(
        &mut self,
        base: &'ir Expression,
        indexed: Indexed,
        element: &Type,
        index: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(range) = Range::of(index) else {
            return self
                .module
                .unsupported(Some(span), "an index by this range");
        };
        let (member, bounds): (&str, Vec<&'ir Expression>) = match range {
            Range::Between(start, end) => ("range", vec![start, end]),
            Range::Through(start, end) => ("through", vec![start, end]),
            Range::From(start) => ("from", vec![start]),
            Range::To(end) => ("to", vec![end]),
            Range::ToThrough(end) => ("through", vec![end]),
            Range::Full => {
                let base = self.value(base, out)?;
                return Some(indexed.slice(base));
            }
        };
        let mut values = self
            .operands(std::iter::once(base).chain(bounds), out)?
            .into_iter();
        let Some(base) = values.next() else {
            self.module.error(span, "rydshift: an index with no base");
            return None;
        };
        let mut arguments = vec![indexed.slice(base)];
        // `..=end` is `0..=end`.
        if let Range::ToThrough(_) = range {
            arguments.push(SwiftExpression::Typed {
                literal: crate::swift::Literal::Integer {
                    magnitude: 0,
                    negative: false,
                },
                ty: SwiftType::named("Swift", &["UInt"]),
            });
        }
        arguments.extend(values);
        let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
        Some(
            SwiftExpression::TypeName(slices)
                .member(member)
                .call(arguments)
                .tried(),
        )
    }

    /// The text of `base`, a `str` or a `String`, at the range `index`, sliced at char boundaries
    /// as Rust's `SliceIndex<str>` is: by its `index`, which panics, or its `get`.
    pub(crate) fn text_sliced(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        slice: TextSlice,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(range) = Range::of(index) else {
            return self
                .module
                .unsupported(Some(span), "an index of text by this range");
        };
        // `..` is the whole text.
        let (member, bounds): (Option<&str>, Vec<&'ir Expression>) = match range {
            Range::Between(start, end) => (Some("range"), vec![start, end]),
            Range::Through(start, end) => (Some("through"), vec![start, end]),
            Range::From(start) => (Some("from"), vec![start]),
            Range::To(end) => (Some("to"), vec![end]),
            Range::ToThrough(end) => (Some("through"), vec![end]),
            Range::Full => (None, Vec::new()),
        };
        let owned = matches!(base.ty.peel_references(), Type::Std(StdType::String, _));
        let mut values = self
            .operands(std::iter::once(base).chain(bounds), out)?
            .into_iter();
        let Some(text) = values.next() else {
            self.module.error(span, "rydshift: an index with no base");
            return None;
        };
        let text = if owned { text.member("str") } else { text };
        let Some(member) = member else {
            return Some(match slice {
                TextSlice::Index => text,
                TextSlice::Get => {
                    SwiftExpression::TypeName(SwiftType::named("Swift", &["Optional"]))
                        .member("some")
                        .call(vec![text])
                }
            });
        };
        Some(match slice {
            TextSlice::Index => text.member(member).call(values.collect()).tried(),
            TextSlice::Get => text.member(&got(member)).call(values.collect()),
        })
    }

    /// A `&mut` of `place`, an element of a value of `ty`, which the program changes there.
    pub(crate) fn borrowed_place(
        &mut self,
        place: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some((Indexed::Array | Indexed::Vector, element)) = Indexed::of(ty) else {
            return self
                .module
                .unsupported(Some(span), "a mutable index of this type");
        };
        // A `&mut` of an object of the runtime's is the object.
        if changed_in_place(element) {
            return Some(place);
        }
        let element_type = self.ty(element, span)?;
        let written = self.fresh("written");
        Some(mut_ref(place, element_type, written))
    }
}
