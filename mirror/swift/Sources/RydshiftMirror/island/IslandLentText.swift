/// Text crosses after a byte that says whether it is in an allocation the island keeps a copy of,
/// and if so which and where in it (`rydshift_island`'s `wire/allocations.rs`). The program lends
/// text with the array storage it is in, so the island reads text lent again where it read it
/// before; text the island gives back from its copy of one is the program's own text there, a
/// slice of what the call lent. A run of plain values crosses the same way, a bit of its length
/// saying that where it is follows.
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

/// The bit of a run's length that says where the run is follows it.
let placedRun: UInt32 = 1 << 31

/// A value of the machine, whose bytes are all it is, a run of which the island reads where the
/// program's storage of it is (`rydshift_island`'s `wire/lend/runs.rs`).
protocol IslandPlain {}

extension Swift.Bool: IslandPlain {}
extension Unicode.Scalar: IslandPlain {}
extension Int8: IslandPlain {}
extension Int16: IslandPlain {}
extension Int32: IslandPlain {}
extension Int64: IslandPlain {}
extension Int128: IslandPlain {}
extension Swift.Int: IslandPlain {}
extension UInt8: IslandPlain {}
extension UInt16: IslandPlain {}
extension UInt32: IslandPlain {}
extension UInt64: IslandPlain {}
extension UInt128: IslandPlain {}
extension Swift.UInt: IslandPlain {}
extension Swift.Float: IslandPlain {}
extension Swift.Double: IslandPlain {}

/// The byte before text in no allocation the island keeps a copy of.
private let unplaced: UInt8 = 0
/// The byte before text in one, which the allocation and where in it follow.
private let placed: UInt8 = 1

extension IslandWriter {
    /// Writes `value` with the array storage it is in, which the call notes it lent.
    mutating func lentText(_ value: Str) throws(Panic) {
        let offset = Swift.UInt(bitPattern: value.bytes.startIndex)
        // An empty slice may have no storage, which is no allocation.
        if let start = value.lying, placesText {
            let allocation = UInt64(start &- offset)
            number(placed)
            number(allocation)
            number(UInt64(offset))
            lentTexts.lent(allocation, value)
        } else {
            number(unplaced)
        }
        try length(value.bytes.count)
        raw(value.bytes)
    }

    /// Writes how many `elements` there are, with the array storage they are in where the call
    /// places what it lends and they are plain values, which hold nothing of their own.
    mutating func runLength<Element>(_ elements: ArraySlice<Element>) throws(Panic) {
        guard placesText, Element.self is any IslandPlain.Type, let start = Self.lying(elements) else {
            return try length(elements.count)
        }
        let first = Swift.UInt(bitPattern: elements.startIndex)
        number(checkedLength(elements.count) | placedRun)
        number(placed)
        number(UInt64(start &- first &* Swift.UInt(MemoryLayout<Element>.stride)))
        number(UInt64(first))
    }

    /// Where the first of `elements` lies in their storage, or none where they have none.
    private static func lying<Element>(_ elements: ArraySlice<Element>) -> Swift.UInt? {
        guard !elements.isEmpty else { return nil }
        return elements.withUnsafeBufferPointer { (buffer: UnsafeBufferPointer<Element>) -> Swift.UInt? in
            buffer.baseAddress.map { Swift.UInt(bitPattern: $0) }
        }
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
