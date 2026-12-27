/// What a vector's capacity follows from, as Rust's `RawVec` reads it: its elements' size and
/// alignment, where the code that made it was handed their layout. Nothing hands a destructor
/// one, and a vector made there has none.
public struct VecGrowth: Sendable {
    @usableFromInline let element: RustLayout?

    @usableFromInline init(element: RustLayout?) {
        self.element = element
    }

    /// Elements of the layout the code that made the vector knows.
    @inlinable public init(size: Swift.Int, align: Swift.Int) {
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
    @usableFromInline static func minimumNonZero(_ element: RustLayout) -> Swift.UInt {
        element.size == 1 ? 8 : element.size <= 1024 ? 4 : 1
    }

    /// Whether a buffer of `count` elements of `element` is over `isize::MAX` bytes, as
    /// `Layout::array` refuses it.
    @usableFromInline static func overflows(_ count: Swift.UInt, _ element: RustLayout) -> Swift.Bool {
        let limit = Swift.UInt(Swift.Int.max) - Swift.UInt(element.align - 1)
        let (bytes, overflow) = count.multipliedReportingOverflow(by: Swift.UInt(element.size))
        return overflow || bytes > limit
    }
}

/// `RawVec`'s cap, where it is known: unknown where the vector's elements' layout is, or where
/// it was collected in place of a vector whose was.
@usableFromInline typealias Cap = Swift.UInt?

/// The buffer a vector's `IntoIter` holds: what its vector grew by, its cap, and where it lies, once
/// the program reads where.
struct VecBuffer {
    let growth: VecGrowth
    let cap: Cap
    var lying: ElementLying? = nil
}

/// `RawVec`'s arithmetic, of a buffer of `cap` that holds `len` elements: a vector's, a deque's
/// and a heap's. A cap or a layout unknown stays unknown.
extension VecGrowth {
    /// `capacity`: `usize::MAX` for zero-sized elements.
    func capacity(_ cap: Cap, of what: StaticString) -> Swift.UInt {
        guard let element, let cap else {
            fatalError("rydshift: the capacity of a \(what) made where nothing handed its elements' layout")
        }
        return element.isZeroSized ? Swift.UInt.max : cap
    }

    /// Panics as `RawVec` does where a buffer of `count` elements cannot be laid out.
    func checked(_ count: Swift.UInt) throws(Panic) -> Cap {
        guard let element else { return nil }
        if !element.isZeroSized && VecGrowth.overflows(count, element) { try VecGrowth.capacityOverflow() }
        return count
    }

    @usableFromInline static func capacityOverflow() throws(Panic) -> Never {
        try Panics.raise("capacity overflow", at: StdLocations.current.collections.capacityOverflow)
    }

    /// `RawVec::grow_amortized(len, additional)`.
    @usableFromInline func amortized(_ cap: Cap, _ len: Swift.UInt, _ additional: Swift.UInt) throws(Panic) -> Cap {
        guard let element, let held = cap else { return cap }
        let (required, overflow) = len.addingReportingOverflow(additional)
        if element.isZeroSized || overflow { try VecGrowth.capacityOverflow() }
        let doubled = held.multipliedReportingOverflow(by: 2).partialValue
        let grown = Swift.max(Swift.max(doubled, required), VecGrowth.minimumNonZero(element))
        if VecGrowth.overflows(grown, element) { try VecGrowth.capacityOverflow() }
        return grown
    }

    /// `RawVec::grow_exact(len, additional)`.
    func exact(_ cap: Cap, _ len: Swift.UInt, _ additional: Swift.UInt) throws(Panic) -> Cap {
        guard let element, cap != nil else { return cap }
        let (required, overflow) = len.addingReportingOverflow(additional)
        if element.isZeroSized || overflow { try VecGrowth.capacityOverflow() }
        if VecGrowth.overflows(required, element) { try VecGrowth.capacityOverflow() }
        return required
    }

    /// Whether `additional` more elements need more room than the buffer has.
    func needsToGrow(_ cap: Cap, _ len: Swift.UInt, _ additional: Swift.UInt) -> Swift.Bool {
        guard let element, let held = cap else { return false }
        let room = (element.isZeroSized ? Swift.UInt.max : held) &- len
        return additional > room
    }

    /// `reserve`.
    func reserved(_ cap: Cap, _ len: Swift.UInt, _ additional: Swift.UInt) throws(Panic) -> Cap {
        needsToGrow(cap, len, additional) ? try amortized(cap, len, additional) : cap
    }

    /// `reserve_exact`.
    func reservedExactly(_ cap: Cap, _ len: Swift.UInt, _ additional: Swift.UInt) throws(Panic) -> Cap {
        needsToGrow(cap, len, additional) ? try exact(cap, len, additional) : cap
    }

    /// `RawVec::grow_one`, as a push grows a full buffer.
    @inlinable func grownByOne(_ cap: Cap, _ len: Swift.UInt) throws(Panic) -> Cap {
        guard let element, let held = cap else { return cap }
        let full = element.size == 0 ? len == Swift.UInt.max : len == held
        return full ? try amortized(cap, len, 1) : cap
    }

    /// `shrink_to(minimum)`, and `shrink_to_fit` as `shrink_to(0)`.
    func shrunk(_ cap: Cap, _ len: Swift.UInt, to minimum: Swift.UInt) -> Cap {
        guard let element, !element.isZeroSized, let held = cap, held > minimum else { return cap }
        return Swift.max(len, minimum)
    }
}

extension Vec {
    /// `Vec::capacity`: `usize::MAX` for zero-sized elements.
    public var capacity: Swift.UInt { growth.capacity(cap, of: "vector") }

    /// Panics as `RawVec` does where a buffer of `count` elements cannot be laid out.
    static func checkedCap(_ count: Swift.UInt, _ growth: VecGrowth) throws(Panic) -> Cap {
        try growth.checked(count)
    }

    static func capacityOverflow() throws(Panic) -> Never { try VecGrowth.capacityOverflow() }

    /// `RawVec::grow_amortized(len, additional)`.
    func growAmortized(_ additional: Swift.UInt) throws(Panic) {
        cap = try growth.amortized(cap, len, additional)
    }

    /// `RawVec::grow_exact(len, additional)`.
    func growExact(_ additional: Swift.UInt) throws(Panic) {
        cap = try growth.exact(cap, len, additional)
    }

    /// Whether `additional` more elements need more room than the vector has.
    func needsToGrow(_ additional: Swift.UInt) -> Swift.Bool {
        growth.needsToGrow(cap, len, additional)
    }

    /// `Vec::reserve`.
    public func reserve(_ additional: Swift.UInt) throws(Panic) {
        cap = try growth.reserved(cap, len, additional)
    }

    /// `Vec::reserve_exact`.
    public func reserveExact(_ additional: Swift.UInt) throws(Panic) {
        cap = try growth.reservedExactly(cap, len, additional)
    }

    /// `RawVec::grow_one`, as `push` and `insert` grow a full vector.
    func growOne() throws(Panic) {
        cap = try growth.grownByOne(cap, len)
    }

    /// `into_iter`: an iterator that gives up its elements and holds its buffer, which a
    /// `collect` of it may reuse.
    public func intoIter(_ reading: Access) -> Elements<Held> {
        let iterator = Elements(elements, reading)
        iterator.buffer = VecBuffer(growth: growth, cap: cap, lying: knownLying)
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
    public func shrinkToFit() { cap = growth.shrunk(cap, len, to: 0) }

    /// `Vec::shrink_to`.
    public func shrinkTo(_ minimum: Swift.UInt) { cap = growth.shrunk(cap, len, to: minimum) }
}
