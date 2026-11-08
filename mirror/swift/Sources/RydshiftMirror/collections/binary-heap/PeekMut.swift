/// `binary_heap::PeekMut`, the guard of a heap's greatest element, as Rust's: its first mutable
/// borrow sets the rest of the heap aside while the heap holds more than one, as Rust's leaks
/// them until the guard drops, so a guard that never drops leaves the heap holding the greatest
/// alone. Its drop puts them back and sifts the greatest down, where it was lent mutably.
public final class PeekMut<T> {
    var heap: BinaryHeap<T>
    /// The heap's whole array, set aside while the greatest is lent mutably: the heap holds a
    /// copy of the greatest alone, and nothing is copied either way.
    var setAside: [T]?

    init(_ heap: BinaryHeap<T>) {
        self.heap = heap
    }

    public func replace(with other: PeekMut<T>) -> PeekMut<T> {
        swap(with: other)
        return other
    }

    public func swap(with other: PeekMut<T>) {
        if self === other { return }
        Swift.swap(&heap, &other.heap)
        Swift.swap(&setAside, &other.setAside)
    }

    /// `Deref`: the greatest element.
    public var value: T {
        guard let greatest = heap.values.first else {
            fatalError("rydshift: a `PeekMut` of an empty heap")
        }
        return greatest
    }

    /// `DerefMut`: the place of the greatest element, the rest of the heap set aside the first
    /// time while there is a rest.
    public func place() -> MutRef<T> {
        if heap.values.count > 1 {
            setAside = heap.values
            heap.values = [value]
        }
        return MutRef(get: { self.value }, set: { (written: T) in self.heap.values[0] = written })
    }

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
        if restore() {
            try heap.siftDownRange(0, heap.values.count)
        }
    }

    /// `PeekMut::refresh`: the greatest sifted down where it was lent mutably, and whether
    /// another took its place.
    public func refresh() throws(Panic) -> Swift.Bool {
        guard restore() else { return false }
        return try heap.siftDownRange(0, heap.values.count) != 0
    }

    /// `PeekMut::pop`: the greatest, taken out, the rest put back unsifted as Rust's puts it. A
    /// comparison that panics drops it, by `dropElement` where it has glue, as `pop` does.
    public func pop(_ dropElement: ((T) throws(Panic) -> Void)? = nil) throws(Panic) -> T {
        _ = restore()
        guard let greatest = try heap.pop(dropElement) else {
            fatalError("rydshift: a `PeekMut` of an empty heap")
        }
        return greatest
    }
}

extension PeekMut {
    /// `PeekMut(greatest)`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = PeekMut<T>

        public static func fmt(_ value: PeekMut<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("PeekMut"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Held.fmt(value.value, inner) }])
        }
    }
}
