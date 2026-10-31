extension Str {
    /// `lines`: the text split after each `\n`, each line without its `\n`, or its `\r\n`. A last
    /// line the text ends without a `\n` is a line as it is, and an empty text has none. It
    /// knows nothing of how many are left, as Rust's `SplitInclusive` does not.
    public func lines() -> Listed<Str> {
        var found: [Str] = []
        var start = bytes.startIndex
        for index in bytes.indices where bytes[index] == 0x0A {
            let end = index > start && bytes[index - 1] == 0x0D ? index - 1 : index
            found.append(Str(bytes: bytes[start..<end]))
            start = index + 1
        }
        if start < bytes.endIndex { found.append(Str(bytes: bytes[start...])) }
        return Listed(found, counted: false)
    }
}
