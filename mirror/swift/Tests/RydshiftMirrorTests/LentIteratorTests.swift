import Testing

@testable import RydshiftMirror

// Rust's impls of the iterator traits for `&mut Box<I>`, whose borrow is the box itself: each steps
// the box where it is, by the box's own witness, and drops nothing of it.

private struct Countdown {
    var items: [UInt8]
}

private enum CountdownDrops {
    nonisolated(unsafe) static var entries: [[UInt8]] = []
}

private enum CountdownIterator: IteratorImplWitness {
    typealias Value = Countdown
    typealias Item = UInt8

    static func next(_ iterator: MutRef<Countdown>) throws(Panic) -> UInt8? {
        guard !iterator.value.items.isEmpty else { return nil }
        return iterator.value.items.removeFirst()
    }

    static func sizeHint(_ iterator: Countdown) throws(Panic) -> SizeHint {
        (Swift.UInt(iterator.items.count), Swift.UInt(iterator.items.count))
    }

    static func _dropItem(_ item: UInt8) throws(Panic) {}

    static func _dropValue(_ iterator: Countdown) throws(Panic) {
        CountdownDrops.entries.append(iterator.items)
    }
}

private enum CountdownBack: DoubleEndedIteratorWitness {
    typealias Value = Countdown
    typealias Bound0 = CountdownIterator

    static func nextBack(_ iterator: MutRef<Countdown>) throws(Panic) -> UInt8? {
        iterator.value.items.popLast()
    }
}

private enum CountdownExact: ExactSizeIteratorWitness {
    typealias Value = Countdown
    typealias Bound0 = CountdownIterator

    static func len(_ iterator: Countdown) throws(Panic) -> Swift.UInt {
        Swift.UInt(iterator.items.count) + 10
    }
}

private typealias Boxed = Box<Countdown>
private typealias Glue = NoGlue<UInt8>
private typealias Lent = LentIterator<Boxed.Iterator<CountdownIterator, Glue>, Glue>
private typealias LentBack = LentDoubleEndedIterator<Boxed.DoubleEndedIterator<CountdownBack, Glue>, Glue>
private typealias LentExact = LentExactSizeIterator<Boxed.ExactSizeIterator<CountdownExact, Glue>, Glue>

private func digits() -> RydshiftMirror.Owning<Swift.UInt32, UInt8, Swift.UInt32> {
    RydshiftMirror.Owning(
        { (sum: Swift.UInt32, item: UInt8) throws(Panic) -> Swift.UInt32 in sum * 10 + Swift.UInt32(item) }, drop: nil)
}

private func place(_ boxed: Boxed) -> MutRef<Boxed> {
    let held = Place(boxed)
    return MutRef(get: { held.value }, set: { (written: Boxed) in held.value = written })
}

@Suite(.serialized) struct LentIterators {
    @Test(.stdLocations) func aLentBoxIsSteppedWhereItIs() throws {
        CountdownDrops.entries = []
        let boxed = Boxed(Countdown(items: [1, 2, 3, 4, 5]))
        #expect(try Lent.next(place(boxed)) == 1)
        #expect(try Lent.nth(place(boxed), 1) == 3)
        #expect(try Lent.sizeHint(boxed) == (2, 2))
        #expect(boxed.value.items == [4, 5])
        #expect(try Lent.fold(boxed, 0, digits()) == 45)
        #expect(boxed.value.items.isEmpty)
        #expect(CountdownDrops.entries.isEmpty)
    }

    @Test(.stdLocations) func aFoldThatStopsLeavesTheRest() throws {
        let boxed = Boxed(Countdown(items: [1, 2, 3]))
        let flow = try Lent.tryFold(place(boxed), 0) {
            (sum: Swift.UInt32, item: UInt8) throws(Panic) -> Flow<Swift.UInt32, UInt8> in
            item == 2 ? .stop(item) : .proceed(sum + Swift.UInt32(item))
        }
        guard case .stop(2) = flow else {
            Issue.record("the fold did not stop at 2")
            return
        }
        #expect(boxed.value.items == [3])
    }

    @Test(.stdLocations) func aLentBoxIsSteppedFromItsBackAndCounted() throws {
        CountdownDrops.entries = []
        let boxed = Boxed(Countdown(items: [1, 2, 3, 4, 5]))
        #expect(try LentExact.len(boxed) == 15)
        #expect(try LentBack.nextBack(place(boxed)) == 5)
        #expect(try LentBack.nthBack(place(boxed), 1) == 3)
        #expect(try LentBack.rfold(boxed, 0, digits()) == 21)
        #expect(boxed.value.items.isEmpty)
        #expect(CountdownDrops.entries.isEmpty)
    }
}
