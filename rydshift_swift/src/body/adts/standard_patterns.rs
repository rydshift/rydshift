//! The patterns that take apart values of the standard library's structs and enums.

use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use super::path_patterns::path_variant;
use super::standard::entry_held;
use super::standard_names::{
    assert_kind_condition, memory_ordering_case, multicast_scope, named_variant_condition,
    ordering_case, tagged_members, variant_name,
};
use crate::body::Lowering;
use crate::body::addressed_references::unplaced_slice;
use crate::body::patterns::Matched;
use crate::calls::fmt::alignment_case;
use crate::runtime::{Concurrency, Runtime};
use crate::swift::Expression as SwiftExpression;

impl<'ir> Lowering<'ir, '_> {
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
                let lent = held_type.as_ref().is_some_and(|held| {
                    *variant == TaggedVariant::CowBorrowed && self.module.held_reference(held)
                });
                let payload = held.map(|member| place.clone().member(member));
                (
                    Some(place.member(case)),
                    // A `Cow` holds a borrowed slice as the slice, which has no place there.
                    if lent && matches!(arguments.first(), Some(Type::Slice(_))) {
                        payload.map(unplaced_slice)
                    } else {
                        payload
                    },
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
            StdConstructor::IntErrorKind(kind) => (
                Some(named_variant_condition(place, kind.name())),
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
