// A place one side of a call holds as another type than the other side does, where an object of
// the runtime's in it changes in place: each side reaches the place through an object of its own
// type, and the object made of the other's is a view of it, each of whose changes is made the
// other's too, in place, as it is made. Rust's `&mut` is one place both sides reach, so what one
// side pushes to, clears or assigns an element of is the other's at once, however long the borrow
// lives after the call that lent it, a panic's unwinding included (`docs/swift-runtime.md`).
//
// Each member a vector, a deque or a box is changed through tests whether the object is a view as
// the change ends, and only a view writes the change through: a value of a program that is no
// view pays that test alone, inlined where it is changed.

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

extension VecDeque {
    /// The deque as the other side of a call holds it, where both reach it as one place: a view
    /// each of whose changes, made back by `back`, is made this deque's too, in place, each
    /// element in the same slot of a ring of the same capacity, and which then holds this one's
    /// elements made `toward` again, as `Vec.placed` holds its elements.
    public func placed<Other>(_ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> VecDeque<Other> {
        if let source = placing?.source as? VecDeque<Other> { return source }
        let writing = Placing(source: self) { [self] (changed: VecDeque<Other>) in
            storedRing = changed.storedRing.map { (slot: Other?) in slot.map(back) }
            storedHead = changed.storedHead
            storedCount = changed.storedCount
            storedGrowth = changed.storedGrowth
            storedCap = changed.storedCap
            storedZeroHead = changed.storedZeroHead
            self.placing?.written(self)
            changed.storedRing = storedRing.map { (slot: T?) in slot.map(toward) }
        }
        let made = VecDeque<Other>(
            ring: storedRing.map { (slot: T?) in slot.map(toward) }, head: storedHead,
            count: storedCount, growth: storedGrowth, cap: storedCap, placing: writing)
        made.storedZeroHead = storedZeroHead
        return made
    }
}
