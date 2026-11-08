/// `join` of a slice of text by text, as `Join<&str> for [S]` joins it, and `concat`.
extension Str {
    /// `[&str]::join`.
    public static func join(_ parts: ArraySlice<Str>, _ separator: Str) throws(Panic) -> RustString {
        try joined(parts.map { (part: Str) in part.bytes }, separator)
    }

    /// `[String]::join`.
    public static func join(_ parts: ArraySlice<RustString>, _ separator: Str) throws(Panic)
        -> RustString
    {
        try joined(parts.map { (part: RustString) in part.bytes[...] }, separator)
    }

    /// `[S]::join` where `S: Borrow<str>`.
    public static func joinBorrowed<Part, Borrowing: BorrowWitness>(
        _ parts: ArraySlice<Part>, _ separator: Str, _ borrowing: Borrowing.Type
    ) throws(Panic) -> RustString where Borrowing.Value == Part, Borrowing.Borrowed == Str {
        var borrowed: [ArraySlice<UInt8>] = []
        for part in parts { borrowed.append(try Borrowing.borrow(part).bytes) }
        return try joined(borrowed, separator)
    }

    /// `[&str]::concat`, which joins the parts by no text.
    public static func concat(_ parts: ArraySlice<Str>) throws(Panic) -> RustString {
        try join(parts, Str(bytes: []))
    }

    /// `[String]::concat`.
    public static func concat(_ parts: ArraySlice<RustString>) throws(Panic) -> RustString {
        try join(parts, Str(bytes: []))
    }

    /// `[S]::concat` where `S: Borrow<str>`.
    public static func concatBorrowed<Part, Borrowing: BorrowWitness>(
        _ parts: ArraySlice<Part>, _ borrowing: Borrowing.Type
    ) throws(Panic) -> RustString where Borrowing.Value == Part, Borrowing.Borrowed == Str {
        try joinBorrowed(parts, Str(bytes: []), borrowing)
    }

    /// `join_generic_copy`: the joined length, which panics where it passes `usize::MAX` and as
    /// the buffer's capacity overflows, then the first part, and each after it behind the
    /// separator.
    static func joined(_ parts: [ArraySlice<UInt8>], _ separator: Str) throws(Panic) -> RustString {
        guard let first = parts.first else { return RustString() }
        let rest = parts.dropFirst()
        var (reserved, overflowed) = Swift.UInt(separator.bytes.count)
            .multipliedReportingOverflow(by: Swift.UInt(rest.count))
        for part in parts where !overflowed {
            (reserved, overflowed) = reserved.addingReportingOverflow(Swift.UInt(part.count))
        }
        if overflowed {
            fatalError("rydshift: the byte lengths of live strings overflow usize")
        }
        guard reserved <= Swift.UInt(Swift.Int.max) else {
            try Panics.raise("capacity overflow", at: StdLocations.current.collections.capacityOverflow)
        }
        var bytes: [UInt8] = []
        bytes.reserveCapacity(Swift.Int(reserved))
        bytes.append(contentsOf: first)
        for part in rest {
            bytes.append(contentsOf: separator.bytes)
            bytes.append(contentsOf: part)
        }
        return RustString(bytes: bytes, cap: reserved)
    }
}
