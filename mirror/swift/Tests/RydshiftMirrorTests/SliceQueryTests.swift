import Testing

@testable import RydshiftMirror

/// The comparisons asked of probes, each the left value then the right.
private final class ProbeLog {
    var asked: [(Int32, Int32)] = []
}

/// A value whose comparisons write down which values they were asked of.
private struct Probe {
    let value: Int32
    let log: ProbeLog
}

private enum ProbeEq: PartialEqWitness {
    typealias Value = Probe
    typealias Other = Probe

    static func eq(_ value: Probe, _ other: Probe, at location: Location) throws(Panic) -> Swift.Bool {
        value.log.asked.append((value.value, other.value))
        return value.value == other.value
    }
}

private enum ProbeOrder: PartialOrdWitness {
    typealias Value = Probe
    typealias Other = Probe

    static func partialCmp(_ value: Probe, _ other: Probe, at location: Location) throws(Panic) -> Ordering? {
        value.log.asked.append((value.value, other.value))
        return Ordering.of(value.value, other.value)
    }
}

private func probes(_ values: [Int32], _ log: ProbeLog) -> ArraySlice<Probe> {
    values.map { (value: Int32) in Probe(value: value, log: log) }[...]
}

private func lefts(_ log: ProbeLog) -> [Int32] {
    log.asked.map { (pair: (Int32, Int32)) in pair.0 }
}

@Test(.stdLocations) func anAffixIsComparedWithTheNeedleOnTheLeft() throws {
    let log = ProbeLog()
    #expect(try Slices<Probe>.startsWith(probes([1, 2, 3], log), probes([10, 20], log), ProbeEq.self) == false)
    #expect(lefts(log) == [10])
    let ends = ProbeLog()
    #expect(try Slices<Probe>.endsWith(probes([1, 2, 3], ends), probes([2, 3], ends), ProbeEq.self))
    #expect(lefts(ends) == [2, 3])
    let longer = ProbeLog()
    #expect(try Slices<Probe>.startsWith(probes([1], longer), probes([1, 2], longer), ProbeEq.self) == false)
    #expect(longer.asked.isEmpty)
}

@Test(.stdLocations) func aSortedCheckAsksEveryPairOfAChunkBeforeItStops() throws {
    let log = ProbeLog()
    let values = (Int32(0)..<40).map { (index: Int32) in index == 3 ? 0 : index }
    #expect(try Slices<Probe>.isSorted(probes(values, log), ProbeOrder.self) == false)
    #expect(log.asked.count == 32)
    let short = ProbeLog()
    #expect(try Slices<Probe>.isSorted(probes([0, 1, 2, 0, 4, 5], short), ProbeOrder.self) == false)
    #expect(short.asked.count == 3)
    let whole = ProbeLog()
    #expect(try Slices<Probe>.isSorted(probes(Array(Int32(0)..<70), whole), ProbeOrder.self))
    #expect(whole.asked.count == 69)
    #expect(try Slices<Int32>.isSortedBy([1, 2, 2, 5]) { (left: Int32, right: Int32) throws(Panic) in left < right } == false)
}

@Test(.stdLocations) func aRepeatOfMoreThanAnAllocationHoldsPanics() throws {
    #expect(try Slices<Int32>.repeat([1, 2], 2, VecGrowth(size: 4, align: 4)).elements == [1, 2, 1, 2])
    #expect(try Slices<Int32>.repeat([], Swift.UInt.max, VecGrowth(size: 4, align: 4)).elements.isEmpty)
    #expect(panicked { () throws(Panic) in try Slices<Int32>.repeat([1], Swift.UInt.max / 2, VecGrowth(size: 4, align: 4)) } == "capacity overflow")
    #expect(panicked { () throws(Panic) in try Slices<Int32>.repeat([1, 2], Swift.UInt.max, VecGrowth(size: 4, align: 4)) } == "capacity overflow")
    let filled = Vec<Int32>(elements: [1, 2, 3])
    MutSlice(vector: filled).fill(4)
    #expect(filled.elements == [4, 4, 4])
}

/// What a splice dropped, in order; the drop of `fused` panics once it is written down.
private final class SpliceDrops {
    var log: [Int32] = []
    var fused: Int32? = nil

    func drop(_ value: Int32) throws(Panic) {
        log.append(value)
        if value == fused { try Panics.raise("drop of \(value)", at: testPanicLocation) }
    }
}

@Test(.stdLocations) func aSpliceOfValuesWithGluePutsItsReplacementsInAsItDrops() throws {
    let drops = SpliceDrops()
    let values = Vec<Int32>(elements: [1, 2, 3])
    let dropping = { (value: Int32) throws(Panic) in try drops.drop(value) }
    let splice = try values.splice(RustRange<Swift.UInt>(0, 2), { () throws(Panic) -> Iter<Int32> in
        Elements([9], .sequential).dropping(dropping)
    }).dropping(dropping)
    #expect(try splice.next() == 1)
    #expect(values.elements == [3])
    try splice.drop()
    #expect(drops.log == [2])
    #expect(values.elements == [9, 3])
    try splice.drop()
    #expect(values.elements == [9, 3])
}

@Test(.stdLocations) func aSpliceWhoseDropPanicsDropsTheRestThenTheReplacements() throws {
    let drops = SpliceDrops()
    drops.fused = 2
    let values = Vec<Int32>(elements: [1, 2, 3, 4])
    let dropping = { (value: Int32) throws(Panic) in try drops.drop(value) }
    let splice = try values.splice(RustRange<Swift.UInt>(1, 3), { () throws(Panic) -> Iter<Int32> in
        Elements([7, 8], .sequential).dropping(dropping)
    }).dropping(dropping)
    #expect(panicked { () throws(Panic) in try splice.drop() } == "drop of 2")
    #expect(drops.log == [2, 3, 7, 8])
    #expect(values.elements == [1, 4])
    let unsplit = SpliceDrops()
    #expect(panicked { () throws(Panic) in
        _ = try values.splice(RustRange<Swift.UInt>(1, 5), { () throws(Panic) -> Iter<Int32> in
            Elements([6], .sequential)
        }, unmade: { () throws(Panic) in try unsplit.drop(6) })
    } == "range end index 5 out of range for slice of length 2")
    #expect(unsplit.log == [6])
}
