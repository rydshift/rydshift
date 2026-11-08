/// `VecDeque<T>`: its elements in a ring the deque alone holds, from `head` on, wrapping round,
/// and `RawVec`'s cap, which grows as Rust's does by the layout of its elements (`growth`). The
/// ring's own size is the runtime's: what the deque shows of its room is the cap. A move of a
/// deque shares the object, so a `&mut` of a deque is the deque itself.
public final class VecDeque<T> {
    var ring: [T?]
    var head = 0
    var count = 0
    var growth: VecGrowth
    var cap: Cap

    init(ring: [T?], count: Swift.Int, growth: VecGrowth, cap: Cap) {
        self.ring = ring
        self.count = count
        self.growth = growth
        self.cap = cap
    }

    /// `VecDeque::new`.
    public convenience init(growth: VecGrowth) {
        self.init(ring: [], count: 0, growth: growth, cap: 0)
    }

    /// `VecDeque::with_capacity`.
    public static func withCapacity(_ capacity: Swift.UInt, _ growth: VecGrowth) throws(Panic) -> VecDeque<T> {
        VecDeque(ring: [], count: 0, growth: growth, cap: try growth.checked(capacity))
    }

    /// A deque of `elements` in their order, in a buffer of `cap`.
    convenience init(elements: [T], growth: VecGrowth, cap: Cap) {
        self.init(
            ring: elements.map { (element: T) -> T? in element }, count: elements.count, growth: growth,
            cap: cap)
    }

    /// `FromIterator`, and `From` of an array or a vector: a vector's own `IntoIter`, and a
    /// deque's, become the deque in the buffer they hold; any other iterator is gathered into a
    /// vector as `Vec`'s `FromIterator` gathers it, whose buffer the deque takes.
    public static func gathered(_ items: Iter<T>, _ growth: VecGrowth) throws(Panic) -> VecDeque<T> {
        if let elements = items as? Elements<T>,
            let buffer = elements.direct ? elements.buffer : elements.dequeBuffer
        {
            let held = Swift.Array(elements.elements[elements.front..<elements.back])
            elements.front = elements.back
            return VecDeque(elements: held, growth: buffer.growth, cap: buffer.cap)
        }
        let vector = try items.collectVec(growth)
        return VecDeque(elements: vector.elements, growth: vector.growth, cap: vector.cap)
    }

    /// `Vec::from` of the deque: its elements, made contiguous, in its buffer.
    public func intoVec() -> Vec<T> {
        let vector = Vec(elements: elements, growth: growth, cap: cap)
        forget()
        return vector
    }

    /// `capacity`: `usize::MAX` for zero-sized elements.
    public var capacity: Swift.UInt { growth.capacity(cap, of: "deque") }

    /// `reserve` and `reserve_exact`, whose sum of the length and what is asked for must not
    /// overflow, as Rust's `expect` checks it.
    public func reserve(_ additional: Swift.UInt) throws(Panic) {
        try checkedRoom(additional, at: StdLocations.current.collections.vecDequeReserve)
        cap = try growth.reserved(cap, len, additional)
    }

    public func reserveExact(_ additional: Swift.UInt) throws(Panic) {
        try checkedRoom(additional, at: StdLocations.current.collections.vecDequeReserveExact)
        cap = try growth.reservedExactly(cap, len, additional)
    }

    func checkedRoom(_ additional: Swift.UInt, at location: Location) throws(Panic) {
        if len.addingReportingOverflow(additional).overflow {
            try Panics.raise("capacity overflow", at: location)
        }
    }

    /// How many elements fit before the deque grows, where its layout and cap are known.
    var room: Swift.UInt? {
        guard let element = growth.element, let held = cap else { return nil }
        return element.isZeroSized ? Swift.UInt.max : held
    }

    /// `shrink_to_fit` and `shrink_to`.
    public func shrinkToFit() { cap = growth.shrunk(cap, len, to: 0) }
    public func shrinkTo(_ minimum: Swift.UInt) { cap = growth.shrunk(cap, len, to: minimum) }

    /// Where the element `index` from the front is in the ring.
    func slot(_ index: Swift.Int) -> Swift.Int {
        let position = head + index
        return position < ring.count ? position : position - ring.count
    }

    /// The element `index` from the front, which there is.
    func element(_ index: Swift.Int) -> T {
        guard let held = ring[slot(index)] else { preconditionFailure("a deque's element is missing") }
        return held
    }

    /// The elements, front to back.
    public var elements: [T] {
        (0..<count).map(element)
    }

    /// Stores `elements` contiguously without changing the allocation's reported capacity.
    func replaceElements(_ elements: [T]) {
        ring = elements.map { (element: T) -> T? in element }
        head = 0
        count = elements.count
    }

    /// `make_contiguous`: moves the wrapped parts together and lends all elements mutably.
    public func makeContiguous() -> MutSlice<T> {
        replaceElements(elements)
        return MutSlice(deque: self)
    }

    /// Makes room for one more: the cap grown as `RawVec::grow_one` grows a full buffer, and the
    /// ring unwound into a larger one where it is full.
    func grow() throws(Panic) {
        cap = try growth.grownByOne(cap, len)
        guard count == ring.count else { return }
        var larger = [T?](repeating: nil, count: Swift.max(4, ring.count * 2))
        for index in 0..<count { larger[index] = ring[slot(index)] }
        ring = larger
        head = 0
    }

    public var len: Swift.UInt { Swift.UInt(count) }
    public var isEmpty: Swift.Bool { count == 0 }

    public func pushBack(_ value: T) throws(Panic) {
        try grow()
        ring[slot(count)] = value
        count += 1
    }

    public func pushFront(_ value: T) throws(Panic) {
        try grow()
        head = head == 0 ? ring.count - 1 : head - 1
        ring[head] = value
        count += 1
    }

    public func popBack() -> T? {
        guard count > 0 else { return nil }
        count -= 1
        let index = slot(count)
        defer { ring[index] = nil }
        return ring[index]
    }

    public func popFront() -> T? {
        guard count > 0 else { return nil }
        let taken = ring[head]
        ring[head] = nil
        head = slot(1)
        count -= 1
        if count == 0 { head = 0 }
        return taken
    }

    public func front() -> T? { count > 0 ? element(0) : nil }
    public func back() -> T? { count > 0 ? element(count - 1) : nil }

    public func get(_ index: Swift.UInt) -> T? {
        index < count ? element(Swift.Int(index)) : nil
    }

    /// The place of the element `index` from the front, which there is.
    public func place(_ index: Swift.Int) -> MutRef<T> {
        MutRef(get: { self.element(index) }, set: { (written: T) in self.ring[self.slot(index)] = written })
    }

    public func getMut(_ index: Swift.UInt) -> MutRef<T>? {
        index < count ? place(Swift.Int(index)) : nil
    }

    /// `Index`: the element `index` from the front, which there must be.
    public func index(_ index: Swift.UInt, at location: Location) throws(Panic) -> T {
        guard let held = get(index) else {
            try Panics.raise("out of bounds access", at: location)
        }
        return held
    }

    /// `IndexMut`: the place of the element `index` from the front, which there must be.
    public func indexMut(_ index: Swift.UInt, at location: Location) throws(Panic) -> MutRef<T> {
        guard let held = getMut(index) else {
            try Panics.raise("out of bounds access", at: location)
        }
        return held
    }

    public func iter() -> Elements<T> { Elements(elements, .coercible) }

    public func iterMut() -> Elements<MutRef<T>> { Elements((0..<count).map(place), .coercible) }

    /// `into_iter`: an iterator that holds the deque's buffer, which a deque collected from it
    /// keeps.
    public func intoIter() -> Elements<T> {
        let iterator = Elements(elements, .sequential)
        iterator.dequeBuffer = VecBuffer(growth: growth, cap: cap)
        return iterator
    }

    /// Whether an element is equal to `value`, each asked of the element, front to back.
    public func contains<Comparing: PartialEqWitness>(_ value: T, _ comparing: Comparing.Type) throws(Panic) -> Swift.Bool
    where Comparing.Value == T, Comparing.Other == T {
        for index in 0..<count where try Comparing.eq(
            element(index), value, at: StdLocations.current.collections.vecDequeContainsElement)
        {
            return true
        }
        return false
    }

    /// `truncate`: the deque shortened first, then what it cut off dropped front to back, by
    /// `dropElement` where the elements have glue; once one panics, the rest are dropped as the
    /// panic unwinds, as Rust's `Dropper` of the back half goes on.
    public func truncate(_ length: Swift.UInt, _ dropElement: ((T) throws(Panic) -> Void)? = nil) throws(Panic) {
        guard length < count else { return }
        let cut = (Swift.Int(length)..<count).map(element)
        for index in Swift.Int(length)..<count { ring[slot(index)] = nil }
        count = Swift.Int(length)
        guard let dropElement else { return }
        try Panics.dropAll(cut, dropElement)
    }

    public func clear(_ dropElement: ((T) throws(Panic) -> Void)? = nil) throws(Panic) {
        try truncate(0, dropElement)
        head = 0
    }

    /// `drain`: the named elements, whose iterator drops what it does not give, then restores
    /// the tail after the gap.
    public func drain<Bounds: SliceBounds>(_ range: Bounds) throws(Panic) -> DequeDrain<T> {
        let positions = try range.positions(count, at: StdLocations.current.collections.vecDequeDrainRange)
        return DequeDrain(self, positions)
    }

    func swapAt(_ first: Swift.Int, _ second: Swift.Int) {
        ring.swapAt(slot(first), slot(second))
    }

    /// Rust's: the elements kept are swapped toward the front past the first one rejected, and
    /// those rejected are cut off and dropped once every element is tested. A panic of `keep`
    /// leaves the deque as the swaps have left it.
    public func retain(_ keep: (T) throws(Panic) -> Swift.Bool, _ dropElement: ((T) throws(Panic) -> Void)? = nil)
        throws(Panic)
    {
        var kept = 0
        var current = 0
        while current < count {
            let keeps = try keep(element(current))
            current += 1
            if !keeps { break }
            kept += 1
        }
        while current < count {
            if try keep(element(current)) {
                swapAt(kept, current)
                kept += 1
            }
            current += 1
        }
        if current != kept { try truncate(Swift.UInt(kept), dropElement) }
    }

    /// `Extend`, as Rust's `SpecExtend` reserves: a vector's own `IntoIter` and a `TrustedLen`
    /// iterator for all they hold at once, and any other one more than its hint says is left at
    /// each element that starts filling the room it has. The iterator is dropped once it is done,
    /// and as a panic unwinds, which leaves what was pushed.
    public func extend(_ items: Iter<T>) throws(Panic) {
        try items.owning { () throws(Panic) in
            if let elements = items as? Elements<T>, elements.direct, elements.buffer != nil {
                try reserve(Swift.UInt(elements.back - elements.front))
                while let item = try items.next() { try pushBack(item) }
                return
            }
            if items.trustedLen {
                guard let upper = try items.sizeHint().1 else { try VecGrowth.capacityOverflow() }
                try reserve(upper)
                try items.forEach { (item: T) throws(Panic) in try pushBack(item) }
                return
            }
            while let item = try items.next() {
                try reserve(try items.sizeHint().0.addingReportingOverflow(1).partialValue)
                try pushBack(item)
                while let held = room, len < held, let next = try items.next() {
                    try pushBack(next)
                }
            }
        }
        try items.drop()
    }

    /// The elements from `at` on, moved into a deque of their own.
    public func splitOff(_ at: Swift.UInt) throws(Panic) -> VecDeque<T> {
        guard at <= count else {
            try Panics.raise("`at` out of bounds", at: StdLocations.current.collections.vecDequeSplitOff)
        }
        let moved = (Swift.Int(at)..<count).map(element)
        let split = VecDeque(elements: moved, growth: growth, cap: try growth.checked(Swift.UInt(moved.count)))
        try truncate(at)
        return split
    }

    /// Moves every element of `other` to the back, room reserved for them first, leaving `other`
    /// empty with the buffer it had.
    public func append(_ other: VecDeque<T>) throws(Panic) {
        try reserve(other.len)
        for element in other.elements { try pushBack(element) }
        other.forget()
    }

    /// Forgets every element without dropping one, for what moved them elsewhere.
    func forget() {
        ring = []
        head = 0
        count = 0
    }

    public func rotateLeft(_ middle: Swift.UInt) throws(Panic) {
        guard middle <= count else {
            try Panics.raise(
                "assertion failed: n <= self.len()", at: StdLocations.current.collections.vecDequeRotateLeft)
        }
        let rotated = elements
        let split = Swift.Int(middle)
        replaceAll(Array(rotated[split...] + rotated[..<split]))
    }

    public func rotateRight(_ middle: Swift.UInt) throws(Panic) {
        guard middle <= count else {
            try Panics.raise(
                "assertion failed: n <= self.len()", at: StdLocations.current.collections.vecDequeRotateRight)
        }
        try rotateLeft(len - middle)
    }

    func replaceAll(_ elements: [T]) {
        ring = elements.map { (element: T) -> T? in element } + [T?](repeating: nil, count: Swift.max(0, ring.count - elements.count))
        head = 0
        count = elements.count
    }

    /// `mem::replace` of the deque a `&mut` is, and an assignment through one.
    public func replace(with other: VecDeque<T>) -> VecDeque<T> {
        let old = VecDeque(ring: ring, count: count, growth: growth, cap: cap)
        old.head = head
        ring = other.ring
        head = other.head
        count = other.count
        growth = other.growth
        cap = other.cap
        return old
    }

    /// `mem::swap` of two deques.
    public func swap(with other: VecDeque<T>) {
        if self === other { return }
        let held = replace(with: other)
        _ = other.replace(with: held)
    }
}
