/// The bytes a call hands an island, written from the front in the order the island's half of
/// the codec reads them (`rydshift_island/src/wire/mod.rs`): a number is its bytes, least
/// significant first; a length is a `u32` before what it counts.
public struct IslandWriter {
    private(set) var bytes: [UInt8] = []
    /// How deep the values being written are lent for the call by shared references.
    var lending = 0
    /// What holds each value of a `Copy` type the bytes hand the island by its address, held as
    /// long as the bytes are, so the island reads the value before it is let go of.
    private(set) var kept: [IslandKept] = []
    /// What reads back each place the parameter being written lends to be changed.
    private var places: [(inout IslandReader) throws(Panic) -> Void] = []

    public init() {}

    /// A writer that holds `bytes` already.
    init(bytes: [UInt8]) {
        self.bytes = bytes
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
        guard let length = UInt32(exactly: count) else {
            fatalError("rydshift: a length of \(count) is too long to cross to an island")
        }
        number(length)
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
