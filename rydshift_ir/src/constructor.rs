//! The constructors of the standard library's types that the IR builds and matches by name.

use super::format::Align;
use super::std_item::collection::CollectionKind;
use super::std_item::{EntryVariant, StdType};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StdConstructor {
    OptionNone,
    OptionSome,
    ResultOk,
    ResultErr,
    OrderingLess,
    OrderingEqual,
    OrderingGreater,
    /// A variant of `fmt::Alignment`.
    Alignment(Align),
    AssertEq,
    AssertNe,
    AssertMatch,
    Reverse,
    /// `num::Wrapping(value)`.
    Wrapping,
    /// `num::Saturating(value)`.
    Saturating,
    AssertUnwindSafe,
    RangeFull,
    PhantomData,
    /// `fmt::Error`.
    FmtError,
    /// A variant of a standard enum the runtime holds as a tagged object.
    Tagged(TaggedVariant),
    /// `Entry::Occupied` of a map's entry: the entry itself, which holds a pair.
    EntryOccupied(CollectionKind),
    /// `Entry::Vacant`: the entry itself, which holds the key it was made with.
    EntryVacant(CollectionKind),
    /// A variant of `sync::atomic::Ordering`.
    AtomicOrdering(MemoryOrdering),
}

/// How an atomic access is ordered among the others: a variant of `sync::atomic::Ordering`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MemoryOrdering {
    Relaxed,
    Release,
    Acquire,
    AcqRel,
    SeqCst,
}

impl StdConstructor {
    pub fn parse(ty: StdType, variant: &str) -> Option<Self> {
        if ty == StdType::Option {
            return match variant {
                "None" => Some(Self::OptionNone),
                "Some" => Some(Self::OptionSome),
                _ => None,
            };
        }
        if ty == StdType::Result {
            return match variant {
                "Ok" => Some(Self::ResultOk),
                "Err" => Some(Self::ResultErr),
                _ => None,
            };
        }
        if ty == StdType::Ordering {
            return match variant {
                "Less" => Some(Self::OrderingLess),
                "Equal" => Some(Self::OrderingEqual),
                "Greater" => Some(Self::OrderingGreater),
                _ => None,
            };
        }
        if ty == StdType::AtomicOrdering {
            return match variant {
                "Relaxed" => Some(Self::AtomicOrdering(MemoryOrdering::Relaxed)),
                "Release" => Some(Self::AtomicOrdering(MemoryOrdering::Release)),
                "Acquire" => Some(Self::AtomicOrdering(MemoryOrdering::Acquire)),
                "AcqRel" => Some(Self::AtomicOrdering(MemoryOrdering::AcqRel)),
                "SeqCst" => Some(Self::AtomicOrdering(MemoryOrdering::SeqCst)),
                _ => None,
            };
        }
        if ty == StdType::Alignment {
            return match variant {
                "Left" => Some(Self::Alignment(Align::Left)),
                "Right" => Some(Self::Alignment(Align::Right)),
                "Center" => Some(Self::Alignment(Align::Center)),
                _ => None,
            };
        }
        if ty == StdType::AssertKind {
            return match variant {
                "Eq" => Some(Self::AssertEq),
                "Ne" => Some(Self::AssertNe),
                "Match" => Some(Self::AssertMatch),
                _ => None,
            };
        }
        if ty == StdType::Reverse && variant == "Reverse" {
            return Some(Self::Reverse);
        }
        if ty == StdType::Wrapping && variant == "Wrapping" {
            return Some(Self::Wrapping);
        }
        if ty == StdType::Saturating && variant == "Saturating" {
            return Some(Self::Saturating);
        }
        if ty == StdType::AssertUnwindSafe && variant == "AssertUnwindSafe" {
            return Some(Self::AssertUnwindSafe);
        }
        if ty == StdType::RangeFull && variant == "RangeFull" {
            return Some(Self::RangeFull);
        }
        if ty == StdType::PhantomData && variant == "PhantomData" {
            return Some(Self::PhantomData);
        }
        if ty == StdType::FmtError && variant == "Error" {
            return Some(Self::FmtError);
        }
        let map = match ty {
            StdType::HashEntry(EntryVariant::Entry) => Some(CollectionKind::HashMap),
            StdType::BTreeEntry(EntryVariant::Entry) => Some(CollectionKind::BTreeMap),
            _ => None,
        };
        if let Some(map) = map {
            return match variant {
                "Occupied" => Some(Self::EntryOccupied(map)),
                "Vacant" => Some(Self::EntryVacant(map)),
                _ => None,
            };
        }
        if ty == StdType::Poll {
            return match variant {
                "Ready" => Some(Self::Tagged(TaggedVariant::PollReady)),
                "Pending" => Some(Self::Tagged(TaggedVariant::PollPending)),
                _ => None,
            };
        }
        if ty == StdType::Cow {
            return match variant {
                "Borrowed" => Some(Self::Tagged(TaggedVariant::CowBorrowed)),
                "Owned" => Some(Self::Tagged(TaggedVariant::CowOwned)),
                _ => None,
            };
        }
        if ty == StdType::Bound {
            return match variant {
                "Included" => Some(Self::Tagged(TaggedVariant::BoundIncluded)),
                "Excluded" => Some(Self::Tagged(TaggedVariant::BoundExcluded)),
                "Unbounded" => Some(Self::Tagged(TaggedVariant::BoundUnbounded)),
                _ => None,
            };
        }
        None
    }
}

/// A variant of a standard enum the runtime holds as an object tagged with the variant's name,
/// which holds what the variant holds at `0`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TaggedVariant {
    PollReady,
    PollPending,
    BoundIncluded,
    BoundExcluded,
    BoundUnbounded,
    CowBorrowed,
    CowOwned,
}

impl TaggedVariant {
    /// The name the runtime tags a value of the variant with.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::PollReady => "Ready",
            Self::PollPending => "Pending",
            Self::BoundIncluded => "Included",
            Self::BoundExcluded => "Excluded",
            Self::BoundUnbounded => "Unbounded",
            Self::CowBorrowed => "Borrowed",
            Self::CowOwned => "Owned",
        }
    }

    /// Whether the variant holds a value.
    pub const fn holds(self) -> bool {
        match self {
            Self::PollReady
            | Self::BoundIncluded
            | Self::BoundExcluded
            | Self::CowBorrowed
            | Self::CowOwned => true,
            Self::PollPending | Self::BoundUnbounded => false,
        }
    }

    /// The variants of `ty` that hold a value it drops, where its values are tagged: a `Cow`
    /// drops what it owns and not what it borrows.
    pub fn holding(ty: StdType) -> &'static [Self] {
        if ty == StdType::Poll {
            &[Self::PollReady]
        } else if ty == StdType::Bound {
            &[Self::BoundIncluded, Self::BoundExcluded]
        } else if ty == StdType::Cow {
            &[Self::CowOwned]
        } else {
            &[]
        }
    }

    /// Which of the type arguments of `ty` is the type of the value it drops: the owned type of
    /// a `Cow`, the first of any other.
    pub fn held_argument(ty: StdType) -> usize {
        usize::from(ty == StdType::Cow)
    }
}

#[cfg(test)]
mod tests {
    use super::{MemoryOrdering, StdConstructor};
    use crate::std_item::StdType;

    #[test]
    fn an_atomic_ordering_is_known_by_its_variant() {
        assert_eq!(
            StdConstructor::parse(StdType::AtomicOrdering, "SeqCst"),
            Some(StdConstructor::AtomicOrdering(MemoryOrdering::SeqCst))
        );
        assert_eq!(StdConstructor::parse(StdType::Ordering, "Relaxed"), None);
        assert_eq!(StdConstructor::parse(StdType::AtomicOrdering, "Less"), None);
    }
}
