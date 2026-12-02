sites! {
    /// A panic site used by the text runtime family.
    pub enum TextSite {
        CharToDigitRadix,
        CharFromDigitRadix,
        StrSplitAt,
        DebugMap,
        PrintStdout,
        PrintStderr,
        StringFormat,
        StringDisplay,
        DebugStructFieldsFinish,
        PrintFormatterError,
        IoWriteAllSlice,
        IoWriteFmtFormatterError,
        /// `BufRead::consume` of a byte slice past its end.
        SliceBufReadConsume,
        /// `Take`'s read of a reader that says it read more than it was handed room for.
        IoTakeLimit,
        /// `BufReader::stream_position`'s `expect` of an inner position past what it read ahead.
        BufReaderStreamPosition,
        /// `IoSlice::advance` and `IoSliceMut::advance` past the buffer's end.
        IoSliceAdvance,
        IoSliceMutAdvance,
        /// `IoSlice::advance_slices` and `IoSliceMut::advance_slices` past every buffer's end.
        IoSlicesAdvance,
        IoSlicesMutAdvance,
        /// A reader's read past its buffer: `read_to_end`'s probe of 32 bytes, `read_buf`'s
        /// default advance of its cursor, and `read_exact`'s default.
        IoReadProbe,
        IoReadBufAdvance,
        /// `BorrowedCursor::append` of more than the cursor has room for.
        BorrowedCursorAppend,
        /// `BorrowedCursor::with_unfilled_buf` whose closure replaced the buffer it was lent.
        BorrowedCursorUnfilledBufReplaced,
        IoReadExactSlice,
        /// A writer's write past its buffer: `BufWriter`'s flush and `LineWriter`'s write.
        BufWriterFlushConsumed,
        LineWriterShimTail,
        /// `BufReader::peek` of more bytes than its buffer holds.
        BufReaderPeekCapacity,
        /// `PathBuf::set_extension` and `add_extension` of an extension with a separator.
        PathValidateExtension,
        /// An `OsStr` cut where it is no boundary: `OsString::truncate`, `OsStr::split_at`, and
        /// `OsStr::slice_encoded_bytes` at either end, whose range is checked first.
        OsStringTruncateBoundary,
        OsStrSplitAtBoundary,
        OsStrSliceRange,
        OsStrSliceStart,
        OsStrSliceEnd,
        /// `char::encode_utf8` into a buffer shorter than the character's encoding.
        CharEncodeUtf8,
    }
}
