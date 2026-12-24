/// Text crosses after a byte that says whether it is in an allocation the island keeps a copy of,
/// and if so which and where in it (`rydshift_island`'s `wire/allocations.rs`). The program lends
/// text with the array storage it is in, so the island reads text lent again where it read it
/// before; text the island gives back from its copy of one is the program's own text there, a
/// slice of what the call lent, and text of its own it lends a program that reads addresses lies
/// where it says (`IslandLentWhereText.swift`). A run of elements crosses the same way, a bit of
/// its length saying that where it is follows.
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
    /// places what it lends, which it gives.
    @discardableResult
    mutating func runLength<Element>(_ elements: ArraySlice<Element>) throws(Panic) -> UInt64? {
        guard placesText, let start = Self.lying(elements) else {
            try length(elements.count)
            return nil
        }
        let first = Swift.UInt(bitPattern: elements.startIndex)
        number(checkedLength(elements.count) | placedRun)
        number(placed)
        let allocation = UInt64(start &- first &* Swift.UInt(MemoryLayout<Element>.stride))
        number(allocation)
        number(UInt64(first))
        lentTexts.lent(allocation, run: elements)
        return allocation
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
        let placement = try textPlacement()
        let bytes = try IslandCodecs.utf8(&self)
        switch placement {
        case .program(let allocation, let offset):
            if let offset = Swift.Int(exactly: offset), let found = lentTexts.found(allocation, offset, bytes.count) {
                return found
            }
            return Str(bytes: bytes[...])
        case .island(let at): return IslandLentTextPlaces.text(bytes, at: at)
        case .nowhere: return Str(bytes: bytes[...])
        }
    }

    /// How many elements of a run follow, and where they are where the length says so.
    mutating func runLength() throws(Panic) -> (count: Swift.Int, placement: RunPlacement) {
        let length = try number(UInt32.self)
        let placement = length & placedRun == 0 ? RunPlacement.nowhere : try runPlacement()
        return (Swift.Int(length & ~placedRun), placement)
    }

    /// The bytes of text the island wrote, made a value of its own, and where the island has them
    /// where it says so (`IslandLentTextPlaces.bytes`).
    mutating func ownText() throws(Panic) -> (bytes: [UInt8], at: Swift.UInt?) {
        let placement = try textPlacement()
        let bytes = try IslandCodecs.utf8(&self)
        guard case .island(let at) = placement else { return (bytes, nil) }
        return (bytes, at)
    }

    /// Where the elements of the run that follows are, as it says: one of the island's own is
    /// followed by the size and the alignment of each.
    private mutating func runPlacement() throws(Panic) -> RunPlacement {
        switch try textPlacement() {
        case .nowhere: return .nowhere
        case .program(let allocation, let offset): return .program(allocation: allocation, first: offset)
        case .island(let at):
            let size = Swift.UInt(try number(UInt64.self))
            return .island(at: at, row: ElementRow(size, Swift.UInt(try number(UInt64.self))))
        }
    }

    /// Where the text that follows is, as it says.
    private mutating func textPlacement() throws(Panic) -> TextPlacement {
        switch try number(UInt8.self) {
        case unplaced: return .nowhere
        case placed: return .program(allocation: try number(UInt64.self), offset: try number(UInt64.self))
        case islands: return .island(at: Swift.UInt(try number(UInt64.self)))
        case let other: fatalError("rydshift: the island's answer says \(other) of where text is")
        }
    }
}

/// The byte before text or a run of the island's own it lends a program that reads addresses, which
/// where it lies there follows, and for a run the size and the alignment of each element.
private let islands: UInt8 = 3

/// Where text the island wrote is: in no allocation of the program's it keeps a copy of, at a place
/// in one, or at an address of the island's own.
private enum TextPlacement {
    case nowhere
    case program(allocation: UInt64, offset: UInt64)
    case island(at: Swift.UInt)
}
