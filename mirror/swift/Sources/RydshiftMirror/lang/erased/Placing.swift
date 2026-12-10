// A place one side of a call holds as another type than the other side does, where an object of
// the runtime's in it changes in place: each side reaches the place through an object of its own
// type, and the object made of the other's is a view of it, each of whose changes is made the
// other's too, in place, as it is made. Rust's `&mut` is one place both sides reach, so what one
// side pushes to, clears or assigns an element of is the other's at once, however long the borrow
// lives after the call that lent it, a panic's unwinding included (`docs/swift-runtime.md`).
//
// Each member a vector, a deque or a box is changed through tests whether the object is a view, or
// the source of one, as the change ends: a view writes the change through, and a source makes each
// of its live views hold what it holds again, so a view read after its source changed by another
// path, as through an element given back of it, holds that change. A value of a program that is
// neither pays those tests alone, inlined where it is changed.

/// What makes each change of `Made`, an object made of `source` as a view of its place, the
/// source's too.
@usableFromInline
final class Placing<Made: AnyObject> {
    /// The object the view was made of, which crossing the view back to its type gives.
    let source: AnyObject
    @usableFromInline let written: (Made) -> Void

    init(source: AnyObject, written: @escaping (Made) -> Void) {
        self.source = source
        self.written = written
    }
}

/// The live views of a source (`placed`): what makes each hold the source's values again as a change
/// of the source ends, which says whether the view is still alive.
@usableFromInline
final class Viewers {
    var refreshers: [() -> Swift.Bool] = []

    init() {}

    func add(_ refresher: @escaping () -> Swift.Bool) {
        refreshers.append(refresher)
    }

    /// Makes each live view hold the source's values again, letting go of each view gone.
    @usableFromInline
    func refresh() {
        refreshers = refreshers.filter { (refresher: () -> Swift.Bool) in refresher() }
    }
}

extension Vec {
    /// The vector as the other side of a call holds it, where both reach it as one place: a view
    /// each of whose changes, made back by `back`, is made this vector's too, in place. An element
    /// a change puts in the view is made back a value of this vector's, and the view then holds
    /// one made `toward` of it, as of each it held: an object of the runtime's the view's caller
    /// puts in it and changes after is a view of this one's too.
    public func placed<Other>(_ toward: @escaping (Held) -> Other, _ back: @escaping (Other) -> Held) -> Vec<Other> {
        if let source = placing?.source as? Vec<Other> { return source }
        let writing = Placing(source: self) { [self] (changed: Vec<Other>) in
            take(changed.storedElements.map(back), changed.storedGrowth, changed.storedCap)
        }
        let made = Vec<Other>(
            elements: storedElements.map(toward), growth: storedGrowth, cap: storedCap,
            placing: writing)
        viewing.add { [weak self, weak made] () -> Swift.Bool in
            guard let self, let made else { return false }
            made.storedElements = storedElements.map(toward)
            made.storedGrowth = storedGrowth
            made.storedCap = storedCap
            made.viewers?.refresh()
            return true
        }
        return made
    }

    /// What a view of the vector's place holds, as one change of it.
    func take(_ elements: [Held], _ growth: VecGrowth, _ cap: Cap) {
        storedElements = elements
        storedGrowth = growth
        storedCap = cap
        wrote()
    }
}

extension VecDeque {
    /// The deque as the other side of a call holds it, where both reach it as one place: a view
    /// each of whose changes, made back by `back`, is made this deque's too, in place, each
    /// element in the same slot of a ring of the same capacity, and which then holds this one's
    /// elements made `toward` again, as `Vec.placed` holds its elements.
    public func placed<Other>(_ toward: @escaping (Held) -> Other, _ back: @escaping (Other) -> Held) -> VecDeque<Other> {
        if let source = placing?.source as? VecDeque<Other> { return source }
        let writing = Placing(source: self) { [self] (changed: VecDeque<Other>) in
            storedRing = changed.storedRing.map { (slot: Other?) in slot.map(back) }
            storedHead = changed.storedHead
            storedCount = changed.storedCount
            storedGrowth = changed.storedGrowth
            storedCap = changed.storedCap
            storedZeroHead = changed.storedZeroHead
            wrote()
        }
        let made = VecDeque<Other>(
            ring: storedRing.map { (slot: Held?) in slot.map(toward) }, head: storedHead,
            count: storedCount, growth: storedGrowth, cap: storedCap, placing: writing)
        made.storedZeroHead = storedZeroHead
        viewing.add { [weak self, weak made] () -> Swift.Bool in
            guard let self, let made else { return false }
            made.storedRing = storedRing.map { (slot: Held?) in slot.map(toward) }
            made.storedHead = storedHead
            made.storedCount = storedCount
            made.storedGrowth = storedGrowth
            made.storedCap = storedCap
            made.storedZeroHead = storedZeroHead
            made.viewers?.refresh()
            return true
        }
        return made
    }
}
