/// Where each shared reference to a sized value an island gives back refers, in a crate that reads
/// addresses: the writer notes where it writes each value it lends behind one
/// (`IslandCodecs.heldValue`), and the island says after its answer where each reference in it
/// refers (`rydshift_island`'s `wire/lent_values.rs`).
extension Island {
    /// `writer`, of a call whose answer may give back a shared reference to a value it lends: it
    /// notes where it writes each, whose parts lie as `layouts` says.
    public static func givingLentValues(
        _ writer: IslandWriter, _ layouts: IslandLentLayouts = IslandLentLayouts([], [])
    ) -> IslandWriter {
        var giving = writer
        giving.lentValues = [:]
        giving.lentLayouts = layouts
        return giving
    }
}

/// Where a shared reference an answer gives refers.
enum IslandGivenReference {
    /// To what the call lent, one of `own` or, of one of another type, one of the `parts` it may be
    /// to.
    case lent(own: [IslandLentValue], parts: [IslandFoundPart])
    /// To the island's own memory, at an address.
    case island(Swift.UInt)

    private static let own = OwnStorage()
    private final class OwnStorage: Sendable {}

    init(
        reading entries: inout IslandReader, _ lent: [Swift.Int: [IslandLentValue]], _ layouts: IslandLentLayouts,
        _ shared: (UInt64) -> IslandLentValue?
    ) throws(Panic) {
        let refers = try entries.number(UInt8.self)
        switch refers {
        case 0:
            let noted = lent[try entries.length()] ?? []
            var path: [Swift.Int] = []
            for _ in 0..<(try entries.length()) { path.append(try entries.length()) }
            self = .lent(
                own: path.isEmpty ? noted : [],
                parts: noted.flatMap { (lent: IslandLentValue) in lent.parts(path, layouts) })
        case 1: self = .island(Swift.UInt(try entries.number(UInt64.self)))
        // One into an allocation both sides share, by its link.
        case 2:
            let value = shared(try entries.number(UInt64.self))
            var path: [Swift.Int] = []
            for _ in 0..<(try entries.length()) { path.append(try entries.length()) }
            self = .lent(own: [], parts: value?.parts(path, layouts) ?? [])
        default: fatalError("rydshift: the island says a reference refers in no way there is: \(refers)")
        }
    }

    /// Where an address of the island's own lies.
    static func place(_ address: Swift.UInt) -> PlaceAddress { PlaceAddress(own, dangling: address) }
}

extension IslandWriter {
    /// Notes `lent`, whose value is written next, where the call's answer may give it back.
    mutating func lend(_ lent: @autoclosure () -> IslandLentValue) {
        guard lentValues != nil else { return }
        lentValues?[bytes.count, default: []].append(lent())
    }
}

extension IslandCodecs {
    /// `&T` of an object, which is that object: one the island gives back to what the call lent it
    /// is the program's object, and one of the island's own lies where the island has it.
    public static func referred<Value: AnyObject>(_ value: IslandCodec<Value>, _ kind: Swift.String) -> IslandCodec<Value> {
        IslandCodec(
            encode: { (object: Value, writer: inout IslandWriter) throws(Panic) in
                writer.lend(
                    IslandLentValue(
                        reference: object, kind: kind,
                        place: IslandPlace(read: { object }, write: { _ in }, parts: value.parts),
                        lying: { PlaceAddress(object) }))
                try value.encode(object, &writer)
            },
            decode: { (reader: inout IslandReader) throws(Panic) -> Value in
                let given = reader.takeGivenReference()
                let read = try value.decode(&reader)
                if case .island(let address) = given { PlacedObjects.place(read, at: address) }
                guard case .lent(let own, let parts) = given else { return read }
                return own.lazy.compactMap { $0.reference as? Value }.first
                    ?? parts.lazy.compactMap { $0.place.read() as? Value }.first ?? read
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
