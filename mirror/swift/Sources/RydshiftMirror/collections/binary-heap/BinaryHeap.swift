/// `BinaryHeap`, as Rust's: a vector, sifted with the same comparisons (`<=`, `>=`, `<` of
/// `PartialOrd`), so the order it holds its elements in, which iteration and `Debug` show, is
/// Rust's, and its capacity is the vector's. A hole that a panicking comparison leaves is filled
/// before the panic goes on. The heap is made with how its elements compare, as only its
/// construction is handed their impl.
public final class BinaryHeap<Held> {
    var data: Vec<Held>
    var le: (Held, Held, Location) throws(Panic) -> Swift.Bool
    var ge: (Held, Held, Location) throws(Panic) -> Swift.Bool
    var lt: (Held, Held, Location) throws(Panic) -> Swift.Bool
    /// The heap a copy lent to generic code was made of, whose guard one the copy gave back is.
    var origin: AnyObject?
    /// The heap a view of a place was made of (`placed`), which crossing the view back gives.
    var source: AnyObject?

    /// The vector's elements, changed in place.
    public var values: [Held] {
        get { data.elements }
        _modify { yield &data.elements }
    }

    init(
        _ data: Vec<Held>, _ le: @escaping (Held, Held, Location) throws(Panic) -> Swift.Bool,
        _ ge: @escaping (Held, Held, Location) throws(Panic) -> Swift.Bool,
        _ lt: @escaping (Held, Held, Location) throws(Panic) -> Swift.Bool
    ) {
        self.data = data
        self.le = le
        self.ge = ge
        self.lt = lt
    }

    public func replace(with other: BinaryHeap<Held>) -> BinaryHeap<Held> {
        swap(with: other)
        return other
    }

    public func swap(with other: BinaryHeap<Held>) {
        if self === other { return }
        data.swap(with: other.data)
        Swift.swap(&le, &other.le)
        Swift.swap(&ge, &other.ge)
        Swift.swap(&lt, &other.lt)
    }

    /// `BinaryHeap::new`: an empty vector that grows by `growth`.
    public static func new<Ordered: PartialOrdWitness>(_ ordered: Ordered.Type, _ growth: VecGrowth)
        -> BinaryHeap<Held>
    where Ordered.Value == Held, Ordered.Other == Held {
        made(Vec(growth: growth), ordered)
    }

    public enum Default<Ordered: PartialOrdWitness, Items: TableItemsKind>: DefaultWitness
    where Ordered.Value == Held, Ordered.Other == Held {
        public typealias Value = BinaryHeap<Held>

        public static func `default`() throws(Panic) -> BinaryHeap<Held> {
            BinaryHeap.new(Ordered.self, VecGrowth(Items.self))
        }
    }

    /// `BinaryHeap::with_capacity`.
    public static func withCapacity<Ordered: PartialOrdWitness>(
        _ capacity: Swift.UInt, _ ordered: Ordered.Type, _ growth: VecGrowth
    ) throws(Panic) -> BinaryHeap<Held> where Ordered.Value == Held, Ordered.Other == Held {
        made(try Vec.withCapacity(capacity, growth), ordered)
    }

    /// A heap of `data`, compared by `Ordered`.
    static func made<Ordered: PartialOrdWitness>(_ data: Vec<Held>, _ ordered: Ordered.Type)
        -> BinaryHeap<Held>
    where Ordered.Value == Held, Ordered.Other == Held {
        BinaryHeap(
            data,
            { (value: Held, other: Held, location: Location) throws(Panic) in
                try Ordered.le(value, other, at: location)
            },
            { (value: Held, other: Held, location: Location) throws(Panic) in
                try Ordered.ge(value, other, at: location)
            },
            { (value: Held, other: Held, location: Location) throws(Panic) in
                try Ordered.lt(value, other, at: location)
            })
    }

    /// `From<Vec<T>>` and `FromIterator`: the values gathered into a vector as `Vec`'s
    /// `FromIterator` gathers them, then rebuilt. A comparison that panics drops the heap's
    /// values as it unwinds, by `dropElement` where they have glue.
    public static func from<Ordered: PartialOrdWitness>(
        _ items: Iter<Held>, _ ordered: Ordered.Type, _ growth: VecGrowth,
        _ dropElement: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> BinaryHeap<Held> where Ordered.Value == Held, Ordered.Other == Held {
        let heap = made(try items.collectVec(growth), ordered)
        try heap.dropping(dropElement) { () throws(Panic) in try heap.rebuild() }
        return heap
    }

    /// `capacity`, `reserve`, `reserve_exact`, `shrink_to_fit` and `shrink_to`: the vector's.
    public var capacity: Swift.UInt { data.capacity }
    public func reserve(_ additional: Swift.UInt) throws(Panic) { try data.reserve(additional) }
    public func reserveExact(_ additional: Swift.UInt) throws(Panic) { try data.reserveExact(additional) }
    public func shrinkToFit() { data.shrinkToFit() }
    public func shrinkTo(_ minimum: Swift.UInt) { data.shrinkTo(minimum) }

    /// Runs `body`; a panic of it drops the values the heap holds, as the heap the method
    /// consumed unwinds.
    func dropping(_ dropElement: ((Held) throws(Panic) -> Void)?, _ body: () throws(Panic) -> Void) throws(Panic) {
        do {
            try body()
        } catch let panic {
            if let dropElement {
                let left = values
                Panics.unwinding(panic) { () throws(Panic) in try Panics.dropAll(left, dropElement) }
            }
            throw panic
        }
    }

    /// Runs `step` on the element at `position` taken out, which `step` moves a hole through;
    /// the element fills the hole where `step` leaves it, or where a panic does.
    func withHole(_ position: Swift.Int, _ step: (Held, inout Swift.Int) throws(Panic) -> Void) throws(Panic) -> Swift.Int {
        let element = values[position]
        var hole = position
        defer { values[hole] = element }
        try step(element, &hole)
        return hole
    }

    func moveHole(_ hole: inout Swift.Int, _ to: Swift.Int) {
        values[hole] = values[to]
        hole = to
    }

    /// `sift_up`: the element at `position` rises while it is above its parent.
    @discardableResult
    func siftUp(_ start: Swift.Int, _ position: Swift.Int) throws(Panic) -> Swift.Int {
        try withHole(position) { (element: Held, hole: inout Swift.Int) throws(Panic) in
            while hole > start {
                let parent = (hole - 1) / 2
                if try le(element, values[parent], StdLocations.current.collections.binaryHeapSiftUpLe) { return }
                moveHole(&hole, parent)
            }
        }
    }

    /// `sift_down_range`: the element at `position` sinks below `end` while a child is above it,
    /// and where it comes to rest.
    @discardableResult
    func siftDownRange(_ position: Swift.Int, _ end: Swift.Int) throws(Panic) -> Swift.Int {
        try withHole(position) { (element: Held, hole: inout Swift.Int) throws(Panic) in
            var child = 2 * hole + 1
            while child <= Swift.max(end - 2, 0) {
                if try le(
                    values[child], values[child + 1],
                    StdLocations.current.collections.binaryHeapSiftDownChildrenLe
                ) { child += 1 }
                if try ge(
                    element, values[child], StdLocations.current.collections.binaryHeapSiftDownElementGe
                ) { return }
                moveHole(&hole, child)
                child = 2 * hole + 1
            }
            if child == end - 1,
                try lt(element, values[child], StdLocations.current.collections.binaryHeapSiftDownLastLt)
            {
                moveHole(&hole, child)
            }
        }
    }

    /// `sift_down_to_bottom`: down to a leaf along the greater children, then up again.
    func siftDownToBottom(_ position: Swift.Int) throws(Panic) {
        let end = values.count
        let bottom = try withHole(position) { (_: Held, hole: inout Swift.Int) throws(Panic) in
            var child = 2 * hole + 1
            while child <= Swift.max(end - 2, 0) {
                if try le(
                    values[child], values[child + 1],
                    StdLocations.current.collections.binaryHeapSiftDownToBottomChildrenLe
                ) { child += 1 }
                moveHole(&hole, child)
                child = 2 * hole + 1
            }
            if child == end - 1 { moveHole(&hole, child) }
        }
        try siftUp(position, bottom)
    }

    func rebuild() throws(Panic) {
        var node = values.count / 2 - 1
        while node >= 0 {
            try siftDownRange(node, values.count)
            node -= 1
        }
    }

    /// `rebuild_tail`: the elements from `start` on sifted up, or the whole heap rebuilt,
    /// whichever Rust reckons cheaper.
    func rebuildTail(_ start: Swift.Int) throws(Panic) {
        let length = values.count
        if start == length { return }
        let tail = length - start
        let better =
            start < tail ? true : length <= 2048 ? 2 * length < tail * lengthLog2(start) : 2 * length < tail * 11
        if better {
            try rebuild()
        } else {
            for index in start..<values.count { try siftUp(0, index) }
        }
    }

    public func push(_ value: Held) throws(Panic) {
        try data.push(value)
        try siftUp(0, values.count - 1)
    }

    /// The greatest value, its place taken by the last. A comparison that panics drops the
    /// greatest, by `dropElement` where it has glue, as the closure that holds it unwinds.
    public func pop(_ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic) -> Held? {
        guard var item = values.popLast() else { return nil }
        if !values.isEmpty {
            Swift.swap(&item, &values[0])
            do {
                try siftDownToBottom(0)
            } catch let panic {
                if let dropElement {
                    let popped = item
                    Panics.unwinding(panic) { () throws(Panic) in try dropElement(popped) }
                }
                throw panic
            }
        }
        return item
    }

    public func peek() -> Held? { values.first }

    /// `peek_mut`: the guard of the greatest element, where there is one.
    public func peekMut() -> PeekMut<Held>? { values.isEmpty ? nil : PeekMut(self) }
    public var len: Swift.UInt { Swift.UInt(values.count) }
    public var isEmpty: Swift.Bool { values.isEmpty }
    public func iter() -> Elements<Held> { Elements(values, .coercible) }
    /// `clear`, a drain dropped at once: each value dropped in the order the heap holds them;
    /// once one panics, the rest are dropped as the panic unwinds.
    public func clear(_ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic) {
        let taken = values
        values.removeAll(keepingCapacity: true)
        guard let dropElement else { return }
        try Panics.dropAll(taken, dropElement)
    }

    public func drain() -> Elements<Held> {
        let taken = values
        values.removeAll(keepingCapacity: true)
        return Elements(taken, .sequential)
    }

    /// Runs `body`, then rebuilds the heap from the position it ends with, however it ends, as
    /// Rust's `RebuildOnDrop` does: a panic of the rebuild while `body`'s unwinds aborts.
    func rebuilding(_ body: (inout Swift.Int) throws(Panic) -> Void, from start: Swift.Int) throws(Panic) {
        var from = start
        do {
            try body(&from)
        } catch let panic {
            let rebuiltFrom = from
            Panics.unwinding(panic) { () throws(Panic) in try rebuildTail(rebuiltFrom) }
            throw panic
        }
        try rebuildTail(from)
    }

    /// `retain`: the vector's, which drops each value it removes as it removes it, by
    /// `dropElement` where they have glue, then the heap rebuilt from the first value removed,
    /// however it ends. A panic of `keep` or of a drop keeps the values not yet asked about.
    public func retain(_ keep: (Held) throws(Panic) -> Swift.Bool, _ dropElement: ((Held) throws(Panic) -> Void)? = nil)
        throws(Panic)
    {
        try rebuilding({ (firstRemoved: inout Swift.Int) throws(Panic) in
            var kept = 0
            var asked = 0
            defer { values.removeSubrange(kept..<asked) }
            while asked < values.count {
                let value = values[asked]
                let keeps = try keep(value)
                asked += 1
                if keeps {
                    values[kept] = value
                    kept += 1
                    continue
                }
                if asked - 1 < firstRemoved { firstRemoved = asked - 1 }
                try dropElement?(value)
            }
        }, from: values.count)
    }

    /// `extend`: the values appended as a vector's `extend` appends them, then the heap rebuilt
    /// from where they start, however it ends.
    public func extend(_ items: Iter<Held>) throws(Panic) {
        try rebuilding({ (_: inout Swift.Int) throws(Panic) in
            try data.extend(items)
        }, from: values.count)
    }

    /// `append`: the shorter heap's values added to the longer one's, which the result keeps.
    public func append(_ other: BinaryHeap<Held>) throws(Panic) {
        if values.count < other.values.count { Swift.swap(&data, &other.data) }
        let start = values.count
        try data.append(other.data)
        try rebuildTail(start)
    }

    /// `into_sorted_vec`: the greatest swapped to the end, again and again. A comparison that
    /// panics drops the heap's values as the heap it consumed unwinds.
    public func intoSortedVec(_ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic) -> Vec<Held> {
        try dropping(dropElement) { () throws(Panic) in
            var end = values.count - 1
            while end > 0 {
                values.swapAt(0, end)
                try siftDownRange(0, end)
                end -= 1
            }
        }
        return data
    }

    /// `into_vec`: the heap's vector.
    public func intoVec() -> Vec<Held> { data }
}

extension BinaryHeap {
    /// Its elements in the order the heap holds them.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = BinaryHeap<Held>

        public static func fmt(_ value: BinaryHeap<Held>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.values, Element.self)
        }
    }

    /// The vector cloned as it is, in the heap's order, as a vector's clone is.
    public enum Clone<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where Element.Value == Held, Glue.Value == Held {
        public typealias Value = BinaryHeap<Held>

        public static func clone(_ value: BinaryHeap<Held>, at location: Location) throws(Panic) -> BinaryHeap<Held> {
            let cloned = try Vec.cloned(
                value.values, Element.self, value.data.growth, Glue.drop)
            return BinaryHeap(cloned, value.le, value.ge, value.lt)
        }

        public static func cloneFrom(
            _ value: inout BinaryHeap<Held>, _ source: BinaryHeap<Held>, at location: Location
        ) throws(Panic) {
            let common = Swift.min(value.data.elements.count, source.data.elements.count)
            for index in 0..<common {
                try Element.cloneFrom(
                    &value.data.elements[index], source.data.elements[index],
                    at: StdLocations.current.slices.sliceCloneIntoElement)
            }
            if value.data.elements.count > common {
                let removed = Array(value.data.elements[common...])
                value.data.elements.removeLast(value.data.elements.count - common)
                try Panics.dropAll(removed, Glue.drop)
            }
            for index in common..<source.data.elements.count {
                try value.data.push(try Element.clone(
                    source.data.elements[index], at: StdLocations.current.collections.vecCloneElement))
            }
        }
    }
}

extension BinaryHeap {
    /// The heap turned into an iterator of its elements, in the order it holds them: its
    /// vector's buffer, which a `collect` gathers in place as Rust's `InPlaceIterable` does,
    /// though it is not the vector's own `IntoIter`.
    public func intoIter() -> Elements<Held> {
        let iterator = Elements(values, .sequential)
        iterator.buffer = VecBuffer(growth: data.growth, cap: data.cap, lying: data.knownLying)
        iterator.direct = false
        values.removeAll()
        return iterator
    }
}
