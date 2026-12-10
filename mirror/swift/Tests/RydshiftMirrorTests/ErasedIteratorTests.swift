import Testing

@testable import RydshiftMirror

// The erased witnesses of the iterator traits of a value of an associated type generic over
// parameters of its own, held as `Any`: each forwards to the impl's witness its `erased` gives,
// the iterator read back as the impl's type, and an impl's own method is the one called. Where
// the bound leaves the items open, the impl's are read as the `Any` that holds them.

private enum ErasedRecord {
    nonisolated(unsafe) static var entries: [Swift.String] = []
}

/// The items left, front first.
private struct Countdown {
    var items: [UInt8]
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

    static func count(_ iterator: Countdown) throws(Panic) -> Swift.UInt {
        ErasedRecord.entries.append("own count")
        return Swift.UInt(iterator.items.count)
    }

    static func owns(_ method: OwnedProvided) -> Swift.Bool { method == .max }

    static func max<Witness2: OrdWitness, Witness3: PartialOrdWitness, Witness4: PartialEqWitness>(
        _ param0: Countdown, _ witness2: Witness2.Type, _ witness3: Witness3.Type, _ witness4: Witness4.Type,
        _ caller: Location
    ) throws(Panic) -> UInt8? where Witness2.Value == UInt8, Witness3.Value == UInt8, Witness3.Other == UInt8,
        Witness4.Value == UInt8, Witness4.Other == UInt8 {
        ErasedRecord.entries.append("own max")
        return param0.items.max()
    }

    static func _dropItem(_ item: UInt8) throws(Panic) {}

    static func _dropValue(_ iterator: Countdown) throws(Panic) {
        ErasedRecord.entries.append("drop \(iterator.items)")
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
        ErasedRecord.entries.append("own len")
        return Swift.UInt(iterator.items.count)
    }
}

private enum CountdownClone: CloneWitness {
    typealias Value = Countdown

    static func clone(_ value: Countdown, at location: Location) throws(Panic) -> Countdown {
        Countdown(items: value.items + [0])
    }
}

/// An iterable of the crate's: its items, made the iterator.
private enum CountdownIterable: IntoIteratorWitness {
    typealias Value = [UInt8]
    typealias Item = UInt8
    typealias IntoIter = Countdown
    typealias IntoIterBound0 = CountdownIterator

    static func intoIter(_ value: [UInt8]) throws(Panic) -> Countdown { Countdown(items: value) }

    static func _dropIntoIter(_ iterator: Countdown) throws(Panic) {
        ErasedRecord.entries.append("drop made \(iterator.items)")
    }

    static func _dropValue(_ iterable: [UInt8]) throws(Panic) {}
}

/// What it was made of, or extended with, in order.
private struct Gathered {
    var items: [UInt8]
}

private enum GatheredExtend: ExtendWitness {
    typealias Value = Gathered
    typealias Item = UInt8

    static func extend<Iterable, Witness0: IntoIteratorWitness>(
        _ value: MutRef<Gathered>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == UInt8 {
        var iterator = try witness0.intoIter(iterable)
        let place = MutRef(get: { iterator }, set: { value in iterator = value })
        while let item = try Witness0.IntoIterBound0.next(place) { value.value.items.append(item) }
    }
}

private enum GatheredFrom: FromIteratorWitness {
    typealias Value = Gathered
    typealias Item = UInt8

    static func fromIter<Iterable, Witness0: IntoIteratorWitness>(
        _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Gathered where Witness0.Value == Iterable, Witness0.Item == UInt8 {
        var gathered = Gathered(items: [])
        try GatheredExtend.extend(MutRef(get: { gathered }, set: { value in gathered = value }), iterable, witness0, at: location)
        return gathered
    }
}

private enum GatheredSum: SumWitness {
    typealias Value = Gathered
    typealias Item = UInt8

    static func sum<Iterator, Witness0: IteratorWitness>(
        _ iterator: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Gathered where Witness0.Value == Iterator, Witness0.Item == UInt8 {
        Gathered(items: [UInt8(try Witness0.count(iterator))])
    }
}

private enum GatheredProduct: ProductWitness {
    typealias Value = Gathered
    typealias Item = UInt8

    static func product<Iterator, Witness0: IteratorWitness>(
        _ iterator: Iterator, _ witness0: Witness0.Type, at location: Location
    ) throws(Panic) -> Gathered where Witness0.Value == Iterator, Witness0.Item == UInt8 {
        var held = iterator
        let first = try Witness0.next(MutRef(get: { held }, set: { value in held = value }))
        return Gathered(items: first.map { value in [value] } ?? [])
    }
}

/// The erased witnesses of each bound, whose impl is the countdown's or the gathering's.
private enum ErasedCountdown: ErasedIterator {
    typealias Value = Any
    typealias Item = UInt8
    static var erased: any IteratorWitness.Type { CountdownIterator.self }
}

private enum ErasedCountdownBack: ErasedDoubleEndedIterator {
    typealias Value = Any
    typealias Bound0 = ErasedDoubleEndedIteratorIterator<Self, UInt8>
    static var erased: any DoubleEndedIteratorWitness.Type { CountdownBack.self }
}

private enum ErasedCountdownExact: ErasedExactSizeIterator {
    typealias Value = Any
    typealias Bound0 = ErasedExactSizeIteratorIterator<Self, UInt8>
    static var erased: any ExactSizeIteratorWitness.Type { CountdownExact.self }
}

private enum ErasedCountdownClone: ErasedClone {
    typealias Value = Any
    static var erased: any CloneWitness.Type { CountdownClone.self }
}

private enum ErasedIterable: ErasedIntoIterator {
    typealias Value = Any
    typealias Item = UInt8
    typealias IntoIter = Any
    typealias IntoIterBound0 = ErasedIntoIteratorIterator<Self>
    static var erased: any IntoIteratorWitness.Type { CountdownIterable.self }
}

private enum ErasedGatheredExtend: ErasedExtend {
    typealias Value = Any
    typealias Item = UInt8
    static var erased: any ExtendWitness.Type { GatheredExtend.self }
}

private enum ErasedGatheredFrom: ErasedFromIterator {
    typealias Value = Any
    typealias Item = UInt8
    static var erased: any FromIteratorWitness.Type { GatheredFrom.self }
}

private enum ErasedGatheredSum: ErasedSum {
    typealias Value = Any
    typealias Item = UInt8
    static var erased: any SumWitness.Type { GatheredSum.self }
}

private enum ErasedGatheredProduct: ErasedProduct {
    typealias Value = Any
    typealias Item = UInt8
    static var erased: any ProductWitness.Type { GatheredProduct.self }
}

/// The erased witnesses of bounds that leave the items open, which the enum holds as `Any`.
private enum OpenCountdown: ErasedIterator {
    typealias Value = Any
    typealias Item = Any
    static var erased: any IteratorWitness.Type { CountdownIterator.self }
}

private enum OpenCountdownBack: ErasedDoubleEndedIterator {
    typealias Value = Any
    typealias Bound0 = ErasedDoubleEndedIteratorIterator<Self, Any>
    static var erased: any DoubleEndedIteratorWitness.Type { CountdownBack.self }
}

private enum OpenGatheredExtend: ErasedExtend {
    typealias Value = Any
    typealias Item = Any
    static var erased: any ExtendWitness.Type { GatheredExtend.self }
}

private enum OpenGatheredFrom: ErasedFromIterator {
    typealias Value = Any
    typealias Item = Any
    static var erased: any FromIteratorWitness.Type { GatheredFrom.self }
}

private enum OpenGatheredSum: ErasedSum {
    typealias Value = Any
    typealias Item = Any
    static var erased: any SumWitness.Type { GatheredSum.self }
}

private enum OpenGatheredProduct: ErasedProduct {
    typealias Value = Any
    typealias Item = Any
    static var erased: any ProductWitness.Type { GatheredProduct.self }
}

/// The items of the countdown's iterable, read as `Any`.
private typealias OpenIterable = RecastIntoIteratorItems<CountdownIterable, Any>

/// A place of a value held as `Any`.
private func place(_ items: [UInt8]) -> (MutRef<Any>, () -> [UInt8]) {
    var held: Any = Countdown(items: items)
    return (MutRef(get: { held }, set: { value in held = value }), { (castOrAbort(held, Countdown.self, "Countdown")).items })
}

@Suite(.serialized) struct ErasedIterators {
    init() {
        ErasedRecord.entries = []
    }

    @Test(.stdLocations) func anErasedIteratorStepsThePlaceAsTheImplsIterator() throws {
        let (iterator, items) = place([3, 1, 4])
        #expect(try ErasedCountdown.next(iterator) == 3)
        #expect(items() == [1, 4])
        #expect(try ErasedCountdown.sizeHint(iterator.value) == (2, 2))
        #expect(try ErasedCountdown.nth(iterator, 1) == 4)
        #expect(items().isEmpty)
    }

    @Test(.stdLocations) func anErasedIteratorCallsTheImplsOwnMethods() throws {
        #expect(try ErasedCountdown.count(Countdown(items: [1, 2])) == 2)
        #expect(ErasedCountdown.owns(.max))
        #expect(!ErasedCountdown.owns(.min))
        let largest = try ErasedCountdown.max(
            Countdown(items: [2, 9, 4]), Integer<UInt8>.Ord.self, Integer<UInt8>.PartialOrd.self,
            Integer<UInt8>.PartialEq.self, Location(file: "erased.rs", line: 1, column: 1))
        #expect(largest == 9)
        #expect(ErasedRecord.entries == ["own count", "own max"])
    }

    @Test func anErasedIteratorDropsTheImplsIterator() throws {
        try ErasedCountdown._dropValue(Countdown(items: [5]))
        try IteratedGlue<ErasedCountdown>.drop(Countdown(items: [6]))
        #expect(ErasedRecord.entries == ["drop [5]", "drop [6]"])
    }

    @Test(.stdLocations) func anErasedIteratorsStandardDefaultsStepTheImpls() throws {
        let stepped: Iter<UInt8> = RydshiftMirror.Stepped<ErasedCountdown>(Countdown(items: [1, 2, 3]))
        #expect(try stepped.collectVec().elements == [1, 2, 3])
    }

    @Test(.stdLocations) func anErasedDoubleEndedIteratorStepsFromEitherEnd() throws {
        let (iterator, items) = place([3, 1, 4])
        #expect(try ErasedCountdownBack.nextBack(iterator) == 4)
        #expect(try ErasedCountdownBack.Bound0.next(iterator) == 3)
        #expect(items() == [1])
        let folded = try ErasedCountdownBack.rfold(
            Countdown(items: [1, 2, 3]), [UInt8](),
            RydshiftMirror.Owning({ (folded: [UInt8], item: UInt8) throws(Panic) in folded + [item] }, drop: nil))
        #expect(folded == [3, 2, 1])
        let flow = try ErasedCountdownBack.tryRfold(iterator, UInt8(0)) {
            (total: UInt8, item: UInt8) throws(Panic) -> Flow<UInt8, Void> in .proceed(total + item)
        }
        #expect(flow.proceeded == 1)
    }

    @Test func anErasedExactSizeIteratorIsMeasuredByTheImpls() throws {
        #expect(try ErasedCountdownExact.len(Countdown(items: [1, 2, 3])) == 3)
        let (iterator, _) = place([7])
        #expect(try ErasedCountdownExact.Bound0.next(iterator) == 7)
        #expect(ErasedRecord.entries == ["own len"])
    }

    @Test func aRecastWitnessReadsTheImplsIteratorAsTheErasedOne() throws {
        typealias Back = RecastDoubleEnded<ErasedCountdownBack, CountdownIterator>
        var held = Countdown(items: [1, 2, 3])
        let iterator = MutRef(get: { held }, set: { value in held = value })
        #expect(try Back.nextBack(iterator) == 3)
        #expect(held.items == [1, 2])
        #expect(try RecastExactSize<ErasedCountdownExact, CountdownIterator>.len(held) == 2)
        let cloned = try RecastClone<ErasedCountdownClone, Countdown>.clone(
            held, at: Location(file: "erased.rs", line: 2, column: 1))
        #expect(cloned.items == [1, 2, 0])
        var target = Countdown(items: [])
        try RecastClone<ErasedCountdownClone, Countdown>.cloneFrom(
            &target, held, at: Location(file: "erased.rs", line: 3, column: 1))
        #expect(target.items == [1, 2, 0])
    }

    @Test func anErasedIterableMakesAnIteratorHeldAsAny() throws {
        let made = try ErasedIterable.intoIter([4, 5] as [UInt8])
        var held: Any = made
        let iterator = MutRef(get: { held }, set: { value in held = value })
        #expect(try ErasedIterable.IntoIterBound0.next(iterator) == 4)
        try ErasedIterable._dropIntoIter(held)
        #expect(ErasedRecord.entries == ["drop made [5]"])
    }

    @Test func erasedGatheringsAreMadeAndExtendedByTheImpls() throws {
        let made = try ErasedGatheredFrom.fromIter([1, 2] as [UInt8], CountdownIterable.self, at: gatheringCall)
        var held: Any = made
        let place = MutRef(get: { held }, set: { value in held = value })
        try ErasedGatheredExtend.extend(place, [3] as [UInt8], CountdownIterable.self, at: gatheringCall)
        try ErasedGatheredExtend.extendOne(place, 4, nil, at: gatheringCall)
        #expect((castOrAbort(held, Gathered.self, "Gathered")).items == [1, 2, 3, 4])
        let summed = try ErasedGatheredSum.sum(Countdown(items: [7, 8]), CountdownIterator.self, at: gatheringCall)
        #expect((castOrAbort(summed, Gathered.self, "Gathered")).items == [2])
        let multiplied = try ErasedGatheredProduct.product(Countdown(items: [7, 8]), CountdownIterator.self, at: gatheringCall)
        #expect((castOrAbort(multiplied, Gathered.self, "Gathered")).items == [7])
    }

    @Test(.stdLocations) func anErasedIteratorOfOpenItemsReadsTheImplsAsAny() throws {
        let (iterator, items) = place([3, 1, 4])
        #expect(try OpenCountdown.next(iterator) as? UInt8 == 3)
        #expect(try OpenCountdown.nth(iterator, 1) as? UInt8 == 4)
        #expect(items().isEmpty)
        #expect(try OpenCountdown.count(Countdown(items: [1, 2])) == 2)
        let largest = try OpenCountdown.max(
            Countdown(items: [2, 9, 4]), HandedOrd<Integer<UInt8>.Ord, Any>.self,
            HandedPartialOrd<Integer<UInt8>.PartialOrd, Any, Any>.self,
            HandedPartialEq<Integer<UInt8>.PartialEq, Any, Any>.self,
            Location(file: "erased.rs", line: 4, column: 1))
        #expect(largest as? UInt8 == 9)
        let folded = try OpenCountdown.fold(
            Countdown(items: [5, 6]), [UInt8](),
            RydshiftMirror.Owning({ (folded: [UInt8], item: Any) throws(Panic) in folded + [castOrAbort(item, UInt8.self, "UInt8")] }, drop: nil))
        #expect(folded == [5, 6])
        // The provided `fold` takes the iterator by value and drops what it leaves of it.
        #expect(ErasedRecord.entries == ["own count", "own max", "drop []"])
    }

    @Test(.stdLocations) func anErasedDoubleEndedIteratorOfOpenItemsReadsTheImplsAsAny() throws {
        let (iterator, items) = place([3, 1, 4])
        #expect(try OpenCountdownBack.nextBack(iterator) as? UInt8 == 4)
        #expect(try OpenCountdownBack.Bound0.next(iterator) as? UInt8 == 3)
        #expect(items() == [1])
        let flow = try OpenCountdownBack.tryRfold(iterator, UInt8(10)) {
            (total: UInt8, item: Any) throws(Panic) -> Flow<UInt8, Void> in .proceed(total + (castOrAbort(item, UInt8.self, "UInt8")))
        }
        #expect(flow.proceeded == 11)
        let mapped = Flow<UInt8, Void>.proceed(2).mapProceed { (value: UInt8) in Swift.Int(value) * 3 }
        #expect(mapped.proceeded == 6)
    }

    @Test func gatheringsOfOpenItemsTakeInTheImplsItems() throws {
        let made = try OpenGatheredFrom.fromIter([1, 2] as [UInt8], OpenIterable.self, at: gatheringCall)
        var held: Any = made
        let place = MutRef(get: { held }, set: { value in held = value })
        try OpenGatheredExtend.extend(place, [3] as [UInt8], OpenIterable.self, at: gatheringCall)
        try OpenGatheredExtend.extendOne(place, UInt8(4), nil, at: gatheringCall)
        #expect((castOrAbort(held, Gathered.self, "Gathered")).items == [1, 2, 3, 4])
        let summed = try OpenGatheredSum.sum(Countdown(items: [7, 8]), RecastItems<CountdownIterator, Any>.self, at: gatheringCall)
        #expect((castOrAbort(summed, Gathered.self, "Gathered")).items == [2])
        let multiplied = try OpenGatheredProduct.product(
            Countdown(items: [7, 8]), RecastItems<CountdownIterator, Any>.self, at: gatheringCall)
        #expect((castOrAbort(multiplied, Gathered.self, "Gathered")).items == [7])
    }

    @Test func handedWitnessesReadTheirValuesAtAnotherType() throws {
        let branched = try HandedTry<TryOption<UInt8>, Any>.branch(UInt8?.some(3) as Any)
        #expect(branched.ok() == 3)
        #expect(try HandedTry<TryOption<UInt8>, Any>.fromOutput(5) as? UInt8? == .some(5))
        #expect(HandedCopy<Copied<UInt8>, Any>.copy(UInt8(6) as Any) as? UInt8 == 6)
        let made = try HandedIntoIterator<CountdownIterable, Any>.intoIter([4, 5] as [UInt8] as Any)
        #expect(made.items == [4, 5])
        var held = Countdown(items: [7, 8])
        let iterator = MutRef(get: { held }, set: { value in held = value })
        typealias Back = RecastDoubleEndedItems<CountdownBack, RecastItems<CountdownIterator, Any>>
        #expect(try Back.nextBack(iterator) as? UInt8 == 8)
        #expect(try Back.Bound0.next(iterator) as? UInt8 == 7)
        #expect(held.items.isEmpty)
    }
}
