//! The names of the runtime's members a standard value and its pattern read: the members of a
//! tagged enum, the cases of `Ordering`, of `AtomicOrdering` and of `Ipv6MulticastScope`, a failed
//! comparison's kind, and the enums held by their variant's name.

use rydshift_ir::constructor::kinds::MulticastScope;
use rydshift_ir::constructor::{MemoryOrdering, StdConstructor, TaggedVariant};

use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;

/// The members of the runtime's enum of `variant`: whether a value is the variant, and what it
/// holds where it holds a value.
pub(super) fn tagged_members(
    variant: TaggedVariant,
) -> Option<(&'static str, Option<&'static str>)> {
    Some(match variant {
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
        // A path's component and prefix compare their variant instead (`path_patterns.rs`).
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
        | TaggedVariant::FromBytesNotNulTerminated => return None,
    })
}

/// `text`, the comparison of a failed `assert_eq!`, `assert_ne!` or `assert_matches!`.
pub(super) fn comparison(text: &str) -> SwiftExpression {
    SwiftExpression::Typed {
        literal: crate::swift::Literal::String(text.to_owned()),
        ty: crate::swift::Type::named("Swift", &["StaticString"]),
    }
}

/// Whether `value`, a failed comparison's kind, names `text`.
pub(super) fn assert_kind_condition(value: SwiftExpression, text: &str) -> SwiftExpression {
    SwiftExpression::Binary {
        operator: "==",
        lhs: Box::new(value.member("description")),
        rhs: Box::new(SwiftExpression::Literal(crate::swift::Literal::String(
            text.to_owned(),
        ))),
    }
}

/// The case of the runtime's `Ordering` that `constructor`, one of `Ordering`'s, is.
pub(super) fn ordering_case(constructor: &StdConstructor) -> Option<&'static str> {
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
        | StdConstructor::SendError
        | StdConstructor::RangeFull
        | StdConstructor::PhantomData
        | StdConstructor::FmtError
        | StdConstructor::Tagged(_)
        | StdConstructor::EntryOccupied(_)
        | StdConstructor::EntryVacant(_)
        | StdConstructor::AtomicOrdering(_)
        | StdConstructor::MulticastScope(_)
        | StdConstructor::IoErrorKind(_)
        | StdConstructor::FpCategory(_)
        | StdConstructor::IntErrorKind(_)
        | StdConstructor::Delimiter(_)
        | StdConstructor::Spacing(_)
        | StdConstructor::Process(_) => None,
    }
}

/// The case of the runtime's `Ipv6MulticastScope` that `scope` is, named as Rust's variant.
pub(super) fn multicast_scope(scope: MulticastScope) -> SwiftExpression {
    Runtime::Ipv6MulticastScope.value().member(scope.name())
}

/// A variant of an enum of the standard library's held by the name Rust writes for it: an
/// `FpCategory`, a `Delimiter` or a `Spacing`.
pub(super) fn variant_name(name: &str) -> SwiftExpression {
    SwiftExpression::Typed {
        literal: crate::swift::Literal::String(name.to_owned()),
        ty: crate::swift::Type::named("Swift", &["String"]),
    }
}

/// Whether `place`, an enum held by its variant's name, is the variant `name`.
pub(super) fn named_variant_condition(place: SwiftExpression, name: &str) -> SwiftExpression {
    SwiftExpression::Binary {
        operator: "==",
        lhs: Box::new(place),
        rhs: Box::new(variant_name(name)),
    }
}

/// The case of the runtime's `AtomicOrdering` that `ordering` is, named as Rust's variant.
pub(super) fn memory_ordering_case(ordering: MemoryOrdering) -> &'static str {
    match ordering {
        MemoryOrdering::Relaxed => "Relaxed",
        MemoryOrdering::Release => "Release",
        MemoryOrdering::Acquire => "Acquire",
        MemoryOrdering::AcqRel => "AcqRel",
        MemoryOrdering::SeqCst => "SeqCst",
    }
}
