import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func anEnumHeldByNameIsWrittenAsItsDeriveWrites() throws {
    #expect(try debugged("Brace", NamedVariant.Debug.self) == "Brace")
    let padded = try formatted { (formatter: Formatter) in
        formatter.width = 12
        return try NamedVariant.Debug.fmt("Joint", formatter)
    }
    #expect(padded == "Joint")
}

@Test(.stdLocations) func errorKindsAreOrderedAndHashedByDeclaration() throws {
    #expect(try IoError.ErrorKindOrd.cmp("NotFound", "Other") == .Less)
    #expect(try IoError.ErrorKindOrd.cmp("Other", "Uncategorized") == .Less)
    #expect(try IoError.ErrorKindOrd.cmp("InProgress", "AddrInUse") == .Greater)
    #expect(try IoError.ErrorKindOrd.partialCmp("WouldBlock", "WouldBlock", at: testPanicLocation) == .Equal)
    #expect(try recorded("NotFound", IoError.ErrorKindHash.self) == ["\([UInt8](repeating: 0, count: 8))"])
    #expect(try recorded("Other", IoError.ErrorKindHash.self) == ["\([42] + [UInt8](repeating: 0, count: 7))"])
    #expect(try recorded("Uncategorized", IoError.ErrorKindHash.self) == ["\([43] + [UInt8](repeating: 0, count: 7))"])
}
