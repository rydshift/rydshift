import Testing

@testable import RydshiftMirror

// Rust's impls of `Future` and `Hasher` for a `&mut`, a box and a pin, each of which the runtime
// forwards to the impl of what it reaches.

/// A future that is ready once it has been polled as often as it counts.
private struct PolledCount: Equatable {
    var left: UInt8
}

private enum CountedFuture: FutureWitness {
    typealias Value = PolledCount
    typealias Output = UInt8
    static func poll(_ future: MutRef<PolledCount>, _ context: Context) throws(Panic) -> Poll<UInt8> {
        guard future.value.left == 0 else {
            future.value.left -= 1
            return .pending
        }
        return .ready(7)
    }
}

private func placed<Held>(_ held: Held) -> MutRef<Held> {
    let place = Place(held)
    return MutRef(get: { place.value }, set: { (written: Held) in place.value = written })
}

@Test func aBorrowedAndABoxedFuturePollWhatTheyReach() throws {
    let context = Context(fromWaker: Waker.noop)
    let counted = placed(PolledCount(left: 2))
    #expect(try MutRef<PolledCount>.Future<CountedFuture>.poll(placed(counted), context).isPending)
    #expect(
        try MutRef<PolledCount>.Future<CountedFuture>.poll(placed(counted), context, at: testPanicLocation).isPending)
    #expect(counted.value.left == 0)
    let boxed = Box(PolledCount(left: 1))
    #expect(try Box<PolledCount>.Future<CountedFuture>.poll(placed(boxed), context).isPending)
    #expect(boxed.value.left == 0)
    #expect(try Box<PolledCount>.Future<CountedFuture>.poll(placed(boxed), context, at: testPanicLocation).isReady)
}

@Test func aPinnedPointerOfTheProgramsPollsWhatItLends() throws {
    let context = Context(fromWaker: Waker.noop)
    let boxed = Box(PolledCount(left: 1))
    typealias Pinned = MutRef<Box<PolledCount>>.PinnedFuture<Box<PolledCount>.DerefMutPlace, CountedFuture>
    #expect(try Pinned.poll(placed(boxed), context).isPending)
    #expect(try Pinned.poll(placed(boxed), context, at: testPanicLocation).isReady)
}

@Test func aFunctionMadeOfABorrowGivesTheBorrowBack() throws {
    typealias Function = RydshiftMirror.Owning<Int32, Int32>
    let place = placed(Function({ (value: Int32) throws(Panic) -> Int32 in value * 2 }, drop: nil))
    let made = Function({ (value: Int32) throws(Panic) -> Int32 in try place.value.call(value) }, drop: nil)
        .keeping(place)
    #expect(try made.call(2) == 4)
    place.value = Function({ (value: Int32) throws(Panic) -> Int32 in value * 3 }, drop: nil)
    #expect(try made.call(2) == 6)
    let kept = made.programValue(Function.self)
    #expect(try kept.call(1) == 3)
    made.programPlace(Function.self).value = Function(
        { (value: Int32) throws(Panic) -> Int32 in value }, drop: nil)
    #expect(try place.value.call(9) == 9)
}

@Test func aReferenceHoldingAValueIsAPlaceOfItsOwn() {
    let reference = MutRef(holding: 3)
    let same = reference
    same.value = 4
    #expect(reference.value == 4)
}

@Test func aBoxedHasherIsTheHasherItHolds() throws {
    let boxed = Box(Recorder())
    typealias Boxed = Box<Recorder>.Hasher<Recorder.Hasher>
    try Boxed.writeU32(placed(boxed), 7)
    try Boxed.writeU8(placed(boxed), 1)
    #expect(boxed.value.calls == ["u32 7", "[1]"])
    #expect(try Boxed.finish(boxed) == 2)
}

// A range and the other iterators translated code names exchange in place, and what one held comes
// back as its own class.
@Test(.stdLocations) func aRangeReplacedInPlaceKeepsItsClass() throws {
    let current = RustRange<Int32>(1, 3)
    let place = current
    let previous: RustRange<Int32> = current.replace(with: RustRange(7, 9))
    #expect(place === current)
    #expect(previous.start == 1 && previous.end == 3)
    #expect(current.start == 7 && current.end == 9)
    let inclusive = RustRangeInclusive<Int32>(1, 1)
    _ = try inclusive.next()
    let ended: RustRangeInclusive<Int32> = inclusive.replace(with: RustRangeInclusive(5, 6))
    #expect(try ended.next() == nil)
    #expect(try inclusive.next() == 5)
}
