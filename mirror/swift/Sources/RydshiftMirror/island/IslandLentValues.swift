/// Where each shared reference to a sized value an island gives back refers, in a crate that reads
/// addresses: the writer notes where it writes each value it lends behind one
/// (`IslandCodecs.heldValue`), and the island says after its answer where each reference in it
/// refers (`rydshift_island`'s `wire/lent_values.rs`).
extension Island {
    /// `writer`, of a call whose answer may give back a shared reference to a value it lends: it
    /// notes where it writes each.
    public static func givingLentValues(_ writer: IslandWriter) -> IslandWriter {
        var giving = writer
        giving.lentValues = [:]
        return giving
    }
}

/// Where a shared reference an answer gives refers.
enum IslandGivenReference {
    /// To what the call lent, which the program noted `noted` of, or the part of it `path` leads to.
    case lent(noted: [Any], path: [Swift.Int])
    /// To the island's own memory, at an address.
    case island(Swift.UInt)
    /// Into an allocation both sides share.
    case shared

    private static let own = OwnStorage()
    private final class OwnStorage: Sendable {}

    init(reading entries: inout IslandReader, _ lent: [Swift.Int: [Any]]) throws(Panic) {
        let refers = try entries.number(UInt8.self)
        switch refers {
        case 0:
            let noted = lent[try entries.length()] ?? []
            var path: [Swift.Int] = []
            for _ in 0..<(try entries.length()) { path.append(try entries.length()) }
            self = .lent(noted: noted, path: path)
        case 1: self = .island(Swift.UInt(try entries.number(UInt64.self)))
        case 2: self = .shared
        default: fatalError("rydshift: the island says a reference refers in no way there is: \(refers)")
        }
    }

    /// Where an address of the island's own lies.
    static func place(_ address: Swift.UInt) -> PlaceAddress { PlaceAddress(own, dangling: address) }
}

extension IslandCodecs {
    /// `&T` of an object, which is that object: one the island gives back to what the call lent it
    /// is the program's object.
    public static func referred<Value: AnyObject>(_ value: IslandCodec<Value>) -> IslandCodec<Value> {
        IslandCodec(
            encode: { (object: Value, writer: inout IslandWriter) throws(Panic) in
                writer.lentValues?[writer.bytes.count, default: []].append(object)
                try value.encode(object, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Value in
                let given = reader.takeGivenReference()
                let read = try value.decode(&reader)
                guard case .lent(let noted, let path) = given, path.isEmpty else { return read }
                return noted.lazy.compactMap { (noted: Any) in noted as? Value }.first ?? read
            },
            parts: value.parts)
    }

    /// `&T` of a sized `T` the program holds as its value: an answer that says where its references
    /// refer does so of each, which this one takes.
    public static func passed<Value>(_ value: IslandCodec<Value>) -> IslandCodec<Value> {
        IslandCodec(
            encode: { (written: Value, writer: inout IslandWriter) throws(Panic) in
                try value.encode(written, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Value in
                _ = reader.takeGivenReference()
                return try value.decode(&reader)
            },
            parts: value.parts)
    }
}
