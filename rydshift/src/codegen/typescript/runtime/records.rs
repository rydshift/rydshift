//! Names used by generated runtime records.

use crate::ir::call::TraitId;
use crate::ir::std_item::StdTrait;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordParameter {
    Left,
    Right,
    Value,
    Formatter,
    Iterator,
}

impl RecordParameter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Value => "value",
            Self::Formatter => "formatter",
            Self::Iterator => "iterator",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AssertKind {
    Eq,
    Ne,
    Match,
}

impl AssertKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "Eq",
            Self::Ne => "Ne",
            Self::Match => "Match",
        }
    }
}

/// A function of the runtime's `RefRecord`: the record of a reference object from the record
/// of what it holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefRecordMethod {
    Fmt,
    PartialEq,
    PartialOrd,
    Ord,
    Hash,
    /// `Clone` of a shared borrow, which is the borrow itself.
    CloneShared,
}

impl RefRecordMethod {
    /// The function for a trait whose methods read their operands. None for a trait whose
    /// record does not take the reference itself.
    pub fn of(trait_id: TraitId) -> Option<Self> {
        if let TraitId::Std(StdTrait::Fmt(_)) = trait_id {
            return Some(Self::Fmt);
        }
        [
            (StdTrait::PartialEq, Self::PartialEq),
            (StdTrait::PartialOrd, Self::PartialOrd),
            (StdTrait::Ord, Self::Ord),
            (StdTrait::Hash, Self::Hash),
        ]
        .into_iter()
        .find(|(candidate, _)| trait_id == TraitId::Std(*candidate))
        .map(|(_, method)| method)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fmt => "fmt",
            Self::PartialEq => "partialEq",
            Self::PartialOrd => "partialOrd",
            Self::Ord => "ord",
            Self::Hash => "hash",
            Self::CloneShared => "cloneShared",
        }
    }
}
