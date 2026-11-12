//! The functions of a slice that cut it into runs: of a size counted from its end, between the
//! elements a predicate matches, where a predicate joins neighbours, and its first or last elements as an array of the length the
//! call's result names. Each run is a window of the slice, shared or changed in place.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum SliceRunsFunction {
        /// Runs of `size` elements counted from the end, the last given shorter where the length
        /// is not a multiple; the exact ones leave that short head.
        Rchunks = "core::slice::slice::rchunks",
        RchunksExact = "core::slice::slice::rchunks_exact",
        RchunksMut = "core::slice::slice::rchunks_mut",
        RchunksExactMut = "core::slice::slice::rchunks_exact_mut",
        /// The runs between the elements a predicate matches, which it is called on as the
        /// iterator is stepped, in Rust's order.
        Split = "core::slice::slice::split",
        SplitMut = "core::slice::slice::split_mut",
        Rsplit = "core::slice::slice::rsplit",
        RsplitMut = "core::slice::slice::rsplit_mut",
        Splitn = "core::slice::slice::splitn",
        SplitnMut = "core::slice::slice::splitn_mut",
        Rsplitn = "core::slice::slice::rsplitn",
        RsplitnMut = "core::slice::slice::rsplitn_mut",
        SplitInclusive = "core::slice::slice::split_inclusive",
        SplitInclusiveMut = "core::slice::slice::split_inclusive_mut",
        /// The runs whose neighbours a predicate joins, which it is handed in Rust's order.
        ChunkBy = "core::slice::slice::chunk_by",
        ChunkByMut = "core::slice::slice::chunk_by_mut",
        /// The first or last `N` elements as an array, where there are as many, and with what is
        /// left; and the whole slice as an array of its length.
        FirstChunk = "core::slice::slice::first_chunk",
        LastChunk = "core::slice::slice::last_chunk",
        SplitFirstChunk = "core::slice::slice::split_first_chunk",
        SplitLastChunk = "core::slice::slice::split_last_chunk",
        AsArray = "core::slice::slice::as_array",
    }
}

impl SliceRunsFunction {
    /// The name of the runtime's function that makes it, the same in each back end's runtime.
    pub const fn runtime_name(self) -> &'static str {
        match self {
            Self::Rchunks => "rchunks",
            Self::RchunksExact => "rchunksExact",
            Self::RchunksMut => "rchunksMut",
            Self::RchunksExactMut => "rchunksExactMut",
            Self::Split => "split",
            Self::SplitMut => "splitMut",
            Self::Rsplit => "rsplit",
            Self::RsplitMut => "rsplitMut",
            Self::Splitn => "splitn",
            Self::SplitnMut => "splitnMut",
            Self::Rsplitn => "rsplitn",
            Self::RsplitnMut => "rsplitnMut",
            Self::SplitInclusive => "splitInclusive",
            Self::SplitInclusiveMut => "splitInclusiveMut",
            Self::ChunkBy => "chunkBy",
            Self::ChunkByMut => "chunkByMut",
            Self::FirstChunk => "firstChunk",
            Self::LastChunk => "lastChunk",
            Self::SplitFirstChunk => "splitFirstChunk",
            Self::SplitLastChunk => "splitLastChunk",
            Self::AsArray => "asArray",
        }
    }

    /// What the call is made of besides the slice.
    pub const fn shape(self) -> RunsShape {
        match self {
            Self::Rchunks | Self::RchunksExact => RunsShape::Sized,
            Self::RchunksMut | Self::RchunksExactMut => RunsShape::SizedMut,
            Self::Split
            | Self::Rsplit
            | Self::Splitn
            | Self::Rsplitn
            | Self::SplitInclusive
            | Self::ChunkBy => RunsShape::Predicate,
            Self::SplitMut
            | Self::RsplitMut
            | Self::SplitnMut
            | Self::RsplitnMut
            | Self::SplitInclusiveMut
            | Self::ChunkByMut => RunsShape::PredicateMut,
            Self::FirstChunk
            | Self::LastChunk
            | Self::SplitFirstChunk
            | Self::SplitLastChunk
            | Self::AsArray => RunsShape::Chunk,
        }
    }
}

/// What a call of a `SliceRunsFunction` is handed besides its slice.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RunsShape {
    /// A run size, which must not be zero, of a shared slice.
    Sized,
    /// A run size, of a mutable slice.
    SizedMut,
    /// A predicate, its last operand, of a shared slice, after any count.
    Predicate,
    /// A predicate, of a mutable slice.
    PredicateMut,
    /// The length of the array its result holds.
    Chunk,
}
