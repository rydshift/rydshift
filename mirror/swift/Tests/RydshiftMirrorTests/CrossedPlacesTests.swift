import Testing

@testable import RydshiftMirror

// A place, a box or a peeked item handed on in another form lies where it did.

@Test func aCrossedPlaceReadsAndWritesTheSamePlaceWhereItLies() throws {
    var held = UInt32(3)
    let storage = Box(UInt8(0))
    let place = MutRef(get: { held }, set: { (written: UInt32) in held = written })
        .placed(at: PlaceAddress(storage, offset: 4))
    let crossed = place.crossed({ UInt64($0) * 2 }, { UInt32($0 / 2) })
    #expect(crossed.value == 6)
    crossed.value = 10
    #expect(held == 5)
    #expect(crossed.placeAddress?.address == place.placeAddress?.address)
    #expect(MutRef(holding: UInt8(1)).crossed({ $0 }, { $0 }).placeAddress == nil)
}

@Test func aBoxTakenBackAroundWhatAnotherHeldLiesWhereThatDid() throws {
    let inner = Box(UInt32(7))
    let lying = try #require(RawPointers.placeAddress(ofBox: inner)?.address)
    let around = MutRef(get: { "\(inner.value)" }, set: { _ in }).placed(at: RawPointers.placeAddress(ofBox: inner))
    let outer = Box<Swift.String>.fromRaw(around)
    #expect(outer.value == "7")
    #expect(RawPointers.placeAddress(ofBox: outer)?.address == lying)
    // The box a pointer was made of is that box.
    let own = RawPointers.fixed(inner.value, at: RawPointers.placeAddress(ofBox: inner))
    #expect(Box<UInt32>.fromRaw(own) === inner)
}

@Test(.stdLocations) func whatAnIteratorPeeksAtLiesInIt() throws {
    let peekable = Elements<UInt32>([4, 5], .coercible).peekable()
    let first = try #require(try peekable.peekPlaced())
    #expect(first.value == 4)
    #expect(try peekable.peekPlaced()?.placeAddress?.address == first.placeAddress?.address)
    #expect(try peekable.peekMut()?.placeAddress?.address == first.placeAddress?.address)
    #expect(try peekable.next() == 4)
    #expect(try peekable.peekPlaced()?.value == 5)
    _ = try peekable.next()
    #expect(try peekable.peekPlaced() == nil)
}
