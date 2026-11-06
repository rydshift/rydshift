extension RustString {
    /// `String::from_utf8_lossy`: the bytes as text, each run `Utf8Chunks` finds is no character
    /// written as U+FFFD, and so is an incomplete one they end with. Text that is all valid is
    /// borrowed, so the string made of it is as long as it; any other is pushed piece by piece
    /// into a string made with room for the bytes, as Rust's is.
    public static func fromUtf8Lossy(_ bytes: ArraySlice<UInt8>) throws(Panic) -> RustString {
        guard Str.utf8Error(bytes) != nil else {
            return RustString(bytes: Array(bytes), cap: Swift.UInt(bytes.count))
        }
        let written = RustString(bytes: [], cap: Swift.UInt(bytes.count))
        var rest = bytes
        while let error = Str.utf8Error(rest) {
            let valid = Swift.Int(error.upTo)
            try written.pushStr(Str(bytes: rest.prefix(valid)))
            try written.pushStr(Str("\u{FFFD}"))
            let invalid = error.errorLen().map { (length: Swift.UInt) in Swift.Int(length) } ?? rest.count - valid
            rest = rest.dropFirst(valid + invalid)
        }
        try written.pushStr(Str(bytes: rest))
        return written
    }
}
