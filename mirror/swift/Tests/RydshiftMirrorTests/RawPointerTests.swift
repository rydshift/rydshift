import Testing

@testable import RydshiftMirror

private final class Held {}

/// A value an island keeps, at the island's address of it.
private struct Placed: IslandPlaced {
    let _handle: IslandHandle
}

/// A value an island keeps whose size only a pointer to it knows.
private struct WidePlaced: IslandPlaced {
    let _handle: IslandWideHandle
}

private typealias Objects = RawPointers.Objects<Held>
private let here = Location(file: "src/lib.rs", line: 1, column: 1)

@Test(.stdLocations) func anObjectPointerComparesAndOrdersByItsAddress() throws {
    let first = Held()
    let second = Held()
    let at: Held? = first
    #expect(try RawPointers.Thin<Objects>.eq(at, first, at: here))
    #expect(!(try RawPointers.Thin<Objects>.eq(at, second, at: here)))
    #expect(try RawPointers.Thin<Objects>.cmp(at, at) == .Equal)
    let ordered = Objects.address(first) < Objects.address(second)
    #expect(try RawPointers.Thin<Objects>.cmp(first, second) == (ordered ? .Less : .Greater))
    #expect(try RawPointers.Thin<Objects>.cmp(nil, first) == .Less)
    #expect(Objects.address(nil) == 0)
}

@Test(.stdLocations) func aNullPointerIsWrittenAsTheZeroAddress() throws {
    #expect(try formatted { formatter in try RawPointers.Thin<Objects>.fmt(nil, formatter) } == "0x0")
    let padded = try formatted { formatter in
        formatter.alternate = true
        return try RawPointers.Thin<Objects>.fmt(nil, formatter)
    }
    #expect(padded == "0x" + Swift.String(repeating: "0", count: Swift.UInt.bitWidth / 4))
    let held = Held()
    let shown = try formatted { formatter in try RawPointers.Referenced<Held>.fmt(held, formatter) }
    #expect(shown == "0x" + Swift.String(Objects.address(held), radix: 16))
}

@Test(.stdLocations) func aPointerToAValueAnIslandKeepsHasTheIslandsAddress() throws {
    let first = RawPointers.fixed(Placed(_handle: IslandHandle(address: 0x40)))
    let again = RawPointers.fixed(Placed(_handle: IslandHandle(address: 0x40)))
    let other = RawPointers.fixed(Placed(_handle: IslandHandle(address: 0x48)))
    typealias Kept = RawPointers.Kept<Placed>
    #expect(Kept.address(first) == 0x40)
    #expect(Kept.address(nil) == 0)
    #expect(Kept.same(first, again))
    #expect(!Kept.same(first, other))
    #expect(try RawPointers.Thin<Kept>.cmp(other, first) == .Greater)
    let shown = try formatted { formatter in
        try RawPointers.KeptReferenced<Placed>.fmt(Placed(_handle: IslandHandle(address: 0x40)), formatter)
    }
    #expect(shown == "0x40")
    let erased = Kept.erased(first)
    #expect(RawPointers.Erased.same(erased, Kept.erased(again)))
    #expect(!RawPointers.Erased.same(erased, Kept.erased(other)))
    #expect(RawPointers.Erased.address(erased) == 0x40)
    #expect(Kept.address(Kept.unerased(erased)) == 0x40)
    #expect(Kept.unerased(nil) == nil)
    #expect(Kept.erased(nil) == nil)
}

@Test(.stdLocations) func aWidePointerComparesAndHashesItsMetadataAfterItsAddress() throws {
    typealias Wide = RawPointers.Kept<WidePlaced>
    let short = RawPointers.fixed(WidePlaced(_handle: IslandWideHandle(address: 0x40, extent: 3)))
    let long = RawPointers.fixed(WidePlaced(_handle: IslandWideHandle(address: 0x40, extent: 4)))
    #expect(!Wide.same(short, long))
    #expect(try RawPointers.Thin<Wide>.cmp(short, long) == .Less)
    #expect(Wide.extent(short) == 3)
}

@Test func aPointerToAValueReadsItsPlace() throws {
    var count = 1
    let written = MutRef(get: { count }, set: { count = $0 })
    let pointer: MutRef<Int>? = written
    let place = RawPointers.dereferenced(pointer, at: Location(file: "src/lib.rs", line: 2, column: 3))
    place.value = 7
    #expect(count == 7)
    #expect(RawPointers.asRef(pointer) == 7)
    #expect(RawPointers.asRef(nil as MutRef<Int>?) == nil)
    #expect(RawPointers.fixed(3).value == 3)
}

@Test func aNullPointerToAZeroSizedValueReadsOneMadeOfNothing() {
    let place = RawPointers.place(nil as MutRef<()>?)
    #expect(place.value == ())
    let unit = RawPointers.unit()
    unit.value = ()
    #expect(unit.value == ())
}

@Test func anErasedPointerKeepsItsObject() {
    let held = Held()
    let erased = Objects.erased(held)
    #expect(erased === held)
    #expect(Objects.unerased(erased) === held)
    #expect(Objects.unerased(nil) == nil)
    #expect(RawPointers.Erased.unerased(erased, as: Held.self) === held)
    #expect(RawPointers.Erased.address(erased) == Objects.address(held))
    #expect(RawPointers.asRef(erased) != nil)
}

@Test(.stdLocations) func anAtomicPointerExchangesByAddress() throws {
    let first = Held()
    let second = Held()
    let atomic = RustAtomicPointer<Objects>(first)
    #expect(atomic.swap(second, .AcqRel) === first)
    guard case .err(let held) = try atomic.compareExchange(first, nil, .AcqRel, .Acquire) else {
        Issue.record("an exchange from a pointer the atomic does not hold held")
        return
    }
    #expect(held === second)
    guard case .ok(let replaced) = try atomic.compareExchange(second, nil, .AcqRel, .Acquire) else {
        Issue.record("an exchange from the pointer the atomic holds failed")
        return
    }
    #expect(replaced === second)
    #expect(try atomic.load(.Acquire) == nil)
    try atomic.store(first, .Release)
    #expect(atomic.getMut().value === first)
    #expect(try RustAtomicPointer<Objects>.Default.default().intoInner() == nil)
    #expect(throws: Panic.self) { try atomic.load(.Release) }
}

@Test(.stdLocations) func anAtomicPointerToAValueAnIslandKeepsExchangesByTheIslandsAddress() throws {
    typealias Kept = RawPointers.Kept<Placed>
    let atomic = RustAtomicPointer<Kept>(RawPointers.fixed(Placed(_handle: IslandHandle(address: 0x40))))
    let same = RawPointers.fixed(Placed(_handle: IslandHandle(address: 0x40)))
    guard case .ok = try atomic.compareExchange(same, nil, .SeqCst, .SeqCst) else {
        Issue.record("an exchange from a pointer at the address the atomic holds failed")
        return
    }
    #expect(try atomic.load(.SeqCst) == nil)
}

@Test func aPointerIsNullOnlyWhereItIsNil() {
    let none: MutRef<Int>? = nil
    #expect(RawPointers.isNull(none))
    #expect(!RawPointers.isNull(RawPointers.elementsPointer(Vec<Int>(growth: VecGrowth(size: 8, align: 8)))))
}
