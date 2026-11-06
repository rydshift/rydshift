/// What a vector's capacity follows from, as Rust's `RawVec` reads it: its elements' size and
/// alignment, where the code that made it was handed their layout. Nothing hands a destructor
/// one, and a vector made there has none.
public struct VecGrowth: Sendable {
    let element: RustLayout?

    init(element: RustLayout?) {
        self.element = element
    }

    /// Elements of the layout the code that made the vector knows.
    public init(size: Swift.Int, align: Swift.Int) {
        element = RustLayout(size: size, align: align)
    }

    /// Elements of the layout generic code is handed, which may be missing.
    public init<Items: TableItemsKind>(_ items: Items.Type) {
        element = Items.rust
    }

    /// A vector whose elements alone are read, and never its capacity.
    public static let unknown = VecGrowth(element: nil)

    /// What a `String`'s bytes grow by.
    public static let bytes = VecGrowth(size: 1, align: 1)

    /// `RawVec::MIN_NON_ZERO_CAP`.
    static func minimumNonZero(_ element: RustLayout) -> Swift.UInt {
        element.size == 1 ? 8 : element.size <= 1024 ? 4 : 1
    }

    /// Whether a buffer of `count` elements of `element` is over `isize::MAX` bytes, as
    /// `Layout::array` refuses it.
    static func overflows(_ count: Swift.UInt, _ element: RustLayout) -> Swift.Bool {
        let limit = Swift.UInt(Swift.Int.max) - Swift.UInt(element.align - 1)
        let (bytes, overflow) = count.multipliedReportingOverflow(by: Swift.UInt(element.size))
        return overflow || bytes > limit
    }
}

/// `RawVec`'s cap, where it is known: unknown where the vector's elements' layout is, or where
/// it was collected in place of a vector whose was.
typealias Cap = Swift.UInt?

/// The buffer a vector's `IntoIter` holds: what its vector grew by, and its cap.
struct VecBuffer {
    let growth: VecGrowth
    let cap: Cap
}

extension Vec {
    /// `Vec::capacity`: `usize::MAX` for zero-sized elements.
    public var capacity: Swift.UInt {
        guard let element = growth.element, let cap else {
            fatalError(
                "rydshift: the capacity of a vector made where nothing handed its elements' layout")
        }
        return element.isZeroSized ? Swift.UInt.max : cap
    }

    /// Panics as `RawVec` does where a buffer of `count` elements cannot be laid out.
    static func checkedCap(_ count: Swift.UInt, _ growth: VecGrowth) throws(Panic) -> Cap {
        guard let element = growth.element else { return nil }
        if !element.isZeroSized && VecGrowth.overflows(count, element) {
            try Vec.capacityOverflow()
        }
        return count
    }

    static func capacityOverflow() throws(Panic) -> Never {
        try Panics.raise("capacity overflow", at: StdLocations.current.collections.capacityOverflow)
    }

    /// `RawVec::grow_amortized(len, additional)`.
    func growAmortized(_ additional: Swift.UInt) throws(Panic) {
        guard let element = growth.element, let held = cap else { return }
        let (required, overflow) = len.addingReportingOverflow(additional)
        if element.isZeroSized || overflow { try Vec.capacityOverflow() }
        let doubled = held.multipliedReportingOverflow(by: 2).partialValue
        let grown = Swift.max(Swift.max(doubled, required), VecGrowth.minimumNonZero(element))
        if VecGrowth.overflows(grown, element) { try Vec.capacityOverflow() }
        cap = grown
    }

    /// `RawVec::grow_exact(len, additional)`.
    func growExact(_ additional: Swift.UInt) throws(Panic) {
        guard let element = growth.element, cap != nil else { return }
        let (required, overflow) = len.addingReportingOverflow(additional)
        if element.isZeroSized || overflow { try Vec.capacityOverflow() }
        if VecGrowth.overflows(required, element) { try Vec.capacityOverflow() }
        cap = required
    }

    /// Whether `additional` more elements need more room than the vector has.
    func needsToGrow(_ additional: Swift.UInt) -> Swift.Bool {
        guard let element = growth.element, let held = cap else { return false }
        let room = (element.isZeroSized ? Swift.UInt.max : held) &- len
        return additional > room
    }

    /// `Vec::reserve`.
    public func reserve(_ additional: Swift.UInt) throws(Panic) {
        if needsToGrow(additional) { try growAmortized(additional) }
    }

    /// `Vec::reserve_exact`.
    public func reserveExact(_ additional: Swift.UInt) throws(Panic) {
        if needsToGrow(additional) { try growExact(additional) }
    }

    /// `RawVec::grow_one`, as `push` and `insert` grow a full vector.
    func growOne() throws(Panic) {
        guard let element = growth.element, let held = cap else { return }
        if element.isZeroSized ? len == Swift.UInt.max : len == held {
            try growAmortized(1)
        }
    }

    /// `into_iter`: an iterator that gives up its elements and holds its buffer, which a
    /// `collect` of it may reuse.
    public func intoIter(_ reading: Access) -> Elements<T> {
        let iterator = Elements(elements, reading)
        iterator.buffer = VecBuffer(growth: growth, cap: cap)
        return iterator
    }

    /// The cap of a vector collected in `buffer`, where Rust collects it in place: neither layout
    /// zero-sized, the alignments the same, and an element at most as large as one of the
    /// vector's. In place but unknown where either layout is.
    static func inPlaceCap(_ buffer: VecBuffer, _ growth: VecGrowth) -> Cap? {
        guard let from = buffer.growth.element, let into = growth.element else { return .some(nil) }
        guard !from.isZeroSized, !into.isZeroSized, from.align == into.align, from.size >= into.size
        else { return nil }
        return .some(buffer.cap.map { (held: Swift.UInt) in held * Swift.UInt(from.size) / Swift.UInt(into.size) })
    }

    /// `Vec::shrink_to_fit`.
    public func shrinkToFit() {
        guard let element = growth.element, !element.isZeroSized, let held = cap else { return }
        if held > len { cap = len }
    }

    /// `Vec::shrink_to`.
    public func shrinkTo(_ minimum: Swift.UInt) {
        guard let element = growth.element, !element.isZeroSized, let held = cap else { return }
        if held > minimum { cap = Swift.max(len, minimum) }
    }
}
