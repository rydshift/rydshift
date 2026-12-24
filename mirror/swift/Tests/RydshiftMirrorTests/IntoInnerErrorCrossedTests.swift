import Testing

@testable import RydshiftMirror

/// A failed flush given back across a generic call keeps its error around the writer crossed.
@Test func aCrossedIntoInnerErrorKeepsItsErrorAroundTheCrossedWriter() {
    let failed = IntoInnerError<Int32>(7, IoError.fromKind("WriteZero"))
    let crossed = failed.crossedWriter("writer \(failed.writer)")
    #expect(crossed.intoInner() == "writer 7")
    #expect(IoError.kind(crossed.error()) == "WriteZero")
    let (error, writer) = crossed.intoParts()
    #expect(IoError.kind(error) == "WriteZero")
    #expect(writer == "writer 7")
}

/// Crossing leaves the original as it was, which still holds its own writer.
@Test func crossingAnIntoInnerErrorLeavesTheOriginal() {
    let failed = IntoInnerError<[UInt8]>([1, 2], IoError.fromKind("Other"))
    let crossed = failed.crossedWriter(failed.writer.count)
    #expect(crossed.writer == 2)
    #expect(failed.intoInner() == [1, 2])
}
