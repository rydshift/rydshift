/// `str`'s methods that read its bytes, as Rust's read them.
extension Str {
    /// `repeat`: the text `count` times over, whose length must not overflow, as `slice::repeat`
    /// checks it.
    public func `repeat`(_ count: Swift.UInt) throws(Panic) -> RustString {
        let (length, overflow) = Swift.UInt(bytes.count).multipliedReportingOverflow(by: count)
        guard !overflow, length <= Swift.UInt(Swift.Int.max) else {
            try Panics.raise("capacity overflow", at: StdLocations.current.slices.repeatCapacityOverflow)
        }
        // Empty text repeated any number of times is empty, which Rust's doubling reaches at once.
        guard !bytes.isEmpty else { return RustString(bytes: [], cap: 0) }
        var repeated: [UInt8] = []
        repeated.reserveCapacity(Swift.Int(length))
        for _ in 0..<count { repeated.append(contentsOf: bytes) }
        return RustString(bytes: repeated, cap: length)
    }

    /// `eq_ignore_ascii_case`: as long, and each byte equal once an ASCII capital is made small.
    public func eqIgnoreAsciiCase(_ other: Str) -> Swift.Bool {
        bytes.count == other.bytes.count
            && zip(bytes, other.bytes).allSatisfy { (pair: (UInt8, UInt8)) in
                Integer<UInt8>.eqIgnoreAsciiCase(pair.0, pair.1)
            }
    }

    /// `is_ascii`.
    public func isAscii() -> Swift.Bool {
        bytes.allSatisfy { (byte: UInt8) in Integer<UInt8>.isAscii(byte) }
    }

    /// `split_at`: the text before the byte `middle` and from it, which must be a char boundary.
    public func splitAt(_ middle: Swift.UInt) throws(Panic) -> (Str, Str) {
        guard let halves = splitAtChecked(middle) else {
            try sliceError(0, middle, at: StdLocations.current.text.strSplitAt)
        }
        return halves
    }

    /// `split_at_checked`.
    public func splitAtChecked(_ middle: Swift.UInt) -> (Str, Str)? {
        guard isCharBoundary(middle) else { return nil }
        return (between(0, middle), between(middle, length))
    }
}
