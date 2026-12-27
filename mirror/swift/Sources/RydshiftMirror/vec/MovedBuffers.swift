// A buffer that changes hands lies where it did, as Rust's does: the elements of a vector or a deque
// taken by another, by a boxed slice or out of one, and those a view of another side's holds.

/// A vector or a deque, by where the elements of its buffer lie.
protocol LyingElements: AnyObject {
    /// Its own, which a view of another's place does not read.
    var heldLying: ElementLying? { get set }
    /// The one it is a view of (`placed`).
    var viewedElements: LyingElements? { get }
}

extension LyingElements {
    /// Where its elements lie, where the program read where.
    var knownLying: ElementLying? {
        get { viewedElements.map(\.knownLying) ?? heldLying }
        set {
            if let viewedElements { viewedElements.knownLying = newValue } else { heldLying = newValue }
        }
    }

    /// The same, made the first time it is read.
    var lyingShared: ElementLying {
        if let knownLying { return knownLying }
        let made = ElementLying()
        knownLying = made
        return made
    }

    /// This one, made of a buffer that lies at `lying`.
    func lying(in lying: ElementLying?) -> Self {
        knownLying = lying
        return self
    }
}

extension Vec: LyingElements {
    var viewedElements: LyingElements? { placing?.source as? LyingElements }

    /// `Vec` of a boxed slice, in the buffer the box held.
    public convenience init(boxed: Box<ArraySlice<Held>>, growth: VecGrowth) {
        self.init(elements: Array(boxed.value), growth: growth)
        takeBuffer(of: boxed)
    }

    /// Its elements, made of what `boxed` held, lie where the box did, until they outgrow that.
    func takeBuffer(of boxed: HousedBox) {
        guard let size = growth.element?.size, size > 0, !elements.isEmpty else { return }
        let home = boxed.owner.kept
        let lying = ElementLying()
        lying.lying = PlaceAddress(home, dangling: boxed.owner.dangling ?? home.address)
        lying.spanned = size &* elements.count
        knownLying = lying
    }

    /// `Vec::into_boxed_slice`: a box of its elements, in its buffer.
    public var boxedSlice: Box<ArraySlice<Held>> { Box(elements[...]).lying(in: self) }
}

extension VecDeque: LyingElements {
    var viewedElements: LyingElements? { placing?.source as? LyingElements }
}

extension Box {
    /// `boxed`, a box of an array, as one of the slice of it, `value`, which lies where it did.
    public convenience init<Whole>(_ value: Subject, unsizing boxed: Box<Whole>) {
        self.init(value)
        takePlace(of: boxed.owner)
    }

    /// This box, made of the elements of `buffer`, where they lie.
    func lying(in buffer: LyingElements) -> Self {
        if let place = buffer.knownLying?.lying { home = BoxHome(place) }
        return self
    }
}
