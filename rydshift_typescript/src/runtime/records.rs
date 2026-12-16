//! Names used by generated runtime records.

use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::std_item::traits::ViewTrait;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordParameter {
    Left,
    Right,
    Value,
    Formatter,
    Iterator,
    Index,
    /// The codecs a call of the program's hands an impl's own `fold` or `try_fold`.
    FoldCodecs,
}

impl RecordParameter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Value => "value",
            Self::Formatter => "formatter",
            Self::Iterator => "iterator",
            Self::Index => "index",
            Self::FoldCodecs => "foldCodecs",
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
    DefaultStr,
    Fmt,
    PartialEq,
    PartialOrd,
    Ord,
    Hash,
    /// `AsRef` and `Borrow`, which read the value the borrow reaches.
    AsRef,
    Borrow,
    /// `AsFd`, which lends the descriptor of the value the borrow reaches.
    AsFd,
    /// `Clone` of a shared borrow, which is the borrow itself.
    CloneShared,
    /// `PartialEq` and `PartialOrd` of a shared borrow: the value's, called at the borrow's site.
    SharedPartialEq,
    SharedPartialOrd,
    /// The same of a shared borrow held as the `Ref` of its place, which is read through.
    PlacedPartialEq,
    PlacedPartialOrd,
    /// The traits of writing, reading and seeking, whose record of a place of the borrow reaches
    /// the borrow.
    FmtWrite,
    IoWrite,
    IoRead,
    BufRead,
    /// `BufRead` as the runtime takes it, without the record of `Read` a bound by it holds.
    BufReadAlone,
    Seek,
    /// `Future`, whose `poll` takes the place of the borrow that polls.
    Future,
    /// `Future` of a pin of a pointer of the program's, polled through its `DerefMut`.
    PinnedFuture,
    /// `Hasher` of a borrow of a borrow, which hands the hasher's record what the borrow reaches.
    BorrowedHasher,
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
            (StdTrait::View(ViewTrait::AsRef), Self::AsRef),
            (StdTrait::View(ViewTrait::Borrow), Self::Borrow),
            (StdTrait::Descriptor(DescriptorTrait::AsFd), Self::AsFd),
        ]
        .into_iter()
        .find(|(candidate, _)| trait_id == TraitId::Std(*candidate))
        .map(|(_, method)| method)
    }

    /// The function for `Future` or a trait of writing, reading or seeking, whose methods write to
    /// the place they are lent.
    pub fn of_place(trait_id: TraitId) -> Option<Self> {
        [
            (StdTrait::FmtWrite, Self::FmtWrite),
            (StdTrait::IoWrite, Self::IoWrite),
            (StdTrait::IoRead, Self::IoRead),
            (StdTrait::BufRead, Self::BufRead),
            (StdTrait::Seek, Self::Seek),
            (StdTrait::Future, Self::Future),
        ]
        .into_iter()
        .find(|(candidate, _)| trait_id == TraitId::Std(*candidate))
        .map(|(_, method)| method)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DefaultStr => "defaultStr",
            Self::Fmt => "fmt",
            Self::PartialEq => "partialEq",
            Self::PartialOrd => "partialOrd",
            Self::Ord => "ord",
            Self::Hash => "hash",
            Self::AsRef => "asRef",
            Self::Borrow => "borrow",
            Self::AsFd => "asFd",
            Self::CloneShared => "cloneShared",
            Self::SharedPartialEq => "sharedPartialEq",
            Self::SharedPartialOrd => "sharedPartialOrd",
            Self::PlacedPartialEq => "placedPartialEq",
            Self::PlacedPartialOrd => "placedPartialOrd",
            Self::FmtWrite => "fmtWrite",
            Self::IoWrite => "ioWrite",
            Self::IoRead => "ioRead",
            Self::BufRead => "bufRead",
            Self::BufReadAlone => "bufReadAlone",
            Self::Seek => "seek",
            Self::Future => "future",
            Self::PinnedFuture => "pinnedFuture",
            Self::BorrowedHasher => "borrowedHasher",
        }
    }
}

/// The functions of `Hasher` that make the runtime's hasher of a hasher of the program's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HasherForwarding {
    Of,
    /// For the default exact number-or-bigint pointer-sized representation.
    OfHybrid,
    /// For a program whose `isize` and `usize` are bigints, which its impl's methods take.
    OfWide,
    /// Takes the program's hasher back out of its runtime wrapper.
    Original,
    Dynamic,
    DynamicHybrid,
    DynamicWide,
    /// The record of `Hasher` of a hasher of the runtime's.
    Record,
}

impl HasherForwarding {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Of => "of",
            Self::OfHybrid => "ofHybrid",
            Self::OfWide => "ofWide",
            Self::Original => "original",
            Self::Dynamic => "dynamic",
            Self::DynamicHybrid => "dynamicHybrid",
            Self::DynamicWide => "dynamicWide",
            Self::Record => "record",
        }
    }

    /// The one for a crate that holds `isize` and `usize` as `holding` says.
    pub const fn held(holding: crate::decisions::IntegerHolding) -> Self {
        match holding {
            crate::decisions::IntegerHolding::Exact => Self::OfHybrid,
            crate::decisions::IntegerHolding::Number => Self::Of,
            crate::decisions::IntegerHolding::Bigint => Self::OfWide,
        }
    }

    pub const fn dynamic(holding: crate::decisions::IntegerHolding) -> Self {
        match holding {
            crate::decisions::IntegerHolding::Exact => Self::DynamicHybrid,
            crate::decisions::IntegerHolding::Number => Self::Dynamic,
            crate::decisions::IntegerHolding::Bigint => Self::DynamicWide,
        }
    }
}
