import Testing

@testable import RydshiftMirror

@Test(.stdLocations) func aStringIsWrittenToAsRustsFmtWriteIs() throws {
    let written = RustString(bytes: Array("a".utf8))
    #expect(try written.writeStr(Str("b")).isOk)
    #expect(try written.writeChar("c").isOk)
    #expect(try written.writeFmt(Arguments([placeholder(0, width: .literal(3))], [display(Int32(7))])).isOk)
    #expect(Swift.String(decoding: written.bytes, as: UTF8.self) == "abc  7")
    let argument = Argument { formatter throws(Panic) in try FmtError.Debug.fmt(FmtError(), formatter) }
    #expect(try text(Arguments([placeholder(0)], [argument])) == "Error")
}
