//! Values of the standard library's structs and enums: their fields, building them, and the
//! patterns that take them apart.

use rydshift_ir::body::MoveSite;
use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::expression::{Expression, ExpressionKind, StdField};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use super::path_patterns::path_variant;
use super::standard_names::{
    assert_kind_condition, comparison, memory_ordering_case, multicast_scope,
    named_variant_condition, ordering_case, tagged_members, variant_name,
};
use crate::body::Lowering;
use crate::body::patterns::Matched;
use crate::calls::fmt::alignment_case;
use crate::runtime::{Concurrency, Runtime};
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
        // An erased assertion's place is the `Owning` it is, whose `function` a write replaces
        // in place, or which is the owning callable itself.
        if *field == StdField::AssertUnwindSafeValue
            && crate::types::erased_assertion(base.ty.peel_references())
            && let Type::Std(StdType::AssertUnwindSafe, held) = base.ty.peel_references()
            && let Some(held) = held.first()
        {
            Some(if self.module.is_owning(held) {
                place
            } else if crate::types::is_pointer(held) {
                self.owning_pointer_place(place, held, expression.span, out)?
            } else {
                place.member("function")
            })
        } else if *field == StdField::AssertUnwindSafeValue {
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
            // A bound, a `Cow`, a `SeekFrom`, a path's component and its prefix are the runtime's
            // enums, whose cases are Rust's variants.
            StdConstructor::Tagged(
                variant @ (TaggedVariant::BoundIncluded
                | TaggedVariant::BoundExcluded
                | TaggedVariant::BoundUnbounded
                | TaggedVariant::CowBorrowed
                | TaggedVariant::CowOwned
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
                | TaggedVariant::FromBytesNotNulTerminated),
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
            StdConstructor::AssertUnwindSafe
                if let Some(made) = crate::types::asserted::asserted_pointer(ty, &values) =>
            {
                Some(made)
            }
            StdConstructor::Reverse
            | StdConstructor::AssertUnwindSafe
            | StdConstructor::SendError
            | StdConstructor::RangeFull => {
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(values))
            }
            StdConstructor::Process(held) => self.made_process(*held, fields, values, ty, span),
            // An entry's variant holds the entry itself, which the runtime's entry is.
            StdConstructor::EntryOccupied(_) | StdConstructor::EntryVacant(_) => {
                values.into_iter().next()
            }
            StdConstructor::Alignment(align) => {
                Some(Runtime::Alignment.value().member(alignment_case(*align)))
            }
            StdConstructor::AtomicOrdering(ordering) => Some(
                Runtime::Concurrency(Concurrency::AtomicOrdering)
                    .value()
                    .member(memory_ordering_case(*ordering)),
            ),
            StdConstructor::IoErrorKind(kind) => Some(variant_name(kind.name())),
            StdConstructor::FpCategory(category) => Some(variant_name(category.name())),
            StdConstructor::IntErrorKind(kind) => Some(variant_name(kind.name())),
            StdConstructor::Delimiter(delimiter) => Some(variant_name(delimiter.name())),
            StdConstructor::Spacing(spacing) => Some(variant_name(spacing.name())),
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
            Tys::new(Vec::new())
        };
        if let StdConstructor::Tagged(variant) = constructor
            && let Some(index) = path_variant(*variant)
        {
            return self.path_pattern(*variant, index, fields, place, span, matched);
        }
        if let StdConstructor::Process(held) = constructor {
            return self.process_pattern(*held, fields, place, span, matched);
        }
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
                let Some((case, held)) = tagged_members(*variant) else {
                    self.module
                        .error(span, "rydshift: a pattern of a variant of no runtime enum");
                    return None;
                };
                let held_type = match variant {
                    TaggedVariant::CowBorrowed => {
                        arguments.first().map(|borrowed| Type::Reference {
                            mutable: false,
                            pointee: Ty::new(borrowed.clone()),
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
                        Some(Type::Std(StdType::PoisonError, arguments.clone()))
                    }
                    TaggedVariant::SeekStart => Some(Type::Int(IntType::U64)),
                    TaggedVariant::SeekEnd | TaggedVariant::SeekCurrent => {
                        Some(Type::Int(IntType::I64))
                    }
                    // Taken apart by their own patterns, before.
                    TaggedVariant::ComponentPrefix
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
                    | TaggedVariant::FromBytesNotNulTerminated => None,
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
            StdConstructor::Reverse | StdConstructor::SendError => {
                (None, Some(place.member("_0")), arguments.first().cloned())
            }
            StdConstructor::Wrapping | StdConstructor::Saturating => {
                (None, Some(place), arguments.first().cloned())
            }
            StdConstructor::AssertUnwindSafe => (
                None,
                Some(self.module.asserted_field(
                    place,
                    &Type::Std(StdType::AssertUnwindSafe, arguments.clone()),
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
                        Runtime::Concurrency(Concurrency::AtomicOrdering)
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
                    rhs: Box::new(variant_name(kind.name())),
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
                Some(named_variant_condition(place, category.name())),
                None,
                None,
            ),
            StdConstructor::Delimiter(delimiter) => (
                Some(named_variant_condition(place, delimiter.name())),
                None,
                None,
            ),
            StdConstructor::Spacing(spacing) => (
                Some(named_variant_condition(place, spacing.name())),
                None,
                None,
            ),
            StdConstructor::AssertEq => (Some(assert_kind_condition(place, "==")), None, None),
            StdConstructor::AssertNe => (Some(assert_kind_condition(place, "!=")), None, None),
            StdConstructor::AssertMatch => {
                (Some(assert_kind_condition(place, "matches")), None, None)
            }
            // Taken apart field by field, before.
            StdConstructor::Process(_) => (None, None, None),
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
    Some(Type::Std(entry, Tys::new(arguments.to_vec())))
}

/// `field` of `value`, of `ty`: its stored member or its lowered representation.
fn field_of(
    codegen: &crate::SwiftCodegen<'_>,
    value: SwiftExpression,
    field: StdField,
    ty: &Type,
) -> SwiftExpression {
    match field {
        StdField::MaybeUninitValue => SwiftExpression::Forced(Box::new(value)),
        StdField::AssertUnwindSafeValue => codegen.asserted_field(value, ty.peel_references()),
        StdField::RangeStart
        | StdField::RangeEnd
        | StdField::ReverseValue
        | StdField::WrappingValue
        | StdField::SaturatingValue
        | StdField::SendErrorValue
        | StdField::OutputStatus
        | StdField::OutputStdout
        | StdField::OutputStderr
        | StdField::ChildStdin
        | StdField::ChildStdout
        | StdField::ChildStderr
        | StdField::CellValue
        | StdField::TransparentValue
        | StdField::StreamInner => match std_field_member(field) {
            Some(member) => value.member(member),
            None => value,
        },
    }
}

/// The member of the runtime's type that holds `field`: a wrapper's value, or a range's end. A
/// `Wrapping` or a `Saturating` has none: Swift holds it as the integer it holds, and a
/// `MaybeUninit` as an optional.
pub(crate) fn std_field_member(field: StdField) -> Option<&'static str> {
    match field {
        StdField::RangeStart => Some("start"),
        StdField::RangeEnd => Some("end"),
        StdField::ReverseValue | StdField::AssertUnwindSafeValue | StdField::SendErrorValue => {
            Some("_0")
        }
        StdField::WrappingValue
        | StdField::SaturatingValue
        | StdField::MaybeUninitValue
        | StdField::TransparentValue => None,
        StdField::CellValue => Some("value"),
        StdField::StreamInner => Some("inner"),
        StdField::OutputStatus => Some("status"),
        StdField::ChildStdin => Some("stdin"),
        StdField::OutputStdout | StdField::ChildStdout => Some("stdout"),
        StdField::OutputStderr | StdField::ChildStderr => Some("stderr"),
    }
}
