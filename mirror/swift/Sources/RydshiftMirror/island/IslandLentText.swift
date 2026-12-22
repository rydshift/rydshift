/// Text crosses after a byte that says whether it is in an allocation the island keeps a copy of,
/// and if so which and where in it (`rydshift_island`'s `wire/allocations.rs`). The program lends
/// text with the array storage it is in, so the island reads text lent again where it read it
/// before; text the island gives back from its copy of one is the program's own text there, a
/// slice of what the call lent. A run of elements crosses the same way, a bit of its length
/// saying that where it is follows.
struct IslandLentTexts {
    private var byAllocation: [UInt64: [Str]] = [:]
    /// The runs lent, each an `ArraySlice` of its elements.
    private var runs: [UInt64: [Any]] = [:]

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

    /// Notes that `elements`, in `allocation`, were lent.
    mutating func lent<Element>(_ allocation: UInt64, run elements: ArraySlice<Element>) {
        runs[allocation, default: []].append(elements)
    }

    /// The program's `count` elements from `first` in `allocation`, within a run lent.
    func found<Element>(_ allocation: UInt64, run first: Swift.Int, _ count: Swift.Int) -> ArraySlice<Element>? {
        let end = first + count
        for lent in runs[allocation] ?? [] {
            if let run = lent as? ArraySlice<Element>, run.startIndex <= first, end <= run.endIndex {
                return run[first..<end]
            }
        }
        return nil
    }

    /// These and what `other` holds.
    func merged(_ other: IslandLentTexts) -> IslandLentTexts {
        var merged = self
        for (allocation, texts) in other.byAllocation { merged.byAllocation[allocation, default: []] += texts }
        for (allocation, lent) in other.runs { merged.runs[allocation, default: []] += lent }
        return merged
    }

    /// Whether it holds no text.
    var isEmpty: Swift.Bool { byAllocation.isEmpty && runs.isEmpty }
}

/// The bit of a run's length that says where the run is follows it.
let placedRun: UInt32 = 1 << 31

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
    /// places what it lends.
    mutating func runLength<Element>(_ elements: ArraySlice<Element>) throws(Panic) {
        guard placesText, let start = Self.lying(elements) else {
            return try length(elements.count)
        }
        let first = Swift.UInt(bitPattern: elements.startIndex)
        number(checkedLength(elements.count) | placedRun)
        number(placed)
        let allocation = UInt64(start &- first &* Swift.UInt(MemoryLayout<Element>.stride))
        number(allocation)
        number(UInt64(first))
        lentTexts.lent(allocation, run: elements)
    }

    /// Where the first of `elements` lies in their storage, or none where they have none.
    private static func lying<Element>(_ elements: ArraySlice<Element>) -> Swift.UInt? {
        guard !elements.isEmpty, MemoryLayout<Element>.size > 0 else { return nil }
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

    /// How many elements of a run follow, and where in the program's allocation they are where
    /// the length says so.
    mutating func runLength() throws(Panic) -> (count: Swift.Int, placement: (UInt64, UInt64)?) {
        let length = try number(UInt32.self)
        let placement = length & placedRun == 0 ? nil : try self.placement()
        return (Swift.Int(length & ~placedRun), placement)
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
