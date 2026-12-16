/// What moves a deque's elements in its ring, each as Rust's moves them: an insertion and a
/// removal move the shorter side, a rotation moves the fewer elements round, `make_contiguous`
/// joins the two slices by Rust's cases, and what grows the deque reserves as Rust's does first.
extension VecDeque {
    /// `swap`: the elements at `first` and `second`, which must be in the deque.
    public func swap(_ first: Swift.UInt, _ second: Swift.UInt) throws(Panic) {
        if first >= len {
            try Panics.raise("assertion failed: i < self.len()", at: StdLocations.current.collections.vecDequeSwapFirst)
        }
        if second >= len {
            try Panics.raise("assertion failed: j < self.len()", at: StdLocations.current.collections.vecDequeSwapSecond)
        }
        swapAt(Swift.Int(first), Swift.Int(second))
    }

    func swapAt(_ first: Swift.Int, _ second: Swift.Int) {
        ring.swapAt(slot(first), slot(second))
    }

    public func swapRemoveFront(_ index: Swift.UInt) -> Held? {
        if index < len && index != 0 {
            swapAt(Swift.Int(index), 0)
        } else if index >= len {
            return nil
        }
        return popFront()
    }

    public func swapRemoveBack(_ index: Swift.UInt) -> Held? {
        if len > 0 && index < len - 1 {
            swapAt(Swift.Int(index), count - 1)
        } else if index >= len {
            return nil
        }
        return popBack()
    }

    /// `insert`: `value` at `index`, which may be the end, the elements on its shorter side moved
    /// to make room.
    public func insert(_ index: Swift.UInt, _ value: Held) throws(Panic) {
        if index > len {
            try Panics.raise("index out of bounds", at: StdLocations.current.collections.vecDequeInsert)
        }
        if isFull { try grow() }
        let position = Swift.Int(index)
        let after = count - position
        if zeroSized {
            if after >= position { zeroHead = zeroWrapSub(zeroHead, 1) }
            ring.insert(value, at: position)
            count += 1
            return
        }
        if after < position {
            wrapCopy(slot(position), slot(position + 1), after)
        } else {
            let oldHead = head
            head = wrapSub(head, 1)
            wrapCopy(oldHead, head, position)
        }
        count += 1
        ring[slot(position)] = value
    }

    /// `remove`: the element at `index`, where there is one, the elements on its shorter side
    /// moved over it.
    public func remove(_ index: Swift.UInt) -> Held? {
        guard index < len else { return nil }
        let position = Swift.Int(index)
        let after = count - position - 1
        if zeroSized {
            if after >= position { zeroHead = zeroWrapAdd(zeroHead, 1) }
            count -= 1
            return ring.remove(at: position)
        }
        let wrapped = slot(position)
        let removed = ring[wrapped]
        if after < position {
            wrapCopy(wrap(wrapped + 1), wrapped, after)
            ring[slot(count - 1)] = nil
        } else {
            let oldHead = head
            head = wrap(head + 1)
            wrapCopy(oldHead, head, position)
            ring[oldHead] = nil
        }
        count -= 1
        return removed
    }

    /// `rotate_left` and `rotate_right`: the fewer elements moved round the ring, which turns the
    /// head past them.
    public func rotateLeft(_ middle: Swift.UInt) throws(Panic) {
        guard middle <= len else {
            try Panics.raise(
                "assertion failed: n <= self.len()", at: StdLocations.current.collections.vecDequeRotateLeft)
        }
        let rest = count - Swift.Int(middle)
        if Swift.Int(middle) <= rest { rotatedLeft(Swift.Int(middle)) } else { rotatedRight(rest) }
    }

    public func rotateRight(_ middle: Swift.UInt) throws(Panic) {
        guard middle <= len else {
            try Panics.raise(
                "assertion failed: n <= self.len()", at: StdLocations.current.collections.vecDequeRotateRight)
        }
        let rest = count - Swift.Int(middle)
        if Swift.Int(middle) <= rest { rotatedRight(Swift.Int(middle)) } else { rotatedLeft(rest) }
    }

    func rotatedLeft(_ middle: Swift.Int) {
        if zeroSized {
            zeroHead = zeroWrapAdd(zeroHead, Swift.UInt(middle))
            return
        }
        wrapCopy(head, slot(count), middle)
        head = slot(middle)
    }

    func rotatedRight(_ moved: Swift.Int) {
        if zeroSized {
            zeroHead = zeroWrapSub(zeroHead, Swift.UInt(moved))
            return
        }
        head = wrapSub(head, moved)
        wrapCopy(slot(count), head, moved)
    }

    /// `make_contiguous`: the two slices joined by Rust's cases, then lent mutably as one.
    public func makeContiguous() -> MutSlice<Held> {
        if zeroSized {
            zeroHead = 0
            return MutSlice(deque: self, 0..<count)
        }
        let capacity = ring.count
        if head <= capacity - count { return MutSlice(deque: self, head..<(head + count)) }
        let free = capacity - count
        let headLength = capacity - head
        let tailLength = count - headLength
        if free >= headLength {
            copySlots(0, headLength, tailLength)
            copySlots(head, 0, headLength)
            head = 0
        } else if free >= tailLength {
            copySlots(head, tailLength, headLength)
            copySlots(0, tailLength + headLength, tailLength)
            head = tailLength
        } else if headLength > tailLength {
            if free != 0 { copySlots(0, free, tailLength) }
            let rotated = Swift.Array(ring[free..<capacity])
            ring.replaceSubrange(free..<capacity, with: rotated[tailLength...] + rotated[..<tailLength])
            head = free
        } else {
            if free != 0 { copySlots(head, tailLength, headLength) }
            let rotated = Swift.Array(ring[0..<count])
            let split = count - headLength
            ring.replaceSubrange(0..<count, with: rotated[split...] + rotated[..<split])
            head = 0
        }
        return MutSlice(deque: self, head..<(head + count))
    }

    /// `truncate`: the deque shortened first, then what it cut off dropped front to back, by
    /// `dropElement` where the elements have glue; once one panics, the rest are dropped as the
    /// panic unwinds, as Rust's `Dropper` of the back half goes on.
    public func truncate(_ length: Swift.UInt, _ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic) {
        guard length < count else { return }
        let kept = Swift.Int(length)
        let cut = (kept..<count).map(element)
        if zeroSized {
            ring.removeLast(count - kept)
        } else {
            for index in kept..<count { ring[slot(index)] = nil }
        }
        count = kept
        guard let dropElement else { return }
        try Panics.dropAll(cut, dropElement)
    }

    public func clear(_ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic) {
        try truncate(0, dropElement)
        head = 0
        zeroHead = 0
    }

    /// `drain`: the named elements, whose iterator drops what it does not give, then joins what
    /// is before them and after them as Rust's does.
    public func drain<Bounds: SliceBounds>(_ range: Bounds) throws(Panic) -> DequeDrain<Held> {
        let positions = try range.positions(count, at: StdLocations.current.collections.vecDequeDrainRange)
        return DequeDrain(self, positions)
    }

    /// `retain` and `retain_mut`: the elements kept swapped toward the front past the first one
    /// rejected, and those rejected cut off and dropped once every element is tested. A panic of
    /// `keep` leaves the deque as the swaps have left it.
    public func retain(_ keep: (Held) throws(Panic) -> Swift.Bool, _ dropElement: ((Held) throws(Panic) -> Void)? = nil)
        throws(Panic)
    {
        try retainMut({ (lent: MutRef<Held>) throws(Panic) in try keep(lent.value) }, dropElement)
    }

    public func retainMut(
        _ keep: (MutRef<Held>) throws(Panic) -> Swift.Bool, _ dropElement: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        try retainMut(front: keep, back: keep, dropElement)
    }

    /// `retain_mut` by a closure that tracks its caller, handed the line of each of Rust's loops.
    public func retainMut(
        _ keep: (MutRef<Held>, Location, Location) throws(Panic) -> Swift.Bool,
        _ dropElement: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        try retainMut(
            front: { (lent: MutRef<Held>) throws(Panic) in try keep(lent, StdLocations.current.iterators.dequeRetainMutFrontCalled, StdLocations.current.library.fnMutCallMut) },
            back: { (lent: MutRef<Held>) throws(Panic) in try keep(lent, StdLocations.current.iterators.dequeRetainMutBackCalled, StdLocations.current.library.fnMutCallMut) },
            dropElement)
    }

    /// `retain_mut` by `front` while it keeps the elements at the front, then by `back`, as Rust's
    /// calls its closure from two loops.
    func retainMut(
        front: (MutRef<Held>) throws(Panic) -> Swift.Bool, back: (MutRef<Held>) throws(Panic) -> Swift.Bool,
        _ dropElement: ((Held) throws(Panic) -> Void)?
    ) throws(Panic) {
        var kept = 0
        var current = 0
        while current < count {
            let keeps = try front(place(current))
            current += 1
            if !keeps { break }
            kept += 1
        }
        while current < count {
            if try back(place(current)) {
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
    public func extend(_ items: Iter<Held>) throws(Panic) {
        try items.owning { () throws(Panic) in
            if let elements = items as? Elements<Held>, elements.direct, elements.buffer != nil {
                try reserve(Swift.UInt(elements.back - elements.front))
                while let item = try items.next() { try pushBack(item) }
                return
            }
            if items.trustedLen {
                guard let upper = try items.sizeHint().1 else { try VecGrowth.capacityOverflow() }
                try reserve(upper)
                try items.forEach { (item: Held) throws(Panic) in try pushBack(item) }
                return
            }
            while let item = try items.next(at: StdLocations.current.iterators.vecDequeExtendNext) {
                try reserve(try items.sizeHint(at: StdLocations.current.iterators.vecDequeExtendSizeHint).0.addingReportingOverflow(1).partialValue)
                try pushBack(item)
                while let held = room, len < held, let next = try items.next(at: StdLocations.current.iterators.vecDequeExtendHeldNext) {
                    try pushBack(next)
                }
            }
        }
        try items.drop()
    }

    /// `resize`, as `extend` of `repeat_n(value, extra)`: room reserved at once, clones of
    /// `value` pushed in order, then `value`; or the deque cut to `length`, then `value` dropped,
    /// whatever the cut elements' drops do. A clone that panics drops `value`.
    public func resize<Cloned: CloneWitness>(
        _ length: Swift.UInt, _ value: Held, _ witness: Cloned.Type,
        _ dropElement: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) where Cloned.Value == Held {
        guard length > len else {
            try Panics.withCleanup(
                { () throws(Panic) in try truncate(length, dropElement) },
                { () throws(Panic) in try dropElement?(value) })
            return
        }
        let extra = length - len
        do {
            try reserve(extra)
            for _ in 1..<extra {
                try pushBack(try Cloned.clone(value, at: StdLocations.current.iterators.repeatNNextClone))
            }
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropElement?(value) }
            throw panic
        }
        try pushBack(value)
    }

    /// `resize_with`: grown by what `make` makes, room reserved for all of it at once, or cut.
    public func resizeWith(
        _ length: Swift.UInt, _ make: () throws(Panic) -> Held, _ dropElement: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        guard length > len else {
            try truncate(length, dropElement)
            return
        }
        let extra = length - len
        try reserve(extra)
        for _ in 0..<extra { try pushBack(try make()) }
    }

    /// The elements from `at` on, moved into a deque of their own with room for them alone.
    public func splitOff(_ at: Swift.UInt) throws(Panic) -> VecDeque<Held> {
        guard at <= count else {
            try Panics.raise("`at` out of bounds", at: StdLocations.current.collections.vecDequeSplitOff)
        }
        let moved = (Swift.Int(at)..<count).map(element)
        let split = VecDeque(
            elements: moved, head: 0, growth: growth, cap: try growth.checked(Swift.UInt(moved.count)))
        if !zeroSized {
            for index in Swift.Int(at)..<count { ring[slot(index)] = nil }
        } else {
            ring.removeLast(count - Swift.Int(at))
        }
        count = Swift.Int(at)
        return split
    }

    /// Moves every element of `other` to the back, room reserved for them first, leaving `other`
    /// empty with the buffer it had.
    public func append(_ other: VecDeque<Held>) throws(Panic) {
        if zeroSized {
            if len.addingReportingOverflow(other.len).overflow { try VecGrowth.capacityOverflow() }
        } else {
            try reserve(other.len)
        }
        for element in other.elements {
            if zeroSized { ring.append(element) } else { ring[slot(count)] = element }
            count += 1
        }
        other.forget()
    }

    /// `binary_search_by`: the slice after the ring's end searched where its first element is
    /// not greater than what is sought, the slice before it otherwise.
    public func binarySearchBy(_ compare: (Held) throws(Panic) -> Ordering) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> {
        try binarySearchBy(first: compare, compare)
    }

    /// `binary_search_by` by a closure that tracks its caller, handed the line of each call.
    public func binarySearchBy(
        _ compare: (Held, Location, Location) throws(Panic) -> Ordering
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> {
        let (front, back) = asSlices()
        if let first = back.first {
            let ordering = try compare(first, StdLocations.current.iterators.dequeBinarySearchByBackCalled, StdLocations.current.library.fnMutCallMut)
            if ordering == .Equal { return .ok(Swift.UInt(front.count)) }
            if ordering == .Less {
                switch try Slices<Held>.binarySearchBy(back, compare) {
                case .ok(let found): return .ok(found + Swift.UInt(front.count))
                case .err(let place): return .err(place + Swift.UInt(front.count))
                }
            }
        }
        return try Slices<Held>.binarySearchBy(front, compare)
    }

    /// `binary_search_by`, which calls `first` on the first element after the ring's end.
    func binarySearchBy(
        first: (Held) throws(Panic) -> Ordering, _ compare: (Held) throws(Panic) -> Ordering
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> {
        let (front, back) = asSlices()
        if let element = back.first {
            let ordering = try first(element)
            if ordering == .Equal { return .ok(Swift.UInt(front.count)) }
            if ordering == .Less {
                switch try Slices<Held>.binarySearchBy(back, compare) {
                case .ok(let found): return .ok(found + Swift.UInt(front.count))
                case .err(let place): return .err(place + Swift.UInt(front.count))
                }
            }
        }
        return try Slices<Held>.binarySearchBy(front, compare)
    }

    public func binarySearch<Ordered: OrdWitness>(_ sought: Held, _ ordering: Ordered.Type) throws(Panic)
        -> RustResult<Swift.UInt, Swift.UInt> where Ordered.Value == Held
    {
        try binarySearchBy { (element: Held) throws(Panic) in try Ordered.cmp(element, sought) }
    }

    public func binarySearchByKey<Key, Ordered: OrdWitness>(
        _ sought: Key, _ key: (Held) throws(Panic) -> Key, _ ordering: Ordered.Type,
        _ dropKey: ((Key) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> RustResult<Swift.UInt, Swift.UInt> where Ordered.Value == Key {
        try binarySearchBy { (element: Held) throws(Panic) in
            let made = try key(element)
            return try Panics.withCleanup(
                { () throws(Panic) in try Ordered.cmp(made, sought) },
                { () throws(Panic) in try dropKey?(made) }
            )
        }
    }

    /// `partition_point`: the slice after the ring's end where the predicate holds of its first
    /// element, the slice before it otherwise.
    public func partitionPoint(_ predicate: (Held) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.UInt {
        let (front, back) = asSlices()
        if let first = back.first, try predicate(first) {
            return try Slices<Held>.partitionPoint(back, predicate) + Swift.UInt(front.count)
        }
        return try Slices<Held>.partitionPoint(front, predicate)
    }

    /// `pop_front_if` and `pop_back_if`: the end removed where `predicate` holds of it, lent
    /// mutably.
    public func popFrontIf(_ predicate: (MutRef<Held>) throws(Panic) -> Swift.Bool) throws(Panic) -> Held? {
        guard let first = frontMut() else { return nil }
        return try predicate(first) ? popFront() : nil
    }

    public func popBackIf(_ predicate: (MutRef<Held>) throws(Panic) -> Swift.Bool) throws(Panic) -> Held? {
        guard let last = backMut() else { return nil }
        return try predicate(last) ? popBack() : nil
    }

    /// The same of a deque of objects, whose `&mut` of an element is the element.
    public func popFrontIfHeld(_ predicate: (Held) throws(Panic) -> Swift.Bool) throws(Panic) -> Held? {
        guard let first = front() else { return nil }
        return try predicate(first) ? popFront() : nil
    }

    public func popBackIfHeld(_ predicate: (Held) throws(Panic) -> Swift.Bool) throws(Panic) -> Held? {
        guard let last = back() else { return nil }
        return try predicate(last) ? popBack() : nil
    }
}
