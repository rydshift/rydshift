import Testing
@testable import RydshiftMirror

/// A writer that takes at most two bytes a call, after one `Interrupted` error.
enum TwoAtATime: IoWriteWitness {
    typealias Value = [UInt8]
    nonisolated(unsafe) static var interrupted = false

    static func write(_ writer: MutRef<[UInt8]>, _ bytes: ArraySlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        if !interrupted {
            interrupted = true
            return .err(IoError.fromKind("Interrupted"))
        }
        let taken = bytes.prefix(2)
        writer.value.append(contentsOf: taken)
        return .ok(Swift.UInt(taken.count))
    }

    static func flush(_ writer: MutRef<[UInt8]>) -> RustResult<(), IoError> {
        .ok(())
    }
}

/// A writer that takes nothing.
enum TakesNothing: IoWriteWitness {
    typealias Value = [UInt8]

    static func write(_ writer: MutRef<[UInt8]>, _ bytes: ArraySlice<UInt8>) -> RustResult<Swift.UInt, IoError> {
        .ok(0)
    }

    static func flush(_ writer: MutRef<[UInt8]>) -> RustResult<(), IoError> {
        .ok(())
    }
}

@Test func writeAllWritesEveryByteTryingInterruptedWritesAgain() throws {
    var sink: [UInt8] = []
    let place = MutRef(get: { sink }, set: { value in sink = value })
    guard case .ok = try TwoAtATime.writeAll(place, [1, 2, 3, 4, 5][...]) else {
        Issue.record("write_all failed")
        return
    }
    #expect(sink == [1, 2, 3, 4, 5])
}

@Test func writeAllFailsWithWriteZeroWhereAWriteTakesNothing() throws {
    var sink: [UInt8] = []
    let place = MutRef(get: { sink }, set: { value in sink = value })
    guard case .err(let error) = try TakesNothing.writeAll(place, [1][...]) else {
        Issue.record("a write that takes nothing succeeded")
        return
    }
    #expect(IoError.kind(error) == "WriteZero")
}

@Test func aVectorTakesAndCountsEveryByte() throws {
    let vector = Vec<UInt8>(growth: .bytes)
    guard case .ok(let count) = try VecWrite.write(MutRef.of(vector), [7, 8][...]) else {
        Issue.record("a vector's write failed")
        return
    }
    #expect(count == 2)
    #expect(vector.elements == [7, 8])
}

@Test(.stdLocations) func aDequeTakesAndCountsEveryByteAtItsBack() throws {
    let deque = VecDeque<UInt8>(growth: .bytes)
    try deque.pushBack(6)
    guard case .ok(let count) = try VecDequeWrite.write(MutRef.of(deque), [7, 8][...]) else {
        Issue.record("a deque's write failed")
        return
    }
    #expect(count == 2)
    #expect(deque.elements == [6, 7, 8])
}

@Test func aSliceWritesAtItsFrontAndIsLeftToWhatItDidNotFill() throws {
    var storage: [UInt8] = [0, 0, 0, 0]
    let array = MutRef(get: { storage }, set: { (written: [UInt8]) in storage = written })
    var slice = MutSlice(array: array)
    let place = MutRef(get: { slice }, set: { (written: MutSlice<UInt8>) in slice = written })
    guard case .ok(let count) = try SliceWrite.write(place, [1, 2, 3][...]) else {
        Issue.record("a write to a slice failed")
        return
    }
    #expect(count == 3)
    #expect(slice.count == 1)
    guard case .err(let error) = try SliceWrite.writeAll(place, [4, 5][...]) else {
        Issue.record("a write of more than a slice holds succeeded")
        return
    }
    #expect(IoError.kind(error) == "WriteZero")
    #expect(slice.count == 0)
    #expect(storage == [1, 2, 3, 4])
}
