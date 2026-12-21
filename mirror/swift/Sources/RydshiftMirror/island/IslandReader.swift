/// The bytes an island answered a call with, read from the front. They are a copy of the
/// island's, which it keeps only until the next call into it.
public struct IslandReader {
    let bytes: [UInt8]
    var at = 0
    /// How deep the values being read are shown by shared references, held by the other side.
    var showing = 0
    /// How many cells, shared allocations and values the island keeps were read.
    var parts = 0
    /// The island of the cell whose value is being read.
    var cell: IslandEntries?

    /// The text the calls the thread is in lent, which text the island gives back from its copy
    /// is found in (`IslandLentText.swift`).
    let lentTexts: IslandLentTexts
    /// The program's errors the calls the thread is in lent, by their handles: one the island let
    /// go of as its call ended is still the program's, which a reference it gives back is to.
    let lentErrors: [UInt64: DynError]

    init(bytes: [UInt8]) {
        self.bytes = bytes
        let state = ThreadState.current
        let lending = state.lentTexts
        lentTexts = lending.isEmpty ? IslandLentTexts() : lending.reduce(IslandLentTexts()) { $0.merged($1) }
        lentErrors = state.lentErrors.reduce(into: [:]) { all, lent in
            all.merge(lent) { kept, _ in kept }
        }
    }

    /// Reads by `read` what the island holds still.
    mutating func shown<Value>(_ read: (inout IslandReader) throws(Panic) -> Value) throws(Panic) -> Value {
        showing += 1
        defer { showing -= 1 }
        return try read(&self)
    }

    /// Steps over `count` bytes and gives them.
    mutating func take(_ count: Swift.Int) throws(Panic) -> ArraySlice<UInt8> {
        guard count >= 0, count <= bytes.count - at else {
            fatalError("rydshift: the island's answer ends inside a value")
        }
        let start = at
        at += count
        return bytes[start..<at]
    }

    /// An integer of its bytes, least significant first.
    mutating func number<Number: FixedWidthInteger>(_ type: Number.Type) throws(Panic) -> Number {
        Integer<Number>.fromLeBytes(Array(try take(Number.bitWidth / 8)))
    }

    /// The length of a text or a sequence, which goes before it.
    mutating func length() throws(Panic) -> Swift.Int {
        let length = try number(UInt32.self)
        guard let count = Swift.Int(exactly: length) else {
            fatalError("rydshift: the island's answer ends inside a value")
        }
        return count
    }

    /// The byte that says which case of an `Option` or a `Result` follows.
    mutating func tag(of named: Swift.String) throws(Panic) -> Swift.Bool {
        let tag = try number(UInt8.self)
        switch tag {
        case 0: return false
        case 1: return true
        default:
            fatalError("rydshift: the byte \(tag) of the island's answer names no case of \(named)")
        }
    }

    /// The number of an enum's variant, which goes before the variant's fields.
    public mutating func variant() throws(Panic) -> UInt32 {
        try number(UInt32.self)
    }

    /// That every byte was read: an answer is the values asked for and nothing more.
    public func finish() throws(Panic) {
        let left = bytes.count - at
        if left != 0 {
            fatalError("rydshift: \(left) bytes are left after the last value of the island's answer")
        }
    }
}
