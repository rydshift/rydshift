/// `Box<T>`: a value the box alone holds. A move of a box shares the object, which Rust never
/// reaches again through the place it moved from, so a `&mut` of a box is the box itself, and a
/// type may hold itself through one, which a Swift value cannot.
public final class Box<Subject> {
    @usableFromInline var storedValue: Subject
    /// Where the box is a view of another's place (`placed`): what makes each of its changes
    /// that box's too, however the change ends. Any other box holds none, and a change of it
    /// costs only the test of this, which a loop of changes makes once (`Placing.swift`).
    @usableFromInline let placing: Placing<Box<Subject>>?
    /// Where the box is the source of views (`placed`): what makes each hold its value again as a
    /// change of it ends.
    @usableFromInline var viewers: Viewers? = nil
    /// Where it lies where no storage of the runtime's stands for it: at the alignment of a
    /// zero-sized value, as Rust's box of one does, or where an island has what it moved.
    public var dangling: Swift.UInt? = nil
    /// Where it lies once it took another box's place, or gave its own (`swap`, `replace`).
    var home: BoxHome? = nil

    @inlinable public var value: Subject {
        _read { yield storedValue }
        _modify {
            defer { wrote() }
            yield &storedValue
        }
    }

    /// `Box::new`.
    public init(_ value: Subject) {
        storedValue = value
        placing = nil
    }

    init(_ value: Subject, placing: Placing<Box<Subject>>) {
        storedValue = value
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

    /// The box as generic code on the other side of a call holds it, around what it holds made
    /// by `each`; a view of another's place crossed back is that box.
    public func crossed<Other>(_ each: (Subject) -> Other) -> Box<Other> {
        if let source = placing?.source as? Box<Other> { return source }
        let crossed = Box<Other>(each(storedValue))
        crossed.takePlace(of: owner)
        return crossed
    }

    /// The box as the other side of a call holds it, where both reach it as one place: a view
    /// each of whose changes, made back by `back`, is made this box's too, in place, and which
    /// then holds what this one holds made `toward` again, as `Vec.placed` holds its elements.
    public func placed<Other>(_ toward: @escaping (Subject) -> Other, _ back: @escaping (Other) -> Subject) -> Box<Other> {
        if let source = placing?.source as? Box<Other> { return source }
        let writing = Placing(source: self) { [self] (changed: Box<Other>) in
            value = back(changed.storedValue)
        }
        let made = Box<Other>(toward(storedValue), placing: writing)
        viewing.add { [weak self, weak made] () -> Swift.Bool in
            guard let self, let made else { return false }
            made.storedValue = toward(storedValue)
            made.viewers?.refresh()
            return true
        }
        return made
    }

    /// `mem::replace` of the box a `&mut` is, and an assignment through one: it holds
    /// `other`'s value, and what it held is a box of its own, each lying where the value did.
    public func replace(with other: Box<Subject>) -> Box<Subject> {
        let old = Box(value)
        old.takePlace(of: owner)
        owner.takePlace(of: other.owner)
        value = other.value
        return old
    }

    /// `mem::swap` of two boxes.
    public func swap(with other: Box<Subject>) {
        let (own, others) = (owner, other.owner)
        if own === others { return }
        let place = (own.kept, own.dangling)
        own.takePlace(of: others)
        (others.home, others.dangling) = place
        Swift.swap(&value, &other.value)
    }
}

/// The address of a box whose value another box took, or of a buffer one did, which no other object
/// is given while this is kept: an object's memory outlives it for as long as it is referred to
/// unowned, and a buffer's storage is kept.
final class BoxHome {
    private unowned let box: AnyObject
    private let storage: AnyObject?
    let address: Swift.UInt

    init(_ box: AnyObject) {
        self.box = box
        storage = nil
        address = RawPointers.objectAddress(box)
    }

    init(_ buffer: PlaceAddress) {
        box = buffer.storage
        storage = buffer.storage
        address = buffer.address
    }
}

/// A box of any type, by where it lies.
protocol HousedBox: AnyObject {
    var home: BoxHome? { get set }
    var dangling: Swift.UInt? { get set }
    var owner: HousedBox { get }
}

extension HousedBox {
    /// Where it lies, for another box to keep.
    var kept: BoxHome { home ?? BoxHome(self) }

    /// Lies where `other` does from here on.
    func takePlace(of other: HousedBox) {
        (home, dangling) = (other.kept, other.dangling)
    }
}

extension Box: HousedBox {
    /// The box whose place this one is: another's where it is a view of that (`placed`).
    var owner: HousedBox { (placing?.source as? HousedBox)?.owner ?? self }
}

// Each impl of the standard library's for a box is its value's, as Rust's forward to it.
extension Box {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>

        public static func fmt(_ value: Box<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>

        public static func fmt(_ value: Box<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    /// `Clone` of a box: a box of its value's clone.
    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>

        public static func clone(_ value: Box<Subject>, at location: Location) throws(Panic) -> Box<Subject> {
            Box(try Held.clone(value.value, at: StdLocations.current.library.boxCloneValue))
        }

        /// Rust's: what it holds cloned from what the source holds, in place.
        public static func cloneFrom(_ value: inout Box<Subject>, _ source: Box<Subject>, at location: Location) throws(Panic) {
            try Held.cloneFrom(&value.value, source.value, at: StdLocations.current.library.boxCloneFromValue)
        }
    }

    /// `Clone` of a boxed slice: `to_vec` of its elements, boxed.
    public enum SliceClone<Element: CloneWitness>: CloneWitness
    where Subject == ArraySlice<Element.Value> {
        public typealias Value = Box<Subject>

        public static func clone(_ value: Box<Subject>, at location: Location) throws(Panic) -> Box<Subject> {
            Box(try Vec<Element.Value>.clonedElements(
                value.value, Element.self, at: StdLocations.current.collections.vecCloneElement)[...])
        }

        public static func cloneFrom(_ value: inout Box<Subject>, _ source: Box<Subject>, at location: Location) throws(Panic) {
            try clonedFrom(&value, source, Element.self, nil)
        }
    }

    /// `Clone` of a boxed slice whose elements have glue: a clone that panics drops every
    /// element it made before the panic, as `to_vec`'s guard does.
    public enum SliceCloneDropping<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where Subject == ArraySlice<Element.Value>, Glue.Value == Element.Value {
        public typealias Value = Box<Subject>

        public static func clone(_ value: Box<Subject>, at location: Location) throws(Panic) -> Box<Subject> {
            Box(try Vec<Element.Value>.clonedElements(
                value.value, Element.self, at: StdLocations.current.collections.vecCloneElement
            ) { (element: Element.Value) throws(Panic) in
                try Glue.drop(element)
            }[...])
        }

        public static func cloneFrom(_ value: inout Box<Subject>, _ source: Box<Subject>, at location: Location) throws(Panic) {
            try clonedFrom(&value, source, Element.self) { (element: Element.Value) throws(Panic) in
                try Glue.drop(element)
            }
        }
    }

    /// A boxed slice's `clone_from`, Rust's: of the source's length, each element cloned from the
    /// source's in place; otherwise the clone written over the place and its elements dropped.
    static func clonedFrom<Element: CloneWitness>(
        _ value: inout Box<Subject>, _ source: Box<Subject>, _ cloning: Element.Type,
        _ dropping: ((Element.Value) throws(Panic) -> Void)?
    ) throws(Panic) where Subject == ArraySlice<Element.Value> {
        guard value.value.count == source.value.count else {
            let made = Box(try Vec<Element.Value>.clonedElements(
                source.value, Element.self, at: StdLocations.current.collections.vecCloneElement, dropping)[...])
            let replaced = value
            value = made
            if let dropping { try Panics.dropAll(replaced.value, dropping) }
            return
        }
        let start = value.value.startIndex
        for (offset, from) in source.value.enumerated() {
            try Element.cloneFrom(
                &value.value[start + offset], from, at: StdLocations.current.library.boxSliceCloneFromElement)
        }
    }

    /// `Default` of a box: a box of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>

        public static func `default`() throws(Panic) -> Box<Subject> {
            Box(try Held.default())
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>
        public typealias Other = Box<Held.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.value, other.value, at: StdLocations.current.library.boxEqValue)
        }

        public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try Held.ne(value.value, other.value)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>
        public typealias Other = Box<Held.Other>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(
                value.value, other.value, at: StdLocations.current.library.boxPartialCmpValue)
        }

        public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(value.value, other.value, at: StdLocations.current.library.boxLtValue)
        }

        public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(value.value, other.value, at: StdLocations.current.library.boxLeValue)
        }

        public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(value.value, other.value, at: StdLocations.current.library.boxGtValue)
        }

        public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(value.value, other.value, at: StdLocations.current.library.boxGeValue)
        }
    }

    /// `Ord` of a box: its value's `cmp`, and Rust's `max`, `min` and `clamp` by the box's
    /// comparisons, which are its value's.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Subject {
        public typealias Value = Box<Subject>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Held.cmp(value.value, other.value)
        }
    }
}

extension Box {
    /// `impl Iterator for Box<I>`: `next`, `size_hint`, `nth` and `last` are `Held`'s, as Rust's
    /// hands them to the impl of what the box holds, and the other methods Rust's defaults over
    /// them, which drop an item they pass over by `ItemGlue`.
    public enum Iterator<Held: IteratorWitness, ItemGlue: DropGlue>: IteratorImplWitness
    where Held.Value == Subject, ItemGlue.Value == Held.Item {
        public typealias Value = Box<Subject>
        public typealias Item = Held.Item

        static func place(_ boxed: Box<Subject>) -> MutRef<Subject> {
            MutRef(get: { boxed.value }, set: { (written: Subject) in boxed.value = written })
        }

        public static func next(_ iterator: MutRef<Box<Subject>>) throws(Panic) -> Held.Item? {
            try Held.next(place(iterator.value))
        }

        public static func sizeHint(_ iterator: Box<Subject>) throws(Panic) -> SizeHint {
            try Held.sizeHint(iterator.value)
        }

        public static func nth(_ iterator: MutRef<Box<Subject>>, _ index: Swift.UInt) throws(Panic) -> Held.Item? {
            try Held.nth(place(iterator.value), index)
        }

        public static func last(_ iterator: Box<Subject>) throws(Panic) -> Held.Item? {
            try Held.last(iterator.value)
        }

        public static func _dropItem(_ item: Held.Item) throws(Panic) {
            try ItemGlue.drop(item)
        }

        public static func _dropValue(_ iterator: Box<Subject>) throws(Panic) {
            try Held._dropValue(iterator.value)
        }
    }

    /// `impl DoubleEndedIterator for Box<I>`: `next_back` and `nth_back` are `Held`'s, and `rfold`
    /// and `try_rfold` Rust's defaults over them.
    public enum DoubleEndedIterator<Held: DoubleEndedIteratorWitness, ItemGlue: DropGlue>:
        DoubleEndedIteratorWitness
    where Held.Value == Subject, ItemGlue.Value == Held.Bound0.Item {
        public typealias Value = Box<Subject>
        public typealias Bound0 = Iterator<Held.Bound0, ItemGlue>

        public static func nextBack(_ iterator: MutRef<Box<Subject>>) throws(Panic) -> Held.Bound0.Item? {
            try Held.nextBack(Iterator<Held.Bound0, ItemGlue>.place(iterator.value))
        }

        public static func nthBack(_ iterator: MutRef<Box<Subject>>, _ index: Swift.UInt) throws(Panic) -> Held.Bound0.Item? {
            try Held.nthBack(Iterator<Held.Bound0, ItemGlue>.place(iterator.value), index)
        }
    }

    /// `impl ExactSizeIterator for Box<I>`: `len` is `Held`'s.
    public enum ExactSizeIterator<Held: ExactSizeIteratorWitness, ItemGlue: DropGlue>:
        ExactSizeIteratorWitness
    where Held.Value == Subject, ItemGlue.Value == Held.Bound0.Item {
        public typealias Value = Box<Subject>
        public typealias Bound0 = Iterator<Held.Bound0, ItemGlue>

        public static func len(_ iterator: Box<Subject>) throws(Panic) -> Swift.UInt {
            try Held.len(iterator.value)
        }
    }
}
