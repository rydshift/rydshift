import Testing

@testable import RydshiftMirror

// The recasting witness of `Iterator` and of the traits that take in or are made of an iterator's
// items, which forward to a witness of the other side's types through recasters.

private enum StrandRecord {
    nonisolated(unsafe) static var entries: [Swift.String] = []
}

/// Strands of beads left to give, front first.
private struct Strands {
    var strands: [Vec<Int32>]
}

/// An impl of `Iterator` of strands that writes its own `count`.
private enum StrandsIterator: IteratorImplWitness {
    typealias Value = Strands
    typealias Item = Vec<Int32>

    static func next(_ iterator: MutRef<Strands>) throws(Panic) -> Vec<Int32>? {
        guard !iterator.value.strands.isEmpty else { return nil }
        return iterator.value.strands.removeFirst()
    }

    static func sizeHint(_ iterator: Strands) throws(Panic) -> SizeHint {
        (Swift.UInt(iterator.strands.count), Swift.UInt(iterator.strands.count))
    }

    static func count(_ iterator: Strands) throws(Panic) -> Swift.UInt {
        StrandRecord.entries.append("own count")
        return Swift.UInt(iterator.strands.count)
    }

    static func _dropItem(_ item: Vec<Int32>) throws(Panic) {}

    static func _dropValue(_ iterator: Strands) throws(Panic) {}
}

/// Strands of beads held as vectors of `Any`, as generic code holds a vector of a value it erases.
private typealias ErasedStrand = VecRecaster<CastRecaster<Int32, Any>>

private typealias Recast = RecastingIterator<StrandsIterator, SameRecaster<Strands>, ErasedStrand>

private func beads(_ strand: Vec<Any>) -> [Int32] {
    strand.elements.map { value in castOrAbort(value, Int32.self, "Int32") }
}

@Test func aRecastingIteratorGivesEachItemMadeAndCallsTheImplsOwnMethods() throws {
    var strands = Strands(strands: [Vec(elements: [1, 2]), Vec(elements: [3])])
    let place = MutRef(get: { strands }, set: { value in strands = value })
    let first = try #require(try Recast.next(place))
    #expect(beads(first) == [1, 2])
    #expect(strands.strands.count == 1)
    StrandRecord.entries = []
    #expect(try Recast.count(strands) == 1)
    #expect(StrandRecord.entries == ["own count"])
    #expect(try Recast.sizeHint(strands) == (1, 1))
}

/// A total of the beads of each strand, as a crate's `Sum` of strands is.
private enum BeadTotal: SumWitness {
    typealias Value = Int32
    typealias Item = Vec<Int32>

    static func sum<Iterator, Witness0: IteratorWitness>(_ iterator: Iterator, _ witness0: Witness0.Type, at location: Location)
        throws(Panic) -> Int32 where Witness0.Value == Iterator, Witness0.Item == Vec<Int32>
    {
        var held = iterator
        let place = MutRef(get: { held }, set: { value in held = value })
        var total: Int32 = 0
        while let strand = try Witness0.next(place) {
            total += strand.elements.reduce(0, +)
        }
        return total
    }
}

@Test func aRecastingSumReadsTheItemsItIsHandedAsTheHandedWitnessTakesThem() throws {
    typealias ErasedTotal = RecastingSum<BeadTotal, SameRecaster<Int32>, ErasedStrand>
    let total = try ErasedTotal.sum(
        Strands(strands: [Vec(elements: [1, 2]), Vec(elements: [3])]),
        RecastingIterator<StrandsIterator, SameRecaster<Strands>, ErasedStrand>.self, at: gatheringCall)
    #expect(total == 6)
}
