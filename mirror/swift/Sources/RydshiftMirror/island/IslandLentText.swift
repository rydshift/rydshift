/// Text crosses after a byte that says whether it is in an allocation the island keeps a copy of,
/// and if so which and where in it (`rydshift_island`'s `wire/allocations.rs`). The program lends
/// text with the array storage it is in, so the island reads text lent again where it read it
/// before; text the island gives back from its copy of one is the program's own text there, a
/// slice of what the call lent.
struct IslandLentTexts {
    private var byAllocation: [UInt64: [Str]] = [:]

    /// Notes that `text`, in `allocation`, was lent.
    mutating func lent(_ allocation: UInt64, _ text: Str) {
        byAllocation[allocation, default: []].append(text)
    }

    /// The program's text at `offset` in `allocation`, `count` bytes long, within text lent.
    func found(_ allocation: UInt64, _ offset: Swift.Int, _ count: Swift.Int) -> Str? {
        let end = offset + count
        for text in byAllocation[allocation] ?? [] where text.bytes.startIndex <= offset && end <= text.bytes.endIndex {
            return Str(bytes: text.bytes[offset..<end])
        }
        return nil
    }

    /// These and what `other` holds.
    func merged(_ other: IslandLentTexts) -> IslandLentTexts {
        var merged = self
        for (allocation, texts) in other.byAllocation { merged.byAllocation[allocation, default: []] += texts }
        return merged
    }

    /// Whether it holds no text.
    var isEmpty: Swift.Bool { byAllocation.isEmpty }
}

/// The byte before text in no allocation the island keeps a copy of.
private let unplaced: UInt8 = 0
/// The byte before text in one, which the allocation and where in it follow.
private let placed: UInt8 = 1

extension IslandWriter {
    /// Writes `value` with the array storage it is in, which the call notes it lent.
    mutating func lentText(_ value: Str) throws(Panic) {
        let start: Swift.UInt = value.bytes.withUnsafeBufferPointer { (buffer) -> Swift.UInt in
            buffer.baseAddress.map { Swift.UInt(bitPattern: $0) } ?? 0
        }
        let offset = Swift.UInt(bitPattern: value.bytes.startIndex)
        // An empty slice may have no storage, which is no allocation.
        if start == 0 || !placesText {
            number(unplaced)
        } else {
            let allocation = UInt64(start &- offset)
            number(placed)
            number(allocation)
            number(UInt64(offset))
            lentTexts.lent(allocation, value)
        }
        try length(value.bytes.count)
        raw(value.bytes)
    }

    /// Writes text that is a value of its own, in no allocation the island keeps a copy of.
    mutating func ownText(_ bytes: ArraySlice<UInt8>) throws(Panic) {
        number(unplaced)
        try length(bytes.count)
        raw(bytes)
    }
}

extension IslandReader {
    /// Text the island wrote: the program's own where it is in a copy of what the call lent, and
    /// otherwise text of its own.
    mutating func lentText() throws(Panic) -> Str {
        let placement = try self.placement()
        let bytes = try IslandCodecs.utf8(&self)
        if let (allocation, offset) = placement, let offset = Swift.Int(exactly: offset),
            let found = lentTexts.found(allocation, offset, bytes.count)
        {
            return found
        }
        return Str(bytes: bytes[...])
    }

    /// The bytes of text the island wrote, made a value of its own.
    mutating func ownText() throws(Panic) -> [UInt8] {
        _ = try placement()
        return try IslandCodecs.utf8(&self)
    }

    /// The allocation the text that follows is in, and where there, where it says.
    private mutating func placement() throws(Panic) -> (UInt64, UInt64)? {
        switch try number(UInt8.self) {
        case unplaced: return nil
        case placed: return (try number(UInt64.self), try number(UInt64.self))
        case let other: fatalError("rydshift: the island's answer says \(other) of where text is")
        }
    }
}
