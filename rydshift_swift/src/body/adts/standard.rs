//! Values of the standard library's structs and enums: their fields, building them, and the
//! patterns that take them apart.

use rydshift_ir::body::MoveSite;
use rydshift_ir::constructor::{
    FpCategory, IoErrorKind, MemoryOrdering, MulticastScope, StdConstructor, TaggedVariant,
};
use rydshift_ir::expression::{Expression, ExpressionKind, StdField};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::body::Lowering;
use crate::body::patterns::Matched;
use crate::calls::fmt::alignment_case;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// `base.field`, a field of a struct of the standard library's read as a value: a part of a
    /// local that moves out on its own moves here.
    pub(crate) fn std_field(
        &mut self,
        base: &'ir Expression,
        field: StdField,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let read = field_of(self.module, self.value(base, out)?, field, &base.ty);
        self.mark_moved_parts(MoveSite::Evaluated(span), span, out)?;
        Some(read)
    }

    /// The place of `expression`, a field of a struct of the standard library's, as an
    /// assignment's target.
    pub(crate) fn std_field_place(
        &mut self,
        expression: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ExpressionKind::StdField { base, field } = &expression.kind else {
            self.module.error(
                expression.span,
                "rydshift: a field step of what is no field of the standard library's",
            );
            return None;
        };
        let place = self.place(base, out)?;
        if *field == StdField::AssertUnwindSafeValue {
            self.module
                .asserted_field_place(place, &base.ty, expression.span)
        } else {
            Some(field_of(self.module, place, *field, &base.ty))
        }
    }

    /// A value of a type of the standard library built by `constructor`.
    pub(crate) fn construct_std(
        &mut self,
        constructor: &StdConstructor,
        fields: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(fields.iter(), out)?;
        let case = |name: &str, values: Vec<SwiftExpression>, lowering: &mut Self| {
            let swift_type = lowering.ty(ty, span)?;
            let case = SwiftExpression::TypeName(swift_type).member(name);
            Some(if values.is_empty() {
                case
            } else {
                case.call(values)
            })
        };
        match constructor {
            StdConstructor::OptionSome => case("some", values, self),
            StdConstructor::OptionNone => case("none", values, self),
            StdConstructor::ResultOk => case("ok", values, self),
            StdConstructor::ResultErr => case("err", values, self),
            StdConstructor::Tagged(TaggedVariant::PollReady) => case("ready", values, self),
            StdConstructor::Tagged(TaggedVariant::PollPending) => case("pending", values, self),
            StdConstructor::Tagged(TaggedVariant::TryLockPoisoned) => {
                case("poisoned", values, self)
            }
            StdConstructor::Tagged(TaggedVariant::TryLockWouldBlock) => {
                case("wouldBlock", values, self)
            }
            StdConstructor::Tagged(TaggedVariant::IpV4 | TaggedVariant::SocketV4) => {
                case("v4", values, self)
            }
            StdConstructor::Tagged(TaggedVariant::IpV6 | TaggedVariant::SocketV6) => {
                case("v6", values, self)
            }
            // A bound, a `Cow` and a `SeekFrom` are the runtime's enums, whose cases are Rust's
            // variants.
            StdConstructor::Tagged(
                variant @ (TaggedVariant::BoundIncluded
                | TaggedVariant::BoundExcluded
                | TaggedVariant::BoundUnbounded
                | TaggedVariant::CowBorrowed
                | TaggedVariant::CowOwned
                | TaggedVariant::SeekStart
                | TaggedVariant::SeekEnd
                | TaggedVariant::SeekCurrent),
            ) => case(variant.tag(), values, self),
            StdConstructor::PhantomData => {
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(Vec::new()))
            }
            StdConstructor::FmtError => Some(Runtime::FmtError.value().call(Vec::new())),
            StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater => Some(
                Runtime::Ordering
                    .value()
                    .member(ordering_case(constructor)?),
            ),
            // A failed comparison's kind is the comparison, as its message writes it.
            StdConstructor::AssertEq => Some(comparison("==")),
            StdConstructor::AssertNe => Some(comparison("!=")),
            StdConstructor::AssertMatch => Some(comparison("matches")),
            // A `Wrapping` or a `Saturating` is the integer it holds.
            StdConstructor::Wrapping | StdConstructor::Saturating => values.into_iter().next(),
            StdConstructor::Reverse
            | StdConstructor::AssertUnwindSafe
            | StdConstructor::RangeFull => {
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(values))
            }
            // An entry's variant holds the entry itself, which the runtime's entry is.
            StdConstructor::EntryOccupied(_) | StdConstructor::EntryVacant(_) => {
                values.into_iter().next()
            }
            StdConstructor::Alignment(align) => {
                Some(Runtime::Alignment.value().member(alignment_case(*align)))
            }
            StdConstructor::AtomicOrdering(ordering) => Some(
                Runtime::AtomicOrdering
                    .value()
                    .member(memory_ordering_case(*ordering)),
            ),
            StdConstructor::IoErrorKind(kind) => Some(error_kind(*kind)),
            StdConstructor::FpCategory(category) => Some(fp_category(*category)),
            StdConstructor::MulticastScope(scope) => Some(multicast_scope(*scope)),
        }
    }

    /// What a pattern of a type of the standard library's asks of `place`, a value of `ty`.
    pub(crate) fn std_pattern(
        &mut self,
        constructor: &StdConstructor,
        fields: &'ir [(usize, Pattern)],
        ty: &Type,
        place: SwiftExpression,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        let arguments = if let Type::Std(_, arguments) = ty.peel_references() {
            arguments.clone()
        } else {
            Vec::new()
        };
        let nil = || SwiftExpression::Literal(crate::swift::Literal::Nil);
        let (condition, payload, payload_type) = match constructor {
            StdConstructor::OptionSome => (
                Some(SwiftExpression::Binary {
                    operator: "!=",
                    lhs: Box::new(place.clone()),
                    rhs: Box::new(nil()),
                }),
                Some(SwiftExpression::Forced(Box::new(place))),
                arguments.first().cloned(),
            ),
            StdConstructor::OptionNone => (
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(nil()),
                }),
                None,
                None,
            ),
            StdConstructor::ResultOk => (
                Some(place.clone().member("isOk")),
                Some(place.member("okValue")),
                arguments.first().cloned(),
            ),
            StdConstructor::ResultErr => (
                Some(SwiftExpression::Prefix {
                    operator: "!",
                    operand: Box::new(place.clone().member("isOk")),
                }),
                Some(place.member("errValue")),
                arguments.get(1).cloned(),
            ),
            // A poll, a bound and a `Cow` are the runtime's enums, which say what case each is
            // and give what it holds; a borrowed `Cow` holds a borrow.
            StdConstructor::Tagged(variant) => {
                let (case, held) = tagged_members(*variant);
                let held_type = match variant {
                    TaggedVariant::CowBorrowed => {
                        arguments.first().map(|borrowed| Type::Reference {
                            mutable: false,
                            pointee: Box::new(borrowed.clone()),
                        })
                    }
                    TaggedVariant::CowOwned => arguments.get(1).cloned(),
                    TaggedVariant::IpV4 | TaggedVariant::SocketV4 => arguments.first().cloned(),
                    TaggedVariant::IpV6 | TaggedVariant::SocketV6 => arguments.get(1).cloned(),
                    TaggedVariant::BoundIncluded
                    | TaggedVariant::BoundExcluded
                    | TaggedVariant::BoundUnbounded
                    | TaggedVariant::PollReady
                    | TaggedVariant::PollPending
                    | TaggedVariant::TryLockWouldBlock => arguments.first().cloned(),
                    TaggedVariant::TryLockPoisoned => {
                        Some(Type::Std(StdType::PoisonError, arguments.to_vec()))
                    }
                    TaggedVariant::SeekStart => Some(Type::Int(IntType::U64)),
                    TaggedVariant::SeekEnd | TaggedVariant::SeekCurrent => {
                        Some(Type::Int(IntType::I64))
                    }
                };
                (
                    Some(place.clone().member(case)),
                    held.map(|member| place.member(member)),
                    held_type,
                )
            }
            // An entry's variant holds the entry itself, which says whether it holds a pair.
            StdConstructor::EntryOccupied(map) => (
                Some(place.clone().member("isOccupied")),
                Some(place),
                entry_held(*map, EntryVariant::Occupied, &arguments),
            ),
            StdConstructor::EntryVacant(map) => (
                Some(SwiftExpression::Prefix {
                    operator: "!",
                    operand: Box::new(place.clone().member("isOccupied")),
                }),
                Some(place),
                entry_held(*map, EntryVariant::Vacant, &arguments),
            ),
            // Each wrapper is a struct of the value it holds.
            StdConstructor::Reverse => (None, Some(place.member("_0")), arguments.first().cloned()),
            StdConstructor::Wrapping | StdConstructor::Saturating => {
                (None, Some(place), arguments.first().cloned())
            }
            StdConstructor::AssertUnwindSafe => (
                None,
                Some(self.module.asserted_field(
                    place,
                    &Type::Std(StdType::AssertUnwindSafe, arguments.to_vec()),
                )),
                arguments.first().cloned(),
            ),
            StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater => (
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(
                        Runtime::Ordering
                            .value()
                            .member(ordering_case(constructor)?),
                    ),
                }),
                None,
                None,
            ),
            // A struct of no fields: its one value is every value of its type.
            StdConstructor::FmtError | StdConstructor::PhantomData | StdConstructor::RangeFull => {
                return Some(());
            }
            StdConstructor::Alignment(align) => (
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(Runtime::Alignment.value().member(alignment_case(*align))),
                }),
                None,
                None,
            ),
            StdConstructor::AtomicOrdering(ordering) => (
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(
                        Runtime::AtomicOrdering
                            .value()
                            .member(memory_ordering_case(*ordering)),
                    ),
                }),
                None,
                None,
            ),
            StdConstructor::IoErrorKind(kind) => (
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(error_kind(*kind)),
                }),
                None,
                None,
            ),
            StdConstructor::MulticastScope(scope) => (
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(multicast_scope(*scope)),
                }),
                None,
                None,
            ),
            StdConstructor::FpCategory(category) => (
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(place),
                    rhs: Box::new(fp_category(*category)),
                }),
                None,
                None,
            ),
            StdConstructor::AssertEq => (Some(assert_kind_condition(place, "==")), None, None),
            StdConstructor::AssertNe => (Some(assert_kind_condition(place, "!=")), None, None),
            StdConstructor::AssertMatch => {
                (Some(assert_kind_condition(place, "matches")), None, None)
            }
        };
        if let Some(condition) = condition {
            matched.condition(condition);
        }
        for (_, pattern) in fields {
            let (Some(payload), Some(payload_type)) = (payload.clone(), payload_type.clone())
            else {
                self.module.error(
                    span,
                    "rydshift: a pattern of a payload its variant does not hold",
                );
                return None;
            };
            self.pattern(pattern, payload, &payload_type, span, matched)?;
        }
        Some(())
    }
}

/// The type of the entry that the variant `variant` of an entry of a map of `map`, of the type
/// arguments `arguments`, holds: the entry itself, as that variant's entry type.
pub(in crate::body) fn entry_held(
    map: CollectionKind,
    variant: EntryVariant,
    arguments: &[Type],
) -> Option<Type> {
    let entry = match map {
        CollectionKind::HashMap => StdType::HashEntry(variant),
        CollectionKind::BTreeMap => StdType::BTreeEntry(variant),
        CollectionKind::HashSet
        | CollectionKind::BTreeSet
        | CollectionKind::VecDeque
        | CollectionKind::BinaryHeap
        | CollectionKind::LinkedList => return None,
    };
    Some(Type::Std(entry, arguments.to_vec()))
}

/// `field` of `value`, of `ty`: its stored member or its lowered representation.
fn field_of(
    codegen: &crate::SwiftCodegen<'_>,
    value: SwiftExpression,
    field: StdField,
    ty: &Type,
) -> SwiftExpression {
    match field {
        StdField::AssertUnwindSafeValue => codegen.asserted_field(value, ty.peel_references()),
        StdField::RangeStart
        | StdField::RangeEnd
        | StdField::ReverseValue
        | StdField::WrappingValue
        | StdField::SaturatingValue => match std_field_member(field) {
            Some(member) => value.member(member),
            None => value,
        },
    }
}

/// The member of the runtime's type that holds `field`: a wrapper's value, or a range's end. A
/// `Wrapping` or a `Saturating` has none: Swift holds it as the integer it holds.
pub(in crate::body) fn std_field_member(field: StdField) -> Option<&'static str> {
    match field {
        StdField::RangeStart => Some("start"),
        StdField::RangeEnd => Some("end"),
        StdField::ReverseValue | StdField::AssertUnwindSafeValue => Some("_0"),
        StdField::WrappingValue | StdField::SaturatingValue => None,
    }
}

/// The members of the runtime's enum of `variant`: whether a value is the variant, and what it
/// holds where it holds a value.
fn tagged_members(variant: TaggedVariant) -> (&'static str, Option<&'static str>) {
    match variant {
        TaggedVariant::PollReady => ("isReady", Some("readyValue")),
        TaggedVariant::PollPending => ("isPending", None),
        TaggedVariant::BoundIncluded => ("isIncluded", Some("includedValue")),
        TaggedVariant::BoundExcluded => ("isExcluded", Some("excludedValue")),
        TaggedVariant::BoundUnbounded => ("isUnbounded", None),
        TaggedVariant::CowBorrowed => ("isBorrowed", Some("borrowedValue")),
        TaggedVariant::CowOwned => ("isOwned", Some("ownedValue")),
        TaggedVariant::TryLockPoisoned => ("isPoisoned", Some("poisonedValue")),
        TaggedVariant::TryLockWouldBlock => ("isWouldBlock", None),
        TaggedVariant::IpV4 | TaggedVariant::SocketV4 => ("isV4", Some("v4Value")),
        TaggedVariant::IpV6 | TaggedVariant::SocketV6 => ("isV6", Some("v6Value")),
        TaggedVariant::SeekStart => ("isStart", Some("startValue")),
        TaggedVariant::SeekEnd => ("isEnd", Some("endValue")),
        TaggedVariant::SeekCurrent => ("isCurrent", Some("currentValue")),
    }
}

/// `text`, the comparison of a failed `assert_eq!`, `assert_ne!` or `assert_matches!`.
fn comparison(text: &str) -> SwiftExpression {
    SwiftExpression::Typed {
        literal: crate::swift::Literal::String(text.to_owned()),
        ty: crate::swift::Type::named("Swift", &["StaticString"]),
    }
}

/// Whether `value`, a failed comparison's kind, names `text`.
fn assert_kind_condition(value: SwiftExpression, text: &str) -> SwiftExpression {
    SwiftExpression::Binary {
        operator: "==",
        lhs: Box::new(value.member("description")),
        rhs: Box::new(SwiftExpression::Literal(crate::swift::Literal::String(
            text.to_owned(),
        ))),
    }
}

/// The case of the runtime's `Ordering` that `constructor`, one of `Ordering`'s, is.
fn ordering_case(constructor: &StdConstructor) -> Option<&'static str> {
    match constructor {
        StdConstructor::OrderingLess => Some("Less"),
        StdConstructor::OrderingEqual => Some("Equal"),
        StdConstructor::OrderingGreater => Some("Greater"),
        StdConstructor::OptionSome
        | StdConstructor::OptionNone
        | StdConstructor::ResultOk
        | StdConstructor::ResultErr
        | StdConstructor::Alignment(_)
        | StdConstructor::AssertEq
        | StdConstructor::AssertNe
        | StdConstructor::AssertMatch
        | StdConstructor::Reverse
        | StdConstructor::Wrapping
        | StdConstructor::Saturating
        | StdConstructor::AssertUnwindSafe
        | StdConstructor::RangeFull
        | StdConstructor::PhantomData
        | StdConstructor::FmtError
        | StdConstructor::Tagged(_)
        | StdConstructor::EntryOccupied(_)
        | StdConstructor::EntryVacant(_)
        | StdConstructor::AtomicOrdering(_)
        | StdConstructor::MulticastScope(_)
        | StdConstructor::IoErrorKind(_)
        | StdConstructor::FpCategory(_) => None,
    }
}

/// An `io::ErrorKind`, held by the name Rust writes for it.
fn error_kind(kind: IoErrorKind) -> SwiftExpression {
    SwiftExpression::Typed {
        literal: crate::swift::Literal::String(kind.name().to_owned()),
        ty: crate::swift::Type::named("Swift", &["String"]),
    }
}

/// The case of the runtime's `Ipv6MulticastScope` that `scope` is, named as Rust's variant.
fn multicast_scope(scope: MulticastScope) -> SwiftExpression {
    Runtime::Ipv6MulticastScope.value().member(scope.name())
}

/// An `FpCategory`, held by the name Rust writes for it.
fn fp_category(category: FpCategory) -> SwiftExpression {
    SwiftExpression::Typed {
        literal: crate::swift::Literal::String(category.name().to_owned()),
        ty: crate::swift::Type::named("Swift", &["String"]),
    }
}

/// The case of the runtime's `AtomicOrdering` that `ordering` is, named as Rust's variant.
fn memory_ordering_case(ordering: MemoryOrdering) -> &'static str {
    match ordering {
        MemoryOrdering::Relaxed => "Relaxed",
        MemoryOrdering::Release => "Release",
        MemoryOrdering::Acquire => "Acquire",
        MemoryOrdering::AcqRel => "AcqRel",
        MemoryOrdering::SeqCst => "SeqCst",
    }
}
