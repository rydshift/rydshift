//! The functions of a slice that cut it into runs: of a size counted from its end, between the
//! elements a predicate matches, where a predicate joins neighbours, its first or last elements
//! as an array of the length the call's result names, all of it as arrays of that length, and a
//! slice of arrays as the elements they hold. Each run is a window of the slice, shared or
//! changed in place.

use crate::types::{ArrayLength, Type};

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
        /// The same of a mutable slice, each array lent as a window of it.
        FirstChunkMut = "core::slice::slice::first_chunk_mut",
        LastChunkMut = "core::slice::slice::last_chunk_mut",
        SplitFirstChunkMut = "core::slice::slice::split_first_chunk_mut",
        SplitLastChunkMut = "core::slice::slice::split_last_chunk_mut",
        AsMutArray = "core::slice::slice::as_mut_array",
        /// The slice as arrays of `N`, counted from its start or its end, and what is left over;
        /// an `N` of zero panics at the caller.
        AsChunks = "core::slice::slice::as_chunks",
        AsRchunks = "core::slice::slice::as_rchunks",
        AsChunksMut = "core::slice::slice::as_chunks_mut",
        AsRchunksMut = "core::slice::slice::as_rchunks_mut",
        /// A slice of arrays as the elements they hold, in order.
        AsFlattened = "core::slice::slice::as_flattened",
        AsFlattenedMut = "core::slice::slice::as_flattened_mut",
        /// What exact chunks leave over of the slice, at its end or at its start, lent shared by
        /// the iterator, or mutably by one that is given up.
        ChunksExactRemainder = "core::slice::iter::ChunksExact::remainder",
        RchunksExactRemainder = "core::slice::iter::RChunksExact::remainder",
        ChunksExactMutIntoRemainder = "core::slice::iter::ChunksExactMut::into_remainder",
        RchunksExactMutIntoRemainder = "core::slice::iter::RChunksExactMut::into_remainder",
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
            Self::FirstChunkMut => "firstChunkMut",
            Self::LastChunkMut => "lastChunkMut",
            Self::SplitFirstChunkMut => "splitFirstChunkMut",
            Self::SplitLastChunkMut => "splitLastChunkMut",
            Self::AsMutArray => "asMutArray",
            Self::AsChunks => "asChunks",
            Self::AsRchunks => "asRchunks",
            Self::AsChunksMut => "asChunksMut",
            Self::AsRchunksMut => "asRchunksMut",
            Self::AsFlattened => "asFlattened",
            Self::AsFlattenedMut => "asFlattenedMut",
            Self::ChunksExactRemainder | Self::RchunksExactRemainder => "chunksRemainder",
            Self::ChunksExactMutIntoRemainder | Self::RchunksExactMutIntoRemainder => {
                "chunksIntoRemainder"
            }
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
            | Self::AsArray
            | Self::AsChunks
            | Self::AsRchunks
            | Self::AsFlattened => RunsShape::Chunk,
            Self::FirstChunkMut
            | Self::LastChunkMut
            | Self::SplitFirstChunkMut
            | Self::SplitLastChunkMut
            | Self::AsMutArray
            | Self::AsChunksMut
            | Self::AsRchunksMut
            | Self::AsFlattenedMut => RunsShape::ChunkMut,
            Self::ChunksExactRemainder
            | Self::RchunksExactRemainder
            | Self::ChunksExactMutIntoRemainder
            | Self::RchunksExactMutIntoRemainder => RunsShape::Remainder,
        }
    }

    /// Whether it checks the length of the arrays it cuts the slice into, which panics where it is
    /// zero.
    pub const fn checks_length(self) -> bool {
        matches!(
            self,
            Self::AsChunks | Self::AsRchunks | Self::AsChunksMut | Self::AsRchunksMut
        )
    }

    /// The length of the arrays a call of a `Chunk` or `ChunkMut` shape makes or reads, of its
    /// result `output` and the slice `receiver` it is called on: the array its result holds,
    /// each array of the slice of them it gives, or each array of the slice of them it reads.
    pub fn array_length<'ty>(
        self,
        output: &'ty Type,
        receiver: &'ty Type,
    ) -> Option<&'ty ArrayLength> {
        // The arrays of a slice of them, which a result's tuple holds at `part`.
        let arrays_of = |ty: &'ty Type| {
            if let Type::Slice(element) = ty.peel_references()
                && let Type::Array { length, .. } = element.as_ref()
            {
                Some(length)
            } else {
                None
            }
        };
        let part = |position: usize| {
            if let Type::Tuple(parts) = output {
                parts.get(position).and_then(arrays_of)
            } else {
                None
            }
        };
        match self {
            Self::AsChunks | Self::AsChunksMut => part(0),
            Self::AsRchunks | Self::AsRchunksMut => part(1),
            Self::AsFlattened | Self::AsFlattenedMut => arrays_of(receiver),
            Self::FirstChunk
            | Self::LastChunk
            | Self::SplitFirstChunk
            | Self::SplitLastChunk
            | Self::AsArray
            | Self::FirstChunkMut
            | Self::LastChunkMut
            | Self::SplitFirstChunkMut
            | Self::SplitLastChunkMut
            | Self::AsMutArray => output.held_array_length(),
            Self::Rchunks
            | Self::RchunksExact
            | Self::RchunksMut
            | Self::RchunksExactMut
            | Self::Split
            | Self::SplitMut
            | Self::Rsplit
            | Self::RsplitMut
            | Self::Splitn
            | Self::SplitnMut
            | Self::Rsplitn
            | Self::RsplitnMut
            | Self::SplitInclusive
            | Self::SplitInclusiveMut
            | Self::ChunkBy
            | Self::ChunkByMut
            | Self::ChunksExactRemainder
            | Self::RchunksExactRemainder
            | Self::ChunksExactMutIntoRemainder
            | Self::RchunksExactMutIntoRemainder => None,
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
    /// The length of the arrays it makes or reads, of a shared slice.
    Chunk,
    /// The length of the arrays it lends, of a mutable slice.
    ChunkMut,
    /// Nothing: it is called on an iterator of exact chunks.
    Remainder,
}
