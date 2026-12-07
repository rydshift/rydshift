// The payloads of `io::Error` an island gives back as their values: a type the crate registers
// before it calls its island is one the island may give a payload of, and the program reads one
// back by what it registered.

import Testing

@testable import RydshiftMirror

@Test func aPayloadRegisteredBeforeAnyIsMadeIsKnownAndReadBack() throws(Panic) {
    let identity = "registered before any is made"
    #expect(!IslandPayloads.shared.known(identity))
    IslandPayloads.registered(identity, IslandCodecs.u32) { (value: UInt32) throws(Panic) -> Box<DynError> in
        Box(DynError.text(RustString(bytes: Array("payload \(value)".utf8))))
    }
    #expect(IslandPayloads.shared.known(identity))
    var writer = IslandWriter()
    try IslandCodecs.u32.encode(7, &writer)
    var reader = IslandReader(bytes: writer.bytes)
    let read = try IslandPayloads.shared.reader(identity)(&reader)
    try reader.finish()
    #expect(read.value.payload?.identity == identity)
}

@Test func aSecondRegistrationKeepsTheFirst() throws(Panic) {
    let identity = "registered twice"
    IslandPayloads.registered(identity, IslandCodecs.u32) { (value: UInt32) throws(Panic) -> Box<DynError> in
        Box(DynError.text(RustString(bytes: Array("first \(value)".utf8))))
    }
    IslandPayloads.registered(identity, IslandCodecs.u8) { (value: UInt8) throws(Panic) -> Box<DynError> in
        Box(DynError.text(RustString(bytes: Array("second \(value)".utf8))))
    }
    var writer = IslandWriter()
    try IslandCodecs.u32.encode(UInt32.max, &writer)
    var reader = IslandReader(bytes: writer.bytes)
    _ = try IslandPayloads.shared.reader(identity)(&reader)
    try reader.finish()
}
