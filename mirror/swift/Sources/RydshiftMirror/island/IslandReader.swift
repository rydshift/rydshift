/// The bytes an island answered a call with, read from the front. They are a copy of the
/// island's, which it keeps only until the next call into it.
public struct IslandReader {
    private(set) var bytes: [UInt8]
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
    /// The program's references the answer gives back, by where in it the value of each starts
    /// (`IslandLentValues.swift`).
    var lentValues: [Swift.Int: [Any]] = [:]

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

    /// Takes off the end of the answer where each shared reference it gives back to a value the
    /// call lent lies in it, and where in the arguments, which `lent` has the program's references
    /// by, the value was written: each is a `u32` pair, and their count the last `u32`. One to a
    /// value written by a codec that keeps no place of the program's is read as that codec reads it.
    mutating func givenLentValues(_ lent: [Swift.Int: [Any]]) {
        let counted = bytes.count - 4
        guard counted >= at, let count = IslandReader.word(bytes, counted), count <= (counted - at) / 8 else {
            fatalError("rydshift: the island's answer ends in no count of the references it gave back to what it was lent")
        }
        let start = counted - count * 8
        var given: [Swift.Int: [Any]] = [:]
        for entry in stride(from: start, to: counted, by: 8) {
            guard let answered = IslandReader.word(bytes, entry), let read = IslandReader.word(bytes, entry + 4) else {
                fatalError("rydshift: the island's answer ends inside where its references refer")
            }
            if let noted = lent[read] { given[answered, default: []] += noted }
        }
        bytes.removeSubrange(start...)
        lentValues = given
    }

    /// The `u32` at `start` in `bytes`, least significant byte first.
    private static func word(_ bytes: [UInt8], _ start: Swift.Int) -> Swift.Int? {
        guard start >= 0, start <= bytes.count - 4 else { return nil }
        return Swift.Int(exactly: Integer<UInt32>.fromLeBytes(Array(bytes[start..<start + 4])))
    }

    /// That every byte was read: an answer is the values asked for and nothing more.
    public func finish() throws(Panic) {
        let left = bytes.count - at
        if left != 0 {
            fatalError("rydshift: \(left) bytes are left after the last value of the island's answer")
        }
    }
}
