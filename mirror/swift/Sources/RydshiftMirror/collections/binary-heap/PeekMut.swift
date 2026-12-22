/// `binary_heap::PeekMut`, the guard of a heap's greatest element, as Rust's: its first mutable
/// borrow sets the rest of the heap aside while the heap holds more than one, as Rust's leaks
/// them until the guard drops, so a guard that never drops leaves the heap holding the greatest
/// alone. Its drop puts them back and sifts the greatest down, where it was lent mutably.
public final class PeekMut<Element> {
    var heap: BinaryHeap<Element>
    /// The heap's whole array, set aside while the greatest is lent mutably: the heap holds a
    /// copy of the greatest alone, and nothing is copied either way.
    var setAside: [Element]?
    /// The guard of another heap's greatest it is a view of, where generic code that holds the
    /// elements otherwise was handed or gave back one: what it reads and writes is that guard's.
    var viewed: PeekMutView<Element>?

    /// Where the greatest lies, where the program reads that (`BinaryHeap.peekMutPlaced`).
    var lying: PlaceAddress?

    init(_ heap: BinaryHeap<Element>) {
        self.heap = heap
    }

    public func replace(with other: PeekMut<Element>) -> PeekMut<Element> {
        swap(with: other)
        return other
    }

    public func swap(with other: PeekMut<Element>) {
        if self === other { return }
        Swift.swap(&heap, &other.heap)
        Swift.swap(&setAside, &other.setAside)
        Swift.swap(&viewed, &other.viewed)
    }

    /// `Deref`: the greatest element.
    public var value: Element {
        if let viewed { return viewed.value() }
        guard let greatest = heap.values.first else {
            fatalError("rydshift: a `PeekMut` of an empty heap")
        }
        return greatest
    }

    /// `DerefMut`: the place of the greatest element, the rest of the heap set aside the first
    /// time while there is a rest.
    public func place() -> MutRef<Element> {
        if let viewed { return viewed.place().placed(at: lying) }
        if heap.values.count > 1 {
            setAside = heap.values
            heap.values = [value]
        }
        return MutRef(get: { self.value }, set: { (written: Element) in self.heap.values[0] = written })
            .placed(at: lying)
    }

    /// The greatest, as a reference that keeps where it lies.
    public var placed: MutRef<Element> { RawPointers.fixed(value, at: lying) }

    /// Puts back what a mutable borrow set aside: whether there was any.
    func restore() -> Swift.Bool {
        guard var whole = setAside else { return false }
        setAside = nil
        whole[0] = value
        heap.values = whole
        return true
    }

    /// The drop of the guard: the greatest sifted down where it was lent mutably.
    public func drop() throws(Panic) {
        if let viewed { return try viewed.drop() }
        if restore() {
            try heap.siftDownRange(0, heap.values.count)
        }
    }

    /// `PeekMut::refresh`: the greatest sifted down where it was lent mutably, and whether
    /// another took its place.
    public func refresh() throws(Panic) -> Swift.Bool {
        if let viewed { return try viewed.refresh() }
        guard restore() else { return false }
        return try heap.siftDownRange(0, heap.values.count) != 0
    }

    /// `PeekMut::pop`: the greatest, taken out, the rest put back unsifted as Rust's puts it. A
    /// comparison that panics drops it, by `dropElement` where it has glue, as `pop` does.
    public func pop(_ dropElement: ((Element) throws(Panic) -> Void)? = nil) throws(Panic) -> Element {
        if let viewed { return try viewed.pop(dropElement) }
        _ = restore()
        guard let greatest = try heap.pop(dropElement) else {
            fatalError("rydshift: a `PeekMut` of an empty heap")
        }
        return greatest
    }
}

extension PeekMut {
    /// `PeekMut(greatest)`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = PeekMut<Element>

        public static func fmt(_ value: PeekMut<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("PeekMut"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(value.value, inner) }])
        }
    }
}

/// What a guard that views another reads and writes through: the other guard's operations, each
/// element crossed toward the side that holds this one and crossed back as it is written.
struct PeekMutView<Element> {
    let value: () -> Element
    let place: () -> MutRef<Element>
    let drop: () throws(Panic) -> Void
    let refresh: () throws(Panic) -> Swift.Bool
    let pop: (((Element) throws(Panic) -> Void)?) throws(Panic) -> Element
}

extension PeekMut {
    /// `PeekMut<T>` as generic code that holds the heap's elements otherwise holds it: a view of
    /// this guard, whose greatest is this one's crossed by `toward`, and whose writes reach this
    /// one's place crossed back by `back`. Its drop and `pop` are this one's.
    public func crossed<Other>(_ toward: @escaping (Element) -> Other, _ back: @escaping (Other) -> Element) -> PeekMut<Other> {
        let original = self
        let made = PeekMut<Other>(heap.crossed(toward, back))
        made.viewed = PeekMutView<Other>(
            value: { toward(original.value) },
            place: { () -> MutRef<Other> in
                let place = original.place()
                return MutRef(get: { toward(place.value) }, set: { (written: Other) in place.value = back(written) })
            },
            drop: original.drop,
            refresh: original.refresh,
            pop: { (dropElement: ((Other) throws(Panic) -> Void)?) throws(Panic) -> Other in
                guard let dropElement else { return toward(try original.pop(nil)) }
                let dropping = { (element: Element) throws(Panic) in try dropElement(toward(element)) }
                return toward(try original.pop(dropping))
            })
        return made
    }
}
