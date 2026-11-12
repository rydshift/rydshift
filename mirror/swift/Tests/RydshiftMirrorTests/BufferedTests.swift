import Testing
@testable import RydshiftMirror

/// A writer of each call's bytes as one entry, which takes at most `room` bytes in all and fails
/// past them.
enum Recording: IoWriteWitness {
    typealias Value = [Swift.String]
    nonisolated(unsafe) static var room = 100

    static func write(_ writer: MutRef<[Swift.String]>, _ bytes: ArraySlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        if room == 0 { return .err(IoError.fromKind("Other")) }
        let taken = bytes.prefix(room)
        room -= taken.count
        writer.value.append(Swift.String(decoding: taken, as: UTF8.self))
        return .ok(Swift.UInt(taken.count))
    }

    static func flush(_ writer: MutRef<[Swift.String]>) -> RustResult<(), IoError> {
        .ok(())
    }
}

/// A writer that panics in every write.
enum PanicsInWrite: IoWriteWitness {
    typealias Value = [Swift.String]

    static func write(_ writer: MutRef<[Swift.String]>, _ bytes: ArraySlice<UInt8>) throws(Panic)
        -> RustResult<Swift.UInt, IoError>
    {
        throw Panic("the writer panicked", at: testPanicLocation)
    }

    static func flush(_ writer: MutRef<[Swift.String]>) -> RustResult<(), IoError> {
        .ok(())
    }
}

@Suite(.serialized) struct BufferedWriterTests {
    @Test func holdsBackWhatFitsAndWritesStraightWhatFillsItsBuffer() throws {
        Recording.room = 100
        let writer = try BufWriter<[Swift.String]>.withCapacity(5, [], Recording.self)
        let place = MutRef(get: { writer }, set: { _ in })
        _ = try BufWriterWrite<[Swift.String]>.writeAll(place, Array("ab".utf8)[...])
        _ = try BufWriterWrite<[Swift.String]>.writeAll(place, Array("cd".utf8)[...])
        #expect(writer.inner.isEmpty)
        _ = try BufWriterWrite<[Swift.String]>.writeAll(place, Array("efghij".utf8)[...])
        #expect(writer.inner == ["abcd", "efghij"])
        #expect(writer.capacity() == 5)
    }

    @Test func givesBackTheErrorAndItselfWhereAFlushFails() throws {
        Recording.room = 3
        let writer = try BufWriter<[Swift.String]>.withCapacity(8, [], Recording.self)
        _ = try BufWriterWrite<[Swift.String]>.writeAll(MutRef(get: { writer }, set: { _ in }), Array("abcdef".utf8)[...])
        guard case .err(let error) = try writer.intoInner() else {
            Issue.record("a failed flush gave back the writer")
            return
        }
        #expect(IoError.kind(error.error()) == "Other")
        #expect(Array(error.intoInner().buffer()) == Array("def".utf8))
    }

    @Test func flushesNothingAsItDropsAfterItsWriterPanicked() throws {
        let writer = try BufWriter<[Swift.String]>.withCapacity(4, [], PanicsInWrite.self)
        let place = MutRef(get: { writer }, set: { _ in })
        _ = try BufWriterWrite<[Swift.String]>.writeAll(place, Array("ab".utf8)[...])
        #expect(throws: Panic.self) { try BufWriterWrite<[Swift.String]>.flush(place) }
        try writer.flushOnDrop()
        guard case .err = writer.intoParts().1 else {
            Issue.record("a writer whose inner writer panicked gave back its buffer as written")
            return
        }
    }

    @Test func lineWriterWritesWholeLinesThroughAndHoldsBackTheRest() throws {
        Recording.room = 100
        let writer = try LineWriter<[Swift.String]>.withCapacity(16, [], Recording.self)
        let place = MutRef(get: { writer }, set: { _ in })
        _ = try LineWriterWrite<[Swift.String]>.writeAll(place, Array("partial".utf8)[...])
        #expect(writer.getRef().isEmpty)
        _ = try LineWriterWrite<[Swift.String]>.writeAll(place, Array(" line\nnext".utf8)[...])
        #expect(writer.getRef() == ["partial line\n"])
        #expect(Array(writer.inner.buffer()) == Array("next".utf8))
    }
}

@Test func bufReaderHintCountsWhatItReadAheadWithItsReaders() {
    let reader = BufReader<ArraySlice<UInt8>>.withCapacity(4, [1, 2, 3][...])
    reader.pos = 1
    reader.filled = 3
    #expect(BufReaderHint<SliceHint>.lowerBound(reader) == 5)
    #expect(BufReaderHint<SliceHint>.upperBound(reader) == 5)
}
