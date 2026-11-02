extension RustString {
    /// `drain`: the text the range names, which must start and end where a `char` does, given
    /// up at once as its `char`s.
    public func drain<Bounds: SliceBounds>(_ range: Bounds, at location: Location) throws(Panic) -> Chars {
        let positions = try range.positions(bytes.count, at: location)
        guard str.isCharBoundary(Swift.UInt(positions.lowerBound)) else {
            try Panics.raise("assertion failed: self.is_char_boundary(start)", at: location)
        }
        guard str.isCharBoundary(Swift.UInt(positions.upperBound)) else {
            try Panics.raise("assertion failed: self.is_char_boundary(end)", at: location)
        }
        let taken = Array(bytes[positions])
        bytes.removeSubrange(positions)
        return Chars(Str(bytes: taken[...]))
    }
}
