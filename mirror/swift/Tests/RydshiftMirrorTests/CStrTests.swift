import Testing

@testable import RydshiftMirror

/// What `body` writes to a formatter of `width`, or of no options.
private func written(width: Int? = nil, _ body: (Formatter) throws(Panic) -> FmtResult) throws -> Swift.String {
    let sink = ByteSink()
    let formatter = Formatter(sink)
    formatter.width = width
    _ = try body(formatter)
    return Swift.String(decoding: sink.bytes, as: UTF8.self)
}

private func cString(_ bytes: [UInt8]) -> Vec<UInt8> { CStrs.literal(bytes + [0]) }

@Test func newCopiesABorrowIntoRoomForTheNul() {
    guard case .ok(let made) = CStrs.newOfText(Str("hi")) else {
        Issue.record("`CString::new` refused text without a nul")
        return
    }
    #expect(made.elements == [0x68, 0x69, 0])
    #expect(made.capacity == 3)
    guard case .err(let error) = CStrs.newOfSlice([0x61, 0, 0x62]) else {
        Issue.record("`CString::new` took a nul")
        return
    }
    #expect(CStrs.nulPosition(error) == 1)
    #expect(CStrs.nulErrorIntoVec(error).elements == [0x61, 0, 0x62])
    #expect(CStrs.nulErrorIntoVec(error).capacity == 4)
}

@Test func newGivesBackTheVectorItWasHanded() {
    let handed = Vec(elements: [UInt8(1), 0, 2], growth: .bytes, cap: 10)
    guard case .err(let error) = CStrs.new(handed) else {
        Issue.record("`CString::new` took a nul")
        return
    }
    #expect(error.bytes.capacity == 10)
    guard case .ok(let made) = CStrs.new(Vec(elements: [UInt8(7)], growth: .bytes, cap: 10)) else {
        Issue.record("`CString::new` refused bytes without a nul")
        return
    }
    #expect(made.capacity == 2)
}

@Test func aCStringIsItsBytesAndTheNul() {
    let text = cString([0x61, 0x62])
    #expect(Array(CStrs.toBytes(text)) == [0x61, 0x62])
    #expect(Array(CStrs.toBytesWithNul(text)) == [0x61, 0x62, 0])
    #expect(CStrs.countBytes(text) == 2)
    #expect(!CStrs.isEmpty(text))
    #expect(CStrs.isEmpty(CStrs.empty()))
    let vector = CStrs.intoBytes(text)
    #expect(vector.elements == [0x61, 0x62])
    #expect(vector.capacity == 3)
    #expect(CStrs.intoBytesWithNul(text).elements == [0x61, 0x62, 0])
    #expect(CStrs.fromNonZero(Vec(elements: [UInt8(1), 2])).elements == [1, 2, 0])
}

@Test func bytesMakeACStringWhereTheirOneNulEndsThem() {
    guard case .ok = CStrs.fromBytesWithNul([0x61, 0]) else {
        Issue.record("bytes ended by their nul were refused")
        return
    }
    #expect(CStrs.fromBytesWithNul([0, 0]).errValue == .InteriorNul(0))
    #expect(CStrs.fromBytesWithNul([0x61]).errValue == .NotNulTerminated)
    guard case .ok(let until) = CStrs.fromBytesUntilNul([0x61, 0, 0x62]) else {
        Issue.record("bytes holding a nul were refused")
        return
    }
    #expect(until.elements == [0x61, 0])
    #expect(CStrs.fromBytesUntilNul([0x61]).errValue == FromBytesUntilNulError())
    guard case .err(let interior) = CStrs.fromVecWithNul(Vec(elements: [0x61, 0, 0x62, 0])) else {
        Issue.record("an interior nul was taken")
        return
    }
    #expect(interior.interior == 1)
}

@Test func aCStringIsTextWhereItsBytesAreUtf8() throws {
    guard case .ok(let text) = CStrs.toStr(cString([0x68, 0x69])) else {
        Issue.record("UTF-8 bytes were refused")
        return
    }
    #expect(Array(text.bytes) == [0x68, 0x69])
    guard case .err(let error) = CStrs.intoString(cString([0x61, 0xFF])) else {
        Issue.record("bytes that are not UTF-8 became text")
        return
    }
    #expect(CStrs.intoCString(error).elements == [0x61, 0xFF, 0])
    #expect(CStrs.utf8Error(error).validUpTo() == 1)
    guard case .ok(let owned) = CStrs.intoString(cString([0x68, 0x69])) else {
        Issue.record("UTF-8 bytes were refused")
        return
    }
    #expect(owned.capacity == 3)
    guard case .Owned = try CStrs.toStringLossy(cString([0x61, 0xFF])) else {
        Issue.record("bytes that are not UTF-8 were borrowed")
        return
    }
}

@Test func aCStringWritesAsByteStrDoes() throws {
    let debug = { (bytes: [UInt8]) throws -> Swift.String in
        try written { (formatter: Formatter) throws(Panic) in try CStrs.Debug.fmt(cString(bytes), formatter) }
    }
    #expect(try debug([0x68, 0x69, 0xFF]) == "\"hi\\xff\"")
    #expect(try debug(Array("\t\"'\\\u{7F}".utf8)) == "\"\\t\\\"\\'\\\\\\x7f\"")
    #expect(try debug(Array("é\u{301}😀".utf8)) == "\"é\\u{301}😀\"")
    #expect(try debug([0xE2, 0x82, 0x61]) == "\"\\xe2\\x82a\"")
    let padded = try written(width: 4) { (formatter: Formatter) throws(Panic) in
        try CStrs.Display.fmt(cString([0x61, 0x62]), formatter)
    }
    #expect(padded == "ab  ")
    let replaced = try written { (formatter: Formatter) throws(Panic) in
        try CStrs.Display.fmt(cString([0x61, 0xFF, 0x62]), formatter)
    }
    #expect(replaced == "a\u{FFFD}b")
}

@Test func cStringsCompareTheirBytes() throws {
    let here = Location(file: "source.rs", line: 1, column: 1)
    let short = cString([0x61])
    let long = cString([0x61, 0x62])
    #expect(try CStrs.Ord.cmp(short, long) == .Less)
    #expect(try CStrs.PartialEq<BytesSide, CowSide>.eq(short, .Borrowed(cString([0x61])), at: here))
    #expect(try !CStrs.PartialEq<BytesSide, BytesSide>.eq(short, long, at: here))
    #expect(CStrs.toOwned(short).elements == short.elements)
    #expect(CStrs.fromCow(.Borrowed(short)).capacity == 2)
}

@Test(.stdLocations) func theErrorsOfMakingACStringWriteAsRustDoes() throws {
    let nul = NulError(position: 1, bytes: Vec(elements: [0x61, 0]))
    #expect(try written { (formatter: Formatter) throws(Panic) in try NulError.Debug.fmt(nul, formatter) } == "NulError(1, [97, 0])")
    #expect(
        try written { (formatter: Formatter) throws(Panic) in try NulError.Display.fmt(nul, formatter) }
            == "nul byte found in provided data at position: 1")
    let interior = FromVecWithNulError(interior: 2, bytes: Vec(elements: [0]))
    #expect(
        try written { (formatter: Formatter) throws(Panic) in try FromVecWithNulError.Debug.fmt(interior, formatter) }
            == "FromVecWithNulError { error_kind: InteriorNul(2), bytes: [0] }")
    #expect(
        try written { (formatter: Formatter) throws(Panic) in
            try FromBytesWithNulError.Debug.fmt(.InteriorNul(3), formatter)
        } == "InteriorNul { position: 3 }")
    #expect(
        try written { (formatter: Formatter) throws(Panic) in
            try FromBytesWithNulError.Display.fmt(.NotNulTerminated, formatter)
        } == "data provided is not nul terminated")
    #expect(
        try written { (formatter: Formatter) throws(Panic) in
            try FromBytesUntilNulError.Debug.fmt(FromBytesUntilNulError(), formatter)
        } == "FromBytesUntilNulError(())")
    guard case .err(let error) = CStrs.intoString(cString([0xFF])) else {
        Issue.record("bytes that are not UTF-8 became text")
        return
    }
    #expect(
        try written { (formatter: Formatter) throws(Panic) in try IntoStringError.Debug.fmt(error, formatter) }
            == "IntoStringError { inner: \"\\xff\", error: Utf8Error { valid_up_to: 0, error_len: Some(1) } }")
    #expect(
        try written(width: 36) { (formatter: Formatter) throws(Panic) in try IntoStringError.Display.fmt(error, formatter) }
            == "C string contained non-utf8 bytes   ")
}

@Test func aCStrIsIndexedFromAPositionBeforeTheEndOfItsNul() throws {
    let text = cString([0x61, 0x62])
    #expect(try CStrs.index(text, RustRangeFrom(Swift.UInt(1), .checked), at: testPanicLocation).elements == [0x62, 0])
    #expect(try CStrs.index(text, RustRangeFrom(Swift.UInt(2), .checked), at: testPanicLocation).elements == [0])
    #expect(try CStrs.IndexFrom.index(text, RustRangeFrom(Swift.UInt(0), .checked), at: testPanicLocation).elements == text.elements)
    #expect(
        panicked { () throws(Panic) in try CStrs.index(text, RustRangeFrom(Swift.UInt(3), .checked), at: testPanicLocation) }
            == "index out of bounds: the len is 3 but the index is 3")
    // `Index::index` tracks its caller: the panic is where the C string is indexed.
    let indexed = Location(file: "indexed.rs", line: 2, column: 22)
    do {
        _ = try CStrs.IndexFrom.index(text, RustRangeFrom(Swift.UInt(4), .checked), at: indexed)
        Issue.record("an index past the nul gave a C string")
    } catch {
        #expect(error.location == indexed)
    }
}

@Test func theBytesOfACStringStopAtItsNul() throws {
    let stepped = CStrs.bytes(cString([0x61, 0x62]))
    #expect(try stepped.sizeHint() == (1, nil))
    #expect(try stepped.next() == 0x61)
    let copy = try CStrBytes.Clone.clone(stepped, at: testPanicLocation)
    #expect(try copy.count() == 1)
    #expect(try stepped.next() == 0x62)
    #expect(try stepped.sizeHint() == (0, 0))
    #expect(try stepped.next() == nil)
    #expect(try stepped.next() == nil)
    #expect(try copy.next() == 0x62)
    #expect(try CStrs.bytes(CStrs.empty()).sizeHint() == (0, 0))
}

@Test func theBytesOfACStringWriteTheirPointerAndMarker() throws {
    let stepped = CStrs.bytes(cString([0x61]))
    let signed = try written { (formatter: Formatter) throws(Panic) in
        try CStrBytes.Debug<CStrBytes.SignedChars>.fmt(stepped, formatter)
    }
    #expect(signed.hasPrefix("Bytes { ptr: 0x"))
    #expect(signed.hasSuffix(", phantom: PhantomData<&[i8]> }"))
    let unsigned = try written { (formatter: Formatter) throws(Panic) in
        try CStrBytes.Debug<CStrBytes.UnsignedChars>.fmt(stepped, formatter)
    }
    #expect(unsigned.hasSuffix(", phantom: PhantomData<&[u8]> }"))
}
