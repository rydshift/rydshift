//! What an iterator's record carries of the methods its impl writes its own of.

/// A method of `Iterator` an impl may write its own of, which a record hands where it does: what
/// takes the iterator, `count` and `last`, and `nth`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IteratorOverride {
    Count,
    Last,
    Nth,
    /// `advance_by`, which Rust's `nth` steps past what it skips by.
    AdvanceBy,
    /// `fold`, which Rust's other defaults run through.
    Fold,
    /// `try_fold`, which Rust's short-circuiting defaults run through.
    TryFold,
    /// `try_for_each`, whose closure and result are short-circuiting as `try_fold`'s are.
    TryForEach,
    /// `try_find`, the same.
    TryFind,
    /// `try_reduce`, the same.
    TryReduce,
    /// A provided consumer of one closure or one index, which the runtime's calls in place of
    /// the default wherever the call is made.
    Consumer(OwnConsumer),
}

/// The provided consumers of one closure or one index an impl may write its own of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OwnConsumer {
    Any,
    All,
    Find,
    Rfind,
    Position,
    Rposition,
    ForEach,
    Reduce,
    MaxBy,
    MinBy,
    NthBack,
    FindMap,
}

impl OwnConsumer {
    pub const ALL: [Self; 12] = [
        Self::Any,
        Self::All,
        Self::Find,
        Self::Rfind,
        Self::Position,
        Self::Rposition,
        Self::ForEach,
        Self::Reduce,
        Self::MaxBy,
        Self::MinBy,
        Self::NthBack,
        Self::FindMap,
    ];

    /// The method's name in Rust.
    pub const fn rust_name(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::All => "all",
            Self::Find => "find",
            Self::Rfind => "rfind",
            Self::Position => "position",
            Self::Rposition => "rposition",
            Self::ForEach => "for_each",
            Self::Reduce => "reduce",
            Self::MaxBy => "max_by",
            Self::MinBy => "min_by",
            Self::NthBack => "nth_back",
            Self::FindMap => "find_map",
        }
    }

    /// The member of the record.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::All => "all",
            Self::Find => "find",
            Self::Rfind => "rfind",
            Self::Position => "position",
            Self::Rposition => "rposition",
            Self::ForEach => "forEach",
            Self::Reduce => "reduce",
            Self::MaxBy => "maxBy",
            Self::MinBy => "minBy",
            Self::NthBack => "nthBack",
            Self::FindMap => "findMap",
        }
    }
}

impl IteratorOverride {
    pub const ALL: [Self; 21] = [
        Self::Count,
        Self::Last,
        Self::Nth,
        Self::AdvanceBy,
        Self::Fold,
        Self::TryFold,
        Self::TryForEach,
        Self::TryFind,
        Self::TryReduce,
        Self::Consumer(OwnConsumer::Any),
        Self::Consumer(OwnConsumer::All),
        Self::Consumer(OwnConsumer::Find),
        Self::Consumer(OwnConsumer::Rfind),
        Self::Consumer(OwnConsumer::Position),
        Self::Consumer(OwnConsumer::Rposition),
        Self::Consumer(OwnConsumer::ForEach),
        Self::Consumer(OwnConsumer::Reduce),
        Self::Consumer(OwnConsumer::MaxBy),
        Self::Consumer(OwnConsumer::MinBy),
        Self::Consumer(OwnConsumer::NthBack),
        Self::Consumer(OwnConsumer::FindMap),
    ];

    /// The method's name in Rust.
    pub const fn rust_name(self) -> &'static str {
        match self {
            Self::TryFold => "try_fold",
            Self::TryForEach => "try_for_each",
            Self::TryFind => "try_find",
            Self::TryReduce => "try_reduce",
            Self::AdvanceBy => "advance_by",
            Self::Consumer(consumer) => consumer.rust_name(),
            Self::Count | Self::Last | Self::Nth | Self::Fold => self.as_str(),
        }
    }

    /// The member of the record, which is the method's name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Last => "last",
            Self::Nth => "nth",
            Self::Fold => "fold",
            Self::TryFold => "tryFold",
            Self::TryForEach => "tryForEach",
            Self::TryFind => "tryFind",
            Self::TryReduce => "tryReduce",
            Self::AdvanceBy => "advanceBy",
            Self::Consumer(consumer) => consumer.as_str(),
        }
    }
}
