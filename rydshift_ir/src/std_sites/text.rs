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
    }
}
