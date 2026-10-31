extension RustString {
    /// `String::from_utf8_lossy`: the bytes as text, each run `Utf8Chunks` finds is no character
    /// written as U+FFFD, and so is an incomplete one they end with.
    public static func fromUtf8Lossy(_ bytes: ArraySlice<UInt8>) -> RustString {
        var written: [UInt8] = []
        var rest = bytes
        while let error = Str.utf8Error(rest) {
            let valid = Swift.Int(error.upTo)
            written.append(contentsOf: rest.prefix(valid))
            written.append(contentsOf: [0xEF, 0xBF, 0xBD])
            let invalid = error.errorLen().map { (length: Swift.UInt) in Swift.Int(length) } ?? rest.count - valid
            rest = rest.dropFirst(valid + invalid)
        }
        written.append(contentsOf: rest)
        return RustString(bytes: written)
    }
}
