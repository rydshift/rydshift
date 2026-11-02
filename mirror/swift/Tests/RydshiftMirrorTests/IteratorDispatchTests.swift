import Testing

@testable import RydshiftMirror

private enum DispatchRecord {
    nonisolated(unsafe) static var entries: [Swift.String] = []
}

private enum DispatchCounting: IteratorImplWitness {
    typealias Value = Int32
    typealias Item = Int32

    static func next(_ iterator: MutRef<Int32>) throws(Panic) -> Int32? {
        guard iterator.value < 3 else { return nil }
        iterator.value += 1
        return iterator.value
    }

    static func _dropItem(_ item: Int32) throws(Panic) {}

    static func _dropValue(_ iterator: Int32) throws(Panic) {
        DispatchRecord.entries.append("drop at \(iterator)")
    }

    static func fold<Accumulated>(
        _ iterator: Int32, _ initial: Accumulated, _ folder: RydshiftMirror.Owning<Accumulated, Int32, Accumulated>
    ) throws(Panic) -> Accumulated {
        DispatchRecord.entries.append("own fold")
        return try consumingFold(iterator, initial) {
            (accumulated: Accumulated, item: Int32) throws(Panic) in
            try folder.call(accumulated, item)
        }
    }

    static func forEach(_ iterator: Int32, _ visitor: RydshiftMirror.Owning<Int32, Void>) throws(Panic) {
        DispatchRecord.entries.append("own for each")
        _ = try consumingFold(iterator, ()) { (_: Void, item: Int32) throws(Panic) in
            try visitor.call(item)
        }
    }
}

private enum DispatchInto: IntoIteratorWitness {
    typealias Value = Int32
    typealias Item = Int32
    typealias IntoIter = Int32
    typealias IntoIterBound0 = DispatchCounting

    static func intoIter(_ value: Int32) throws(Panic) -> Int32 { value }

    static func _dropIntoIter(_ iterator: Int32) throws(Panic) {
        DispatchRecord.entries.append("into drop at \(iterator)")
    }
}

@Suite(.serialized) struct IteratorDispatch {
    init() {
        DispatchRecord.entries = []
    }

    @Test(.stdLocations) func anOwnedProgramIteratorDispatchesFold() throws {
        let iterator: Iter<Int32> = RydshiftMirror.Stepped<DispatchCounting>(0)
        #expect(try iterator.fold(0) { total, item in total + item } == 6)
        #expect(DispatchRecord.entries == ["own fold", "drop at 3"])
    }

    @Test(.stdLocations) func anOwnedProgramIteratorDispatchesForEach() throws {
        let iterator: Iter<Int32> = RydshiftMirror.Stepped<DispatchCounting>(0)
        var visited: [Int32] = []
        try iterator.forEach { item in visited.append(item) }
        #expect(visited == [1, 2, 3])
        #expect(DispatchRecord.entries == ["own for each", "drop at 3"])
    }

    @Test(.stdLocations) func anIteratorMadeThroughIntoIteratorIsDropped() throws {
        let iterator = try madeIterator(0, DispatchInto.self)
        #expect(try iterator.collectVec().elements == [1, 2, 3])
        #expect(DispatchRecord.entries == ["into drop at 3"])
    }
}
