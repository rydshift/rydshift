/// The bytes a call hands an island, written from the front in the order the island's half of
/// the codec reads them (`rydshift_island/src/wire/mod.rs`): a number is its bytes, least
/// significant first; a length is a `u32` before what it counts.
public struct IslandWriter {
    private(set) var bytes: [UInt8] = []
    /// How deep the values being written are lent for the call by shared references.
    var lending = 0
    /// The island of the cell whose value is being written, and whether the cell moves: a mutable
    /// reference within it crosses as the place it refers to (`IslandChanging.swift`).
    var cell: (entries: IslandEntries, moving: Swift.Bool)?
    /// The link of the allocation the island then shares that what is being written is in.
    var sharing: UInt64?
    /// Whether what is written was lent and is the island's from now on: the references in it are
    /// handed over, and its bytes are read by nothing.
    var handing = false
    /// How many cells, shared allocations and values the island keeps were written.
    var parts = 0
    /// Whether the news was read since the writing began.
    var settled = false
    /// The strong and weak references to each allocation whose value is being written that the
    /// value holds, by link, which the island counts as it reads them.
    var inside: [UInt64: (strong: Swift.UInt, weak: Swift.UInt)] = [:]
    /// What holds each value of a `Copy` type the bytes hand the island by its address, held as
    /// long as the bytes are, so the island reads the value before it is let go of.
    private(set) var kept: [IslandKept] = []
    /// What reads back each place the parameter being written lends to be changed.
    private var places: [(inout IslandReader) throws(Panic) -> Void] = []
    /// Each place the parameter being written lends to be changed, which a reference the call
    /// gives back is found in.
    private var lentPlaces: [IslandPlace] = []
    /// The text the call lends, by the allocation each is in (`IslandLentText.swift`).
    var lentTexts = IslandLentTexts()
    /// The program's errors the call lends, by their handles, which an answer may refer to.
    var lentErrors: [UInt64: DynError] = [:]
    /// Where a call whose answer may give back a reference to what it lends writes each shared
    /// reference the program has the place of, by where its value starts, which another's may
    /// too, as a value's first field does (`IslandLentValues.swift`).
    var lentValues: [Swift.Int: [IslandLentValue]]?
    /// Where the parts of what the call lends lie, for a reference given back into one.
    var lentLayouts = IslandLentLayouts([], [])
    /// Whether text is written with the storage it is in, as a call lends it; bytes that stand
    /// for a value alone, as the corpus's, are written as text of its own.
    var placesText = true

    public init() {}

    /// A writer that holds `bytes` already.
    init(bytes: [UInt8]) {
        self.bytes = bytes
    }

    /// Where the counts of an allocation go that the island read before, which it counts itself.
    mutating func uncounted() {
        number(UInt64(0))
        number(UInt64(0))
    }

    /// Writes what moves to the island, whatever holds it: nothing of it is lent or shared.
    mutating func moving(_ write: (inout IslandWriter) throws(Panic) -> Void) throws(Panic) {
        let (lending, sharing) = (self.lending, self.sharing)
        self.lending = 0
        self.sharing = nil
        try write(&self)
        self.lending = lending
        self.sharing = sharing
    }

    /// A writer of bytes of their own that are part of what this one writes, handed over as it is.
    func part() -> IslandWriter {
        var part = IslandWriter()
        (part.lending, part.sharing, part.handing) = (lending, sharing, handing)
        part.inside = inside
        part.placesText = placesText
        return part
    }

    /// Takes over what `part`, whose bytes this one writes next, holds for them.
    mutating func took(_ part: IslandWriter) {
        inside = part.inside
        kept += part.kept
        lentPlaces += part.lentPlaces
        lentTexts = lentTexts.merged(part.lentTexts)
        lentErrors.merge(part.lentErrors) { kept, _ in kept }
        settled = settled || part.settled
    }

    /// Records `place`, lent to change, among those of the parameter being written.
    mutating func record(_ place: IslandPlace) {
        lentPlaces.append(place)
    }

    /// The places the parameter just written lends to change, in the order they were written.
    public mutating func lent() -> [IslandPlace] {
        defer { lentPlaces = [] }
        return lentPlaces
    }

    /// Holds `value` as long as the bytes are.
    mutating func keep(_ value: IslandKept) {
        kept.append(value)
    }

    /// Has `back` read what the island left of a place back into it.
    mutating func change(_ back: @escaping (inout IslandReader) throws(Panic) -> Void) {
        places.append(back)
    }

    /// What the parameter just written lends to change, read back after the call.
    public mutating func changes() -> IslandChanges {
        defer { places = [] }
        return IslandChanges(recorded: places)
    }

    /// The bytes of an integer, least significant first.
    mutating func number<Number: FixedWidthInteger>(_ value: Number) {
        bytes.append(contentsOf: littleEndian(value))
    }

    /// A `bool`, one byte of 0 or 1.
    mutating func bool(_ value: Swift.Bool) {
        bytes.append(value ? 1 : 0)
    }

    /// The length of a text or a sequence, which goes before it.
    mutating func length(_ count: Swift.Int) throws(Panic) {
        number(checkedLength(count))
    }

    /// `count` as it crosses, below the bit that says where a run is.
    func checkedLength(_ count: Swift.Int) -> UInt32 {
        guard let length = UInt32(exactly: count), length < placedRun else {
            fatalError("rydshift: a length of \(count) is too long to cross to an island")
        }
        return length
    }

    /// Bytes as they are, which their length already went before.
    mutating func raw(_ written: ArraySlice<UInt8>) {
        bytes.append(contentsOf: written)
    }

    /// The number of an enum's variant, which goes before the variant's fields.
    public mutating func variant(_ index: UInt32) {
        number(index)
    }
}
