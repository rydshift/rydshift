/// Text sliced at byte positions, as Rust's `SliceIndex<str>` impls slice it: between two char
/// boundaries, and otherwise a panic as `slice_error_fail` writes it.
extension Str {
    var length: Swift.UInt { Swift.UInt(bytes.count) }

    /// The bytes from `start` to `end`, which are char boundaries in order.
    func between(_ start: Swift.UInt, _ end: Swift.UInt) -> Str {
        let base = bytes.startIndex
        return Str(bytes: bytes[(base + Swift.Int(start))..<(base + Swift.Int(end))])
    }

    /// `&s[start..end]`.
    public func range(_ start: Swift.UInt, _ end: Swift.UInt, at location: Location) throws(Panic) -> Str {
        guard start <= end && isCharBoundary(start) && isCharBoundary(end) else {
            try sliceError(start, end, at: location)
        }
        return between(start, end)
    }

    /// `&s[start..]`.
    public func from(_ start: Swift.UInt, at location: Location) throws(Panic) -> Str {
        try range(start, length, at: location)
    }

    /// `&s[..end]`.
    public func to(_ end: Swift.UInt, at location: Location) throws(Panic) -> Str {
        try range(0, end, at: location)
    }

    /// `&s[start..=end]`: `start..end + 1` where `end` is before the end, and otherwise a panic of
    /// the range as written.
    public func through(
        _ start: Swift.UInt, _ end: Swift.UInt, at location: Location
    ) throws(Panic) -> Str {
        guard end < length else { try sliceError(start, end, at: location) }
        return try range(start, end + 1, at: location)
    }

    /// `&s[..=end]`.
    public func through(_ end: Swift.UInt, at location: Location) throws(Panic) -> Str {
        try through(0, end, at: location)
    }

    /// `slice_error_fail`: why `begin..end` does not slice the text.
    func sliceError(_ begin: Swift.UInt, _ end: Swift.UInt, at location: Location) throws(Panic) -> Never {
        let length = self.length
        if begin > length { try Panics.raise("start byte index \(begin) is out of bounds for string of length \(length)", at: location) }
        if end > length { try Panics.raise("end byte index \(end) is out of bounds for string of length \(length)", at: location) }
        if begin > end { try Panics.raise("byte range starts at \(begin) but ends at \(end)", at: location) }
        for (which, index) in [("start", begin), ("end", end)] where !isCharBoundary(index) {
            // The `char` the index is inside, and where its bytes are.
            var floor = index
            while !isCharBoundary(floor) { floor -= 1 }
            var ceil = index
            while !isCharBoundary(ceil) { ceil += 1 }
            let scalar = Swift.String(decoding: between(floor, ceil).bytes, as: UTF8.self).unicodeScalars.first ?? " "
            let quoted = Swift.String(decoding: Char.escapedDebug(scalar, quote: "'"), as: UTF8.self)
            try Panics.raise("\(which) byte index \(index) is not a char boundary; it is inside '\(quoted)' (bytes \(floor)..\(ceil) of string)", at: location)
        }
        try Panics.raise("end byte index \(end) is out of bounds for string of length \(length)", at: location)
    }
}

extension RustString {
    /// `String::remove`: the `char` that starts at `index`, taken out of the text, which
    /// `&self[index..]` checks first.
    public func remove(_ index: Swift.UInt, at location: Location) throws(Panic) -> Unicode.Scalar {
        let rest = try str.from(index, at: location)
        guard let removed = Swift.String(decoding: rest.bytes, as: UTF8.self).unicodeScalars.first else {
            try Panics.raise("cannot remove a char from the end of a string", at: location)
        }
        let start = Swift.Int(index)
        bytes.removeSubrange(start..<(start + Char.utf8(removed).count))
        return removed
    }
}

/// `str::get` at a range: the text between two char boundaries, or none.
extension Str {
    public func getRange(_ start: Swift.UInt, _ end: Swift.UInt) -> Str? {
        start <= end && isCharBoundary(start) && isCharBoundary(end) ? between(start, end) : nil
    }

    public func getFrom(_ start: Swift.UInt) -> Str? { getRange(start, length) }

    public func getTo(_ end: Swift.UInt) -> Str? { getRange(0, end) }

    /// `start..=end`, none where `end` is `usize::MAX`.
    public func getThrough(_ start: Swift.UInt, _ end: Swift.UInt) -> Str? {
        end == .max ? nil : getRange(start, end + 1)
    }

    public func getThrough(_ end: Swift.UInt) -> Str? { getThrough(0, end) }
}
