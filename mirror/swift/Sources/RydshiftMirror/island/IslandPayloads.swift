/// The payloads of `io::Error` that cross to a native island as their values: an error object the
/// program made of a value of a type of the crate's whose island holds the type carries how to
/// write that value, and the crate registers, by rustc's identity of the type, how to make an
/// error object of one read back before it calls its island (`rydshift_island/src/wire/payload.rs`).
/// The island asks, through the C function here, whether the program holds a type before it gives
/// a payload of it as its value.

/// How the value an error object was made of is written to the island, and its type's identity.
public struct IslandPayload {
    let identity: Swift.String
    let encode: (inout IslandWriter) throws(Panic) -> Void
}

public final class IslandPayloads: @unchecked Sendable {
    // Shared across threads safely: every field is read and written under `monitor`.
    static let shared = IslandPayloads()

    let monitor = Monitor()
    /// What makes the error object of a payload read back, by its type's identity.
    var readers: [Swift.String: (inout IslandReader) throws(Panic) -> Box<DynError>] = [:]

    /// Whether the program made an error object of a value of the type `identity` names.
    func known(_ identity: Swift.String) -> Swift.Bool {
        monitor.locked { () -> Swift.Bool in readers[identity] != nil }
    }

    /// What makes the error object of a payload of the type `identity` names, read back.
    func reader(_ identity: Swift.String) -> (inout IslandReader) throws(Panic) -> Box<DynError> {
        let found = monitor.locked { () -> ((inout IslandReader) throws(Panic) -> Box<DynError>)? in
            readers[identity]
        }
        guard let found else {
            fatalError("rydshift: the island gave the payload of an `io::Error` as a value of a type the program made no error of (\(identity))")
        }
        return found
    }

    /// Keeps `reader` as what makes the object of a payload of the type `identity` names, where
    /// nothing is kept for it yet.
    func register(
        _ identity: Swift.String,
        _ reader: @escaping (inout IslandReader) throws(Panic) -> Box<DynError>
    ) {
        monitor.locked { () -> Void in
            if readers[identity] == nil { readers[identity] = reader }
        }
    }

    /// Registers how to make the error object of a payload of the type `identity` names read back:
    /// `codec` reads the value and `make` makes the object of it.
    public static func registered<Value>(
        _ identity: Swift.String, _ codec: IslandCodec<Value>,
        _ make: @escaping (Value) throws(Panic) -> Box<DynError>
    ) {
        shared.register(identity) { (input: inout IslandReader) throws(Panic) -> Box<DynError> in
            let decoded = try codec.decode(&input)
            return try IslandPayloads.made(identity, decoded, codec, make)
        }
    }

    /// The error object `make` makes of `value`, of the type `identity` names, which carries how
    /// `codec` writes the value: the island that holds the type reads it as its own.
    public static func made<Value>(
        _ identity: Swift.String, _ value: Value, _ codec: IslandCodec<Value>,
        _ make: @escaping (Value) throws(Panic) -> Box<DynError>
    ) throws(Panic) -> Box<DynError> {
        let object = try make(value)
        let payload = IslandPayload(identity: identity) { (writer: inout IslandWriter) throws(Panic) in
            try codec.encode(value, &writer)
        }
        return Box(object.value.carrying(payload))
    }
}

/// Whether the program holds a payload of the type whose identity is the `length` bytes at
/// `identity` as its value, which the island then gives it as one.
@_cdecl("rydshift_payload_known")
public func rydshiftPayloadKnown(_ identity: UnsafePointer<UInt8>?, _ length: Swift.UInt) -> UInt32 {
    guard let identity, let count = Swift.Int(exactly: length) else { return 0 }
    let named = Swift.String(decoding: UnsafeBufferPointer(start: identity, count: count), as: UTF8.self)
    return IslandPayloads.shared.known(named) ? 1 : 0
}
