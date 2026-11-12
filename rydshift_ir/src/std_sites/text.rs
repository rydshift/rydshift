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
    }
}
