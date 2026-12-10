/// `collections::LinkedList<T>`: nodes that each hold an element and the nodes on either side, so
/// its ends are reached at once, a list is appended in place, and one is split by walking from the
/// nearer end, as Rust's is. It drops its elements front to back, and where a drop panics goes on
/// with the rest, as Rust's guard does.
public final class LinkedList<Held> {
    final class Node {
        var element: Held
        var prev: Node?
        var next: Node?

        init(_ element: Held, prev: Node?, next: Node?) {
            self.element = element
            self.prev = prev
            self.next = next
        }
    }

    var head: Node?
    var tail: Node?
    public internal(set) var len: Swift.UInt = 0
    /// Where the list is a view of another's place (`placed`): what makes each of its changes that
    /// list's too, however the change ends. Any other list holds none (`Placing.swift`).
    let placing: Placing<LinkedList<Held>>?
    /// Where the list is the source of views: what makes each hold its elements again.
    var viewers: Viewers? = nil

    public init() {
        placing = nil
    }

    init(placing: Placing<LinkedList<Held>>) {
        self.placing = placing
    }

    /// Each element, front to back.
    public var elements: [Held] {
        var gathered: [Held] = []
        var node = head
        while let held = node {
            gathered.append(held.element)
            node = held.next
        }
        return gathered
    }

    public func isEmpty() -> Swift.Bool { head == nil }

    public func front() -> Held? { head?.element }
    public func back() -> Held? { tail?.element }

    /// The place of `node`'s element, a write through which a view makes its source's.
    func place(_ node: Node) -> MutRef<Held> {
        guard placing != nil || viewers != nil else {
            return MutRef(get: { node.element }, set: { value in node.element = value })
        }
        return MutRef(get: { node.element }, set: { [self] value in
            node.element = value
            wrote()
        })
    }

    /// `front_mut` and `back_mut`: the place of an end's element.
    public func frontMut() -> MutRef<Held>? { head.map(place) }
    public func backMut() -> MutRef<Held>? { tail.map(place) }

    public func pushFront(_ value: Held) {
        defer { wrote() }
        let node = Node(value, prev: nil, next: head)
        if let first = head { first.prev = node } else { tail = node }
        head = node
        len += 1
    }

    public func pushBack(_ value: Held) {
        defer { wrote() }
        let node = Node(value, prev: tail, next: nil)
        if let last = tail { last.next = node } else { head = node }
        tail = node
        len += 1
    }

    public func popFront() -> Held? {
        defer { wrote() }
        guard let node = head else { return nil }
        head = node.next
        if let first = head { first.prev = nil } else { tail = nil }
        len -= 1
        return node.element
    }

    public func popBack() -> Held? {
        defer { wrote() }
        guard let node = tail else { return nil }
        tail = node.prev
        if let last = tail { last.next = nil } else { head = nil }
        len -= 1
        return node.element
    }

    /// The list emptied, what it held handed back as a list of its own.
    func taken() -> LinkedList<Held> {
        defer { wrote() }
        let whole = LinkedList<Held>()
        (whole.head, whole.tail, whole.len) = (head, tail, len)
        (head, tail, len) = (nil, nil, 0)
        return whole
    }

    /// The drop of a list: its elements front to back, the rest dropped where one panics.
    public func drop(_ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic) {
        let whole = taken()
        guard let dropElement else { return }
        try Panics.dropAll(whole.elements, dropElement)
    }

    /// `clear`: what it held dropped as a list of its own is.
    public func clear(_ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic) {
        try drop(dropElement)
    }

    /// `contains`: `iter().any(|e| e == x)`, front to back.
    public func contains<Comparing: PartialEqWitness>(_ value: Held, _ comparing: Comparing.Type) throws(Panic)
        -> Swift.Bool where Comparing.Value == Held, Comparing.Other == Held
    {
        var node = head
        while let held = node {
            if try Comparing.eq(held.element, value, at: StdLocations.current.collections.linkedListContainsElement) {
                return true
            }
            node = held.next
        }
        return false
    }

    /// `append`: `other`'s nodes moved behind this list's, `other` left empty.
    public func append(_ other: LinkedList<Held>) {
        defer { wrote() }
        let moved = other.taken()
        guard let last = tail else {
            (head, tail, len) = (moved.head, moved.tail, moved.len)
            return
        }
        guard let first = moved.head else { return }
        last.next = first
        first.prev = last
        tail = moved.tail
        len += moved.len
    }

    /// The node at `index`, walked to from the nearer end.
    func node(at index: Swift.UInt) -> Node? {
        if index <= len - 1 - index {
            var node = head
            for _ in 0..<index { node = node?.next }
            return node
        }
        var node = tail
        for _ in 0..<(len - 1 - index) { node = node?.prev }
        return node
    }

    /// `split_off`: the elements from `at` on as a list of their own, walking to the node before
    /// them from the nearer end.
    public func splitOff(_ at: Swift.UInt) throws(Panic) -> LinkedList<Held> {
        defer { wrote() }
        guard at <= len else {
            try Panics.raise("Cannot split off at a nonexistent index", at: StdLocations.current.collections.linkedListSplitOff)
        }
        if at == 0 { return taken() }
        let second = LinkedList<Held>()
        guard let before = node(at: at - 1), let first = before.next else { return second }
        first.prev = nil
        (second.head, second.tail, second.len) = (first, tail, len - at)
        before.next = nil
        tail = before
        len = at
        return second
    }

    /// `remove` (unstable `linked_list_remove`): the element at `at`, unlinked.
    public func remove(_ at: Swift.UInt) throws(Panic) -> Held {
        defer { wrote() }
        guard at < len, let node = node(at: at) else {
            try Panics.raise(
                "Cannot remove at an index outside of the list bounds", at: StdLocations.current.collections.linkedListRemove)
        }
        unlink(node)
        return node.element
    }

    func unlink(_ node: Node) {
        if let previous = node.prev { previous.next = node.next } else { head = node.next }
        if let following = node.next { following.prev = node.prev } else { tail = node.prev }
        len -= 1
    }

    /// `retain` (unstable `linked_list_retain`), which lends each element mutably: each element the
    /// predicate rejects unlinked and dropped as it is met, front to back.
    public func retainMut(
        _ keep: (MutRef<Held>) throws(Panic) -> Swift.Bool, _ dropElement: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        defer { wrote() }
        var node = head
        while let held = node {
            let next = held.next
            if !(try keep(place(held))) {
                unlink(held)
                try dropElement?(held.element)
            }
            node = next
        }
    }

    /// `retain` of elements a `&mut` of which is the element itself, an object of the runtime's.
    public func retain(
        _ keep: (Held) throws(Panic) -> Swift.Bool, _ dropElement: ((Held) throws(Panic) -> Void)? = nil
    ) throws(Panic) {
        try retainMut({ (place: MutRef<Held>) throws(Panic) in try keep(place.value) }, dropElement)
    }

    /// `extend`: each item pushed at the back.
    /// `extend`: each item pushed at the back by a `for_each`, which drops the iterator after.
    public func extend(_ items: Iter<Held>) throws(Panic) {
        try items.owning { () throws(Panic) in
            try items.forEach({ (item: Held) throws(Panic) in pushBack(item) }, at: StdLocations.current.iterators.linkedListExtendForEach)
        }
        try items.drop()
    }

    /// `FromIterator` and `From` of an array: an empty list extended; what the iterator panics
    /// in leaves dropped front to back.
    public static func gathered(_ items: Iter<Held>, _ dropElement: ((Held) throws(Panic) -> Void)? = nil) throws(Panic)
        -> LinkedList<Held>
    {
        let list = LinkedList<Held>()
        do throws(Panic) {
            try list.extend(items)
        } catch {
            Panics.unwinding(error) { () throws(Panic) in try list.drop(dropElement) }
            throw error
        }
        return list
    }

    /// The places of the elements, front to back, which `iter_mut` lends.
    var places: [MutRef<Held>] {
        var lent: [MutRef<Held>] = []
        var node = head
        while let held = node {
            lent.append(place(held))
            node = held.next
        }
        return lent
    }

    public func iter() -> Elements<Held> { Elements(elements, .sequential) }
    public func iterMut() -> Elements<MutRef<Held>> { Elements(places, .sequential) }

    /// `into_iter`: the elements given up, the list left empty.
    public func intoIter() -> Elements<Held> { Elements(taken().elements, .sequential) }

    /// `mem::replace` of the list a `&mut` is, and an assignment through one.
    public func replace(with other: LinkedList<Held>) -> LinkedList<Held> {
        defer { wrote() }
        let old = taken()
        let given = other.taken()
        (head, tail, len) = (given.head, given.tail, given.len)
        return old
    }

    /// `mem::swap` of two lists.
    public func swap(with other: LinkedList<Held>) {
        defer {
            wrote()
            other.wrote()
        }
        if self === other { return }
        let mine = taken()
        let theirs = other.taken()
        (head, tail, len) = (theirs.head, theirs.tail, theirs.len)
        (other.head, other.tail, other.len) = (mine.head, mine.tail, mine.len)
    }
}
