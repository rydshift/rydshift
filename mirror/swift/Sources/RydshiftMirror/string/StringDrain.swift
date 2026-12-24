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

extension RustString {
    /// `replace_range`: the text the range names, which must start and end where a `char` does,
    /// replaced by `replaceWith`, room for what it adds reserved before it is spliced in.
    public func replaceRange<Bounds: SliceBounds>(
        _ range: Bounds, _ replaceWith: Str, at location: Location
    ) throws(Panic) {
        let positions = try range.positions(bytes.count, at: location)
        guard str.isCharBoundary(Swift.UInt(positions.lowerBound)) else {
            try Panics.raise("start of range should be a character boundary", at: location)
        }
        guard str.isCharBoundary(Swift.UInt(positions.upperBound)) else {
            try Panics.raise("end of range should be a character boundary", at: location)
        }
        if replaceWith.bytes.count > positions.count {
            try reserve(Swift.UInt(replaceWith.bytes.count - positions.count))
        }
        bytes.replaceSubrange(positions, with: replaceWith.bytes)
    }

    /// `into_boxed_str`: the text, in a box of exactly its bytes.
    public func intoBoxedStr() -> Box<Str> {
        Box(str)
    }

    /// `<str>::into_string` of a boxed text: the box's buffer, which holds exactly the text.
    public static func intoString(_ boxed: Box<Str>) -> RustString {
        let length = Swift.UInt(boxed.value.bytes.count)
        return RustString(bytes: Array(boxed.value.bytes), cap: length)
    }
}
