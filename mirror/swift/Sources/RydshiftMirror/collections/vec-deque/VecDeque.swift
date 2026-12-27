/// `VecDeque<T>`: Rust's ring. Its buffer is the deque's capacity of slots, its elements from
/// `head` on, wrapping round, and each operation moves them where Rust's moves them, so the two
/// slices `as_slices` shows, and what reads them, are Rust's. Where nothing handed the elements'
/// layout the capacity is unknown and nothing can read where the elements are: the ring then grows
/// as the runtime likes. Zero-sized elements take no room: they are held in order, and the head is
/// kept as Rust keeps it in a capacity of `usize::MAX`, which the slices read. A move of a deque
/// shares the object, so a `&mut` of a deque is the deque itself.
public final class VecDeque<Held> {
    /// What the deque holds, each part changed through its own member (`DequeParts.swift`).
    var storedRing: [Held?]
    var storedHead: Swift.Int
    var storedCount: Swift.Int
    var storedGrowth: VecGrowth
    var storedCap: Cap
    var storedZeroHead: Swift.UInt = 0
    /// Where the deque is a view of another's place (`placed`): what makes each of its changes
    /// that deque's too, however the change ends. Any other deque holds none, and a change of it
    /// costs only the test of this (`Placing.swift`).
    @usableFromInline let placing: Placing<VecDeque<Held>>?
    /// Where the deque is the source of views (`placed`): what makes each hold its elements again
    /// as a change of it ends.
    @usableFromInline var viewers: Viewers? = nil
    /// Where its ring lies, once the program reads where (`ElementPlaces.swift`).
    var elementsLying: ElementLying { lyingShared }
    var heldLying: ElementLying? = nil

    init(
        ring: [Held?], head: Swift.Int, count: Swift.Int, growth: VecGrowth, cap: Cap,
        placing: Placing<VecDeque<Held>>? = nil
    ) {
        storedRing = ring
        storedHead = head
        storedCount = count
        storedGrowth = growth
        storedCap = cap
        self.placing = placing
    }

    /// What ends each change: a view makes it its source's, and a source makes each of its live
    /// views hold what it holds again (`Placing.swift`).
    @inlinable func wrote() {
        placing?.written(self)
        viewers?.refresh()
    }

    /// The live views of this source, made as the first view is.
    var viewing: Viewers {
        if let viewers { return viewers }
        let made = Viewers()
        viewers = made
        return made
    }

    /// `VecDeque::new`. Its cap is unknown where its elements' layout is, so its ring grows as
    /// the runtime likes, as `withCapacity`'s does.
    public convenience init(growth: VecGrowth) {
        self.init(ring: [], head: 0, count: 0, growth: growth, cap: growth.element == nil ? nil : 0)
    }

    /// `elements` from `head` on, in a buffer of `cap`, as a vector's buffer or a deque's own
    /// becomes a deque's: a ring the size of the capacity where it is known.
    convenience init(elements: [Held], head: Swift.Int, growth: VecGrowth, cap: Cap) {
        let zeroSized = growth.element?.isZeroSized == true
        let size = zeroSized ? elements.count : cap.map { value in Swift.Int(value) } ?? Swift.max(elements.count, head + elements.count)
        var ring = [Held?](repeating: nil, count: size)
        if zeroSized {
            ring = elements.map { (element: Held) -> Held? in element }
        } else {
            for (offset, element) in elements.enumerated() {
                let position = head + offset
                ring[position < size ? position : position - size] = element
            }
        }
        self.init(ring: ring, head: zeroSized ? 0 : head, count: elements.count, growth: growth, cap: cap)
    }

    /// The deque as generic code on the other side of a call holds it: each element as that
    /// side holds the element's type, in the same places of a ring of the same capacity.
    /// A view of another's place crossed back is that deque, which holds each of its changes.
    public func crossed<Crossed, Failure: Swift.Error>(_ each: (Held) throws(Failure) -> Crossed) throws(Failure) -> VecDeque<Crossed> {
        if let source = placing?.source as? VecDeque<Crossed> { return source }
        var ring: [Crossed?] = []
        ring.reserveCapacity(self.ring.count)
        for slot in self.ring {
            if let element = slot {
                ring.append(try each(element))
            } else {
                ring.append(nil)
            }
        }
        let crossed = VecDeque<Crossed>(ring: ring, head: head, count: count, growth: growth, cap: cap)
        crossed.zeroHead = zeroHead
        crossed.heldLying = elementsLying
        return crossed
    }

    /// `VecDeque::with_capacity`.
    public static func withCapacity(_ capacity: Swift.UInt, _ growth: VecGrowth) throws(Panic) -> VecDeque<Held> {
        VecDeque(elements: [], head: 0, growth: growth, cap: try growth.checked(capacity))
    }

    /// `FromIterator`, and `From` of an array or a vector: a vector's own `IntoIter`, and a
    /// deque's, become the deque in the buffer they hold, from where what they have left
    /// begins; any other iterator is gathered into a vector as `Vec`'s `FromIterator` gathers
    /// it, whose buffer the deque takes.
    public static func gathered(_ items: Iter<Held>, _ growth: VecGrowth) throws(Panic) -> VecDeque<Held> {
        if let elements = items as? Elements<Held> {
            let held = Swift.Array(elements.elements[elements.front..<elements.back])
            if elements.direct, let buffer = elements.buffer {
                let head = elements.front
                elements.front = elements.back
                return VecDeque(elements: held, head: head, growth: buffer.growth, cap: buffer.cap).lying(in: buffer.lying)
            }
            if let buffer = elements.dequeBuffer {
                let consumed = elements.front
                elements.front = elements.back
                let deque = VecDeque(elements: held, head: 0, growth: buffer.growth, cap: buffer.cap)
                if deque.zeroSized {
                    deque.zeroHead = deque.zeroPopped(elements.dequeHead, Swift.UInt(consumed))
                    return deque
                }
                let size = deque.ring.count
                let head = size == 0 ? 0 : (Swift.Int(elements.dequeHead) + consumed) % size
                return VecDeque(elements: held, head: head, growth: buffer.growth, cap: buffer.cap).lying(in: buffer.lying)
            }
        }
        let vector = try items.collectVec(growth)
        return VecDeque(elements: vector.elements, head: 0, growth: vector.growth, cap: vector.cap).lying(in: vector.knownLying)
    }

    /// `Vec::from` of the deque: its elements, made contiguous, in its buffer.
    public func intoVec() -> Vec<Held> {
        let vector = Vec(elements: elements, growth: growth, cap: cap).lying(in: knownLying)
        forget()
        return vector
    }

    var zeroSized: Swift.Bool { storedGrowth.element?.isZeroSized == true }

    /// `capacity`: `usize::MAX` for zero-sized elements.
    public var capacity: Swift.UInt { growth.capacity(cap, of: "deque") }

    public var len: Swift.UInt { Swift.UInt(storedCount) }
    public var isEmpty: Swift.Bool { storedCount == 0 }

    /// Where the element `index` from the front is in the ring.
    func slot(_ index: Swift.Int) -> Swift.Int {
        zeroSized ? index : wrap(storedHead + index)
    }

    /// `index`, at most twice round the ring, brought into it.
    func wrap(_ index: Swift.Int) -> Swift.Int {
        index >= storedRing.count ? index - storedRing.count : index
    }

    /// `wrap_sub`: `index` moved back `amount` round the ring.
    func wrapSub(_ index: Swift.Int, _ amount: Swift.Int) -> Swift.Int {
        let moved = index - amount
        return moved < 0 ? moved + storedRing.count : moved
    }

    /// The element in the slot `position`, which holds one.
    func held(_ position: Swift.Int) -> Held {
        guard let element = storedRing[position] else { preconditionFailure("rydshift: a deque's element is missing") }
        return element
    }

    /// The element `index` from the front, which there is.
    func element(_ index: Swift.Int) -> Held { held(slot(index)) }

    /// The elements, front to back.
    public var elements: [Held] {
        (0..<count).map(element)
    }

    /// `wrap_copy`: `length` elements from the slot `source` on to the slot `destination` on, both
    /// wrapping round the ring, as a move of overlapping places moves them.
    func wrapCopy(_ source: Swift.Int, _ destination: Swift.Int, _ length: Swift.Int) {
        guard !zeroSized, source != destination, length > 0 else { return }
        let moved = (0..<length).map { (offset: Swift.Int) in ring[wrap(source + offset)] }
        for (offset, element) in moved.enumerated() { ring[wrap(destination + offset)] = element }
    }

    /// `copy`: `length` slots from `source` on to `destination` on, none wrapping.
    func copySlots(_ source: Swift.Int, _ destination: Swift.Int, _ length: Swift.Int) {
        guard source != destination, length > 0 else { return }
        let moved = Swift.Array(ring[source..<(source + length)])
        ring.replaceSubrange(destination..<(destination + length), with: moved)
    }

    /// The ring brought to the deque's capacity, where it is known, or to `needed` slots at
    /// least where it is not, then its elements moved as Rust's `handle_capacity_increase`
    /// moves them.
    func capacityIncreased(from oldCapacity: Swift.Int, needed: Swift.Int) {
        guard !zeroSized else { return }
        let size = cap.map { value in Swift.Int(value) } ?? Swift.max(needed, ring.count * 2, 4)
        guard size > ring.count else { return }
        ring.append(contentsOf: repeatElement(nil, count: size - ring.count))
        if head <= oldCapacity - count { return }
        let headLength = oldCapacity - head
        let tailLength = count - headLength
        if headLength > tailLength && size - oldCapacity >= tailLength {
            copySlots(0, oldCapacity, tailLength)
        } else {
            let newHead = size - headLength
            copySlots(head, newHead, headLength)
            head = newHead
        }
    }

    /// Whether the deque holds as many elements as it has room for.
    var isFull: Swift.Bool {
        zeroSized ? len == Swift.UInt.max : storedCount == storedRing.count
    }

    /// `grow`: the buffer grown as `RawVec::grow_one` grows a full one.
    func grow() throws(Panic) {
        let oldCapacity = ring.count
        cap = try growth.grownByOne(cap, len)
        capacityIncreased(from: oldCapacity, needed: count + 1)
    }

    /// `reserve` and `reserve_exact`, whose sum of the length and what is asked for must not
    /// overflow, as Rust's `expect` checks it.
    public func reserve(_ additional: Swift.UInt) throws(Panic) {
        try checkedRoom(additional, at: StdLocations.current.collections.vecDequeReserve)
        try reserved(additional) { () throws(Panic) in self.cap = try self.growth.reserved(self.cap, self.len, additional) }
    }

    public func reserveExact(_ additional: Swift.UInt) throws(Panic) {
        try checkedRoom(additional, at: StdLocations.current.collections.vecDequeReserveExact)
        try reserved(additional) { () throws(Panic) in
            self.cap = try self.growth.reservedExactly(self.cap, self.len, additional)
        }
    }

    /// Room for `additional` more by `grown`, where the deque has less: zero-sized elements always
    /// have it.
    func reserved(_ additional: Swift.UInt, _ grown: () throws(Panic) -> Void) throws(Panic) {
        guard !zeroSized, len + additional > Swift.UInt(ring.count) else { return }
        let oldCapacity = ring.count
        try grown()
        capacityIncreased(from: oldCapacity, needed: count + Swift.Int(clamping: additional))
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

    /// `shrink_to_fit` and `shrink_to`: what is past the new capacity moved into it first, as
    /// Rust moves it.
    public func shrinkToFit() { shrinkTo(0) }

    public func shrinkTo(_ minimum: Swift.UInt) {
        guard !zeroSized, let held = cap else { return }
        let targetCap = Swift.max(minimum, len)
        guard held > targetCap else { return }
        let target = Swift.Int(targetCap)
        let end = head + count
        let tailOutside = end > target && end <= ring.count
        if count == 0 {
            head = 0
        } else if head >= target && tailOutside {
            copySlots(head, 0, count)
            head = 0
        } else if head < target && tailOutside {
            copySlots(target, 0, end - target)
        } else if head > ring.count - count {
            let headLength = ring.count - head
            let newHead = target - headLength
            copySlots(head, newHead, headLength)
            head = newHead
        }
        ring.removeLast(ring.count - target)
        cap = growth.shrunk(cap, len, to: minimum)
    }

    /// `slice_ranges`: where the elements `start..<end` are in the ring, before its end and from
    /// its start.
    func sliceRanges(_ start: Swift.Int, _ end: Swift.Int) -> (Range<Swift.Int>, Range<Swift.Int>) {
        let length = end - start
        if length == 0 { return (0..<0, 0..<0) }
        if zeroSized {
            let headLength = Swift.UInt.max - zeroWrapAdd(zeroHead, Swift.UInt(start))
            if Swift.UInt(length) <= headLength { return (start..<end, 0..<0) }
            let split = start + Swift.Int(headLength)
            return (start..<split, split..<end)
        }
        let wrappedStart = slot(start)
        let headLength = ring.count - wrappedStart
        if headLength >= length { return (wrappedStart..<(wrappedStart + length), 0..<0) }
        return (wrappedStart..<ring.count, 0..<(length - headLength))
    }

    /// `as_slices`: the elements before the ring's end, then those from its start.
    public func asSlices() -> (ArraySlice<Held>, ArraySlice<Held>) {
        let (front, back) = sliceRanges(0, count)
        return (ArraySlice(front.map(held)), ArraySlice(back.map(held)))
    }

    /// `as_mut_slices`: the same slices, written where they are.
    public func asMutSlices() -> (MutSlice<Held>, MutSlice<Held>) {
        let (front, back) = sliceRanges(0, count)
        return (MutSlice(deque: self, front), MutSlice(deque: self, back))
    }

    /// `wrap_add` and `wrap_sub` of zero-sized elements, in Rust's capacity of `usize::MAX`.
    func zeroWrapAdd(_ index: Swift.UInt, _ amount: Swift.UInt) -> Swift.UInt {
        let moved = index &+ amount
        return moved >= Swift.UInt.max ? moved - Swift.UInt.max : moved
    }

    /// Where a zero-sized deque's head is after `count` pops from `index`, each moving it one
    /// along the ring of `usize::MAX` slots, which one wrapping add of them all would wrap at
    /// 2 ** 64 instead.
    func zeroPopped(_ index: Swift.UInt, _ count: Swift.UInt) -> Swift.UInt {
        let (sum, overflowed) = index.addingReportingOverflow(count)
        // 2 ** 64 is one more than the ring's `usize::MAX` slots.
        let moved = overflowed ? sum &+ 1 : sum
        return moved >= Swift.UInt.max ? moved - Swift.UInt.max : moved
    }

    func zeroWrapSub(_ index: Swift.UInt, _ amount: Swift.UInt) -> Swift.UInt {
        zeroWrapAdd(index &- amount, Swift.UInt.max)
    }

    /// `push_back`, `pop_back` and `pop_front` change the stored parts themselves, and a view's
    /// source once.
    public func pushBack(_ value: Held) throws(Panic) {
        if isFull { try grow() }
        defer { wrote() }
        if zeroSized {
            storedRing.append(value)
        } else {
            storedRing[slot(storedCount)] = value
        }
        storedCount += 1
    }

    public func pushFront(_ value: Held) throws(Panic) {
        if isFull { try grow() }
        if zeroSized {
            zeroHead = zeroWrapSub(zeroHead, 1)
            ring.insert(value, at: 0)
        } else {
            head = wrapSub(head, 1)
            ring[head] = value
        }
        count += 1
    }

    public func popBack() -> Held? {
        guard storedCount > 0 else { return nil }
        defer { wrote() }
        storedCount -= 1
        if zeroSized { return storedRing.removeLast() }
        let position = slot(storedCount)
        defer { storedRing[position] = nil }
        return storedRing[position]
    }

    public func popFront() -> Held? {
        guard storedCount > 0 else { return nil }
        defer { wrote() }
        storedCount -= 1
        if zeroSized {
            storedZeroHead = zeroWrapAdd(storedZeroHead, 1)
            return storedRing.removeFirst()
        }
        let taken = storedRing[storedHead]
        storedRing[storedHead] = nil
        storedHead = wrap(storedHead + 1)
        return taken
    }

    public func front() -> Held? { count > 0 ? element(0) : nil }
    public func back() -> Held? { count > 0 ? element(count - 1) : nil }

    public func get(_ index: Swift.UInt) -> Held? {
        index < count ? element(Swift.Int(index)) : nil
    }

    /// The place of the element `index` from the front, which there is.
    public func place(_ index: Swift.Int) -> MutRef<Held> {
        MutRef(get: { self.element(index) }, set: { (written: Held) in self.ring[self.slot(index)] = written })
    }

    public func getMut(_ index: Swift.UInt) -> MutRef<Held>? {
        index < count ? place(Swift.Int(index)) : nil
    }

    public func frontMut() -> MutRef<Held>? { getMut(0) }
    public func backMut() -> MutRef<Held>? { count > 0 ? place(count - 1) : nil }

    /// `Index`: the element `index` from the front, which there must be.
    public func index(_ index: Swift.UInt, at location: Location) throws(Panic) -> Held {
        guard let held = get(index) else {
            try Panics.raise("out of bounds access", at: location)
        }
        return held
    }

    /// `IndexMut`: the place of the element `index` from the front, which there must be.
    public func indexMut(_ index: Swift.UInt, at location: Location) throws(Panic) -> MutRef<Held> {
        guard let held = getMut(index) else {
            try Panics.raise("out of bounds access", at: location)
        }
        return held
    }

    /// An iterator of `items`, the elements `start..<end`, split where they pass the ring's end, as
    /// Rust's two slices' iterators split them.
    func dequeIterator<Item>(_ items: [Item], _ start: Swift.Int, _ end: Swift.Int) -> Elements<Item> {
        let iterator = Elements(items, .coercible)
        iterator.dequeSplit = sliceRanges(start, end).0.count
        return iterator
    }

    public func iter() -> Elements<Held> { dequeIterator(elements, 0, count) }

    public func iterMut() -> Elements<MutRef<Held>> { dequeIterator((0..<count).map(place), 0, count) }

    /// `range` and `range_mut`: the elements at the positions `bounds` names, which must be in it.
    public func range<Bounds: SliceBounds>(_ bounds: Bounds) throws(Panic) -> Elements<Held> {
        let positions = try bounds.positions(count, at: StdLocations.current.collections.vecDequeSliceRanges)
        return dequeIterator(positions.map(element), positions.lowerBound, positions.upperBound)
    }

    public func rangeMut<Bounds: SliceBounds>(_ bounds: Bounds) throws(Panic) -> Elements<MutRef<Held>> {
        let positions = try bounds.positions(count, at: StdLocations.current.collections.vecDequeSliceRanges)
        return dequeIterator(positions.map(place), positions.lowerBound, positions.upperBound)
    }

    /// `into_iter`: an iterator that holds the deque's buffer and where its elements begin, which
    /// a deque collected from it keeps.
    public func intoIter() -> Elements<Held> {
        let iterator = Elements(elements, .sequential)
        iterator.dequeBuffer = VecBuffer(growth: growth, cap: cap, lying: knownLying)
        iterator.dequeHead = zeroSized ? zeroHead : Swift.UInt(head)
        return iterator
    }

    /// Whether an element is equal to `value`, each asked of the element, front to back.
    public func contains<Comparing: PartialEqWitness>(_ value: Held, _ comparing: Comparing.Type) throws(Panic) -> Swift.Bool
    where Comparing.Value == Held, Comparing.Other == Held {
        for index in 0..<count where try Comparing.eq(
            element(index), value, at: StdLocations.current.collections.vecDequeContainsElement)
        {
            return true
        }
        return false
    }

    /// Forgets every element without dropping one, for what moved them elsewhere.
    func forget() {
        ring = zeroSized ? [] : [Held?](repeating: nil, count: ring.count)
        head = 0
        zeroHead = 0
        count = 0
    }

    /// `mem::replace` of the deque a `&mut` is, and an assignment through one.
    public func replace(with other: VecDeque<Held>) -> VecDeque<Held> {
        let old = VecDeque(ring: ring, head: head, count: count, growth: growth, cap: cap)
        old.zeroHead = zeroHead
        old.heldLying = knownLying
        knownLying = other.knownLying
        ring = other.ring
        head = other.head
        zeroHead = other.zeroHead
        count = other.count
        growth = other.growth
        cap = other.cap
        return old
    }

    /// `mem::swap` of two deques.
    public func swap(with other: VecDeque<Held>) {
        if self === other { return }
        let held = replace(with: other)
        _ = other.replace(with: held)
    }
}
