/// `Box<T>`: a value the box alone holds. A move of a box shares the object, which Rust never
/// reaches again through the place it moved from, so a `&mut` of a box is the box itself, and a
/// type may hold itself through one, which a Swift value cannot.
public final class Box<T> {
    @usableFromInline var storedValue: T
    /// Where the box is a view of another's place (`placed`): what makes each of its changes
    /// that box's too, however the change ends. Any other box holds none, and a change of it
    /// costs only the test of this, which a loop of changes makes once (`Placing.swift`).
    @usableFromInline let placing: Placing<Box<T>>?
    /// Where the box is the source of views (`placed`): what makes each hold its value again as a
    /// change of it ends.
    @usableFromInline var viewers: Viewers? = nil

    @inlinable public var value: T {
        _read { yield storedValue }
        _modify {
            defer { wrote() }
            yield &storedValue
        }
    }

    /// `Box::new`.
    public init(_ value: T) {
        storedValue = value
        placing = nil
    }

    init(_ value: T, placing: Placing<Box<T>>) {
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
    public func crossed<Other>(_ each: (T) -> Other) -> Box<Other> {
        if let source = placing?.source as? Box<Other> { return source }
        return Box<Other>(each(storedValue))
    }

    /// The box as the other side of a call holds it, where both reach it as one place: a view
    /// each of whose changes, made back by `back`, is made this box's too, in place, and which
    /// then holds what this one holds made `toward` again, as `Vec.placed` holds its elements.
    public func placed<Other>(_ toward: @escaping (T) -> Other, _ back: @escaping (Other) -> T) -> Box<Other> {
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
    /// `other`'s value, and what it held is a box of its own.
    public func replace(with other: Box<T>) -> Box<T> {
        let old = Box(value)
        value = other.value
        return old
    }

    /// `mem::swap` of two boxes.
    public func swap(with other: Box<T>) {
        if self === other { return }
        Swift.swap(&value, &other.value)
    }
}

// Each impl of the standard library's for a box is its value's, as Rust's forward to it.
extension Box {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = Box<T>

        public static func fmt(_ value: Box<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == T {
        public typealias Value = Box<T>

        public static func fmt(_ value: Box<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    /// `Clone` of a box: a box of its value's clone.
    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = Box<T>

        public static func clone(_ value: Box<T>, at location: Location) throws(Panic) -> Box<T> {
            Box(try Held.clone(value.value, at: StdLocations.current.library.boxCloneValue))
        }
    }

    /// `Clone` of a boxed slice: `to_vec` of its elements, boxed.
    public enum SliceClone<Element: CloneWitness>: CloneWitness
    where T == ArraySlice<Element.Value> {
        public typealias Value = Box<T>

        public static func clone(_ value: Box<T>, at location: Location) throws(Panic) -> Box<T> {
            Box(try Vec<Element.Value>.clonedElements(
                value.value, Element.self, at: StdLocations.current.collections.vecCloneElement)[...])
        }
    }

    /// `Clone` of a boxed slice whose elements have glue: a clone that panics drops every
    /// element it made before the panic, as `to_vec`'s guard does.
    public enum SliceCloneDropping<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where T == ArraySlice<Element.Value>, Glue.Value == Element.Value {
        public typealias Value = Box<T>

        public static func clone(_ value: Box<T>, at location: Location) throws(Panic) -> Box<T> {
            Box(try Vec<Element.Value>.clonedElements(
                value.value, Element.self, at: StdLocations.current.collections.vecCloneElement
            ) { (element: Element.Value) throws(Panic) in
                try Glue.drop(element)
            }[...])
        }
    }

    /// `Default` of a box: a box of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = Box<T>

        public static func `default`() throws(Panic) -> Box<T> {
            Box(try Held.default())
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T {
        public typealias Value = Box<T>
        public typealias Other = Box<Held.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.value, other.value, at: StdLocations.current.library.boxEqValue)
        }

        public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try Held.ne(value.value, other.value)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == T {
        public typealias Value = Box<T>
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
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == T {
        public typealias Value = Box<T>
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
    where Held.Value == T, ItemGlue.Value == Held.Item {
        public typealias Value = Box<T>
        public typealias Item = Held.Item

        static func place(_ boxed: Box<T>) -> MutRef<T> {
            MutRef(get: { boxed.value }, set: { (written: T) in boxed.value = written })
        }

        public static func next(_ iterator: MutRef<Box<T>>) throws(Panic) -> Held.Item? {
            try Held.next(place(iterator.value))
        }

        public static func sizeHint(_ iterator: Box<T>) throws(Panic) -> SizeHint {
            try Held.sizeHint(iterator.value)
        }

        public static func nth(_ iterator: MutRef<Box<T>>, _ index: Swift.UInt) throws(Panic) -> Held.Item? {
            try Held.nth(place(iterator.value), index)
        }

        public static func last(_ iterator: Box<T>) throws(Panic) -> Held.Item? {
            try Held.last(iterator.value)
        }

        public static func _dropItem(_ item: Held.Item) throws(Panic) {
            try ItemGlue.drop(item)
        }

        public static func _dropValue(_ iterator: Box<T>) throws(Panic) {
            try Held._dropValue(iterator.value)
        }
    }

    /// `impl DoubleEndedIterator for Box<I>`: `next_back` and `nth_back` are `Held`'s, and `rfold`
    /// and `try_rfold` Rust's defaults over them.
    public enum DoubleEndedIterator<Held: DoubleEndedIteratorWitness, ItemGlue: DropGlue>:
        DoubleEndedIteratorWitness
    where Held.Value == T, ItemGlue.Value == Held.Bound0.Item {
        public typealias Value = Box<T>
        public typealias Bound0 = Iterator<Held.Bound0, ItemGlue>

        public static func nextBack(_ iterator: MutRef<Box<T>>) throws(Panic) -> Held.Bound0.Item? {
            try Held.nextBack(Iterator<Held.Bound0, ItemGlue>.place(iterator.value))
        }

        public static func nthBack(_ iterator: MutRef<Box<T>>, _ index: Swift.UInt) throws(Panic) -> Held.Bound0.Item? {
            try Held.nthBack(Iterator<Held.Bound0, ItemGlue>.place(iterator.value), index)
        }
    }

    /// `impl ExactSizeIterator for Box<I>`: `len` is `Held`'s.
    public enum ExactSizeIterator<Held: ExactSizeIteratorWitness, ItemGlue: DropGlue>:
        ExactSizeIteratorWitness
    where Held.Value == T, ItemGlue.Value == Held.Bound0.Item {
        public typealias Value = Box<T>
        public typealias Bound0 = Iterator<Held.Bound0, ItemGlue>

        public static func len(_ iterator: Box<T>) throws(Panic) -> Swift.UInt {
            try Held.len(iterator.value)
        }
    }
}
