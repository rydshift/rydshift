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
    RangeFull,
    PhantomData,
    PollReady,
    PollPending,
    /// `Entry::Occupied` of a map's entry: the entry itself, which holds a pair.
    EntryOccupied(CollectionKind),
    /// `Entry::Vacant`: the entry itself, which holds the key it was made with.
    EntryVacant(CollectionKind),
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
        if ty == StdType::RangeFull && variant == "RangeFull" {
            return Some(Self::RangeFull);
        }
        if ty == StdType::PhantomData && variant == "PhantomData" {
            return Some(Self::PhantomData);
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
                "Ready" => Some(Self::PollReady),
                "Pending" => Some(Self::PollPending),
                _ => None,
            };
        }
        None
    }
}
