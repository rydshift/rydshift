/// `&mut T`: a place the program changes through it. It reads and writes the place by the
/// closures it was made with, which capture the variable the place is in, so the place itself
/// is what changes. Rust keeps anything else from reaching the place while it is borrowed.
public struct MutRef<Element> {
    @usableFromInline let read: () -> Element
    @usableFromInline let write: (Element) -> Void
    /// Where the place is an object of the runtime's, which keeps its identity as it changes:
    /// what makes it take a value in place and gives back its old contents as an object of their
    /// own, which reading it cannot.
    @usableFromInline let exchange: ((Element) -> Element)?
    /// Where the place lies, which a raw pointer made of the reference has as its address: given
    /// where the place is one a pointer is made of.
    public let placeAddress: PlaceAddress?
    /// Where the place is a window of elements, the `MutSlice` it was made of, in a class of its
    /// own (`HeldWindow`): taken as a window again, it is that one, whose writes change an element
    /// where it is.
    @usableFromInline let window: AnyObject?

    @inlinable public init(get read: @escaping () -> Element, set write: @escaping (Element) -> Void) {
        self.read = read
        self.write = write
        self.exchange = nil
        self.placeAddress = nil
        self.window = nil
    }

    /// The reference to a place of its own that holds `value`.
    @inlinable public init(holding value: Element) {
        var held = value
        self.init(get: { held }, set: { (written: Element) in held = written })
    }

    /// A `&mut` of an object of the runtime's, which `exchange` makes take a value in place.
    @inlinable public init(
        get read: @escaping () -> Element, set write: @escaping (Element) -> Void,
        exchange: @escaping (Element) -> Element
    ) {
        self.read = read
        self.write = write
        self.exchange = exchange
        self.placeAddress = nil
        self.window = nil
    }

    @inlinable init(
        read: @escaping () -> Element, write: @escaping (Element) -> Void,
        exchange: ((Element) -> Element)?, placeAddress: PlaceAddress?, window: AnyObject? = nil
    ) {
        self.read = read
        self.write = write
        self.exchange = exchange
        self.placeAddress = placeAddress
        self.window = window
    }

    /// The reference to the same place, which lies at `address`.
    @inlinable public func placed(at address: PlaceAddress?) -> MutRef<Element> {
        MutRef(read: read, write: write, exchange: exchange, placeAddress: address, window: window)
    }

    /// The value in the place, which assigning to replaces.
    @inlinable public var value: Element {
        get { read() }
        nonmutating set { write(newValue) }
    }

    /// `mem::replace` through the reference: the place holds `other`, and what it held is given
    /// back.
    @inlinable public func replace(with other: Element) -> Element {
        if let exchange { return exchange(other) }
        let previous = value
        value = other
        return previous
    }

    /// `mem::swap` of two referred-to places.
    @inlinable public func swap(with other: MutRef<Element>) {
        // An object takes the other place's value before that place, which holds no object of its
        // own, is written: written first, the place would hold the object itself.
        if exchange == nil, other.exchange != nil { return other.swap(with: self) }
        let given = other.value
        let previous = replace(with: given)
        // An object that exchanges its contents with the one it takes gives that one back,
        // holding what it held: the other place holds it already.
        if exchange != nil, (previous as AnyObject) === (given as AnyObject) { return }
        _ = other.replace(with: previous)
    }
}

extension MutRef {
    /// `impl<W: fmt::Write> fmt::Write for &mut W` forwards through the borrowed place.
    public enum FmtWrite<Inner: FmtWriteWitness>: FmtWriteWitness where Inner.Value == Element {
        public typealias Value = MutRef<Element>

        public static func writeStr(
            _ writer: MutRef<MutRef<Element>>, _ text: Str
        ) throws(Panic) -> FmtResult {
            try Inner.writeStr(writer.value, text)
        }

        public static func writeChar(
            _ writer: MutRef<MutRef<Element>>, _ character: Unicode.Scalar
        ) throws(Panic) -> FmtResult {
            try Inner.writeChar(writer.value, character)
        }

        public static func writeFmt(
            _ writer: MutRef<MutRef<Element>>, _ arguments: Arguments
        ) throws(Panic) -> FmtResult {
            try Inner.writeFmt(writer.value, arguments)
        }
    }

    /// An independent place holding the default of `T`.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func `default`() throws(Panic) -> MutRef<Element> {
            var held = try Held.default()
            return MutRef(get: { held }, set: { (written: Element) in held = written })
        }
    }
}

extension MutRef {
    /// A `&mut` of an unsized place made from one of a sized place, `&mut dyn FnMut()` of
    /// `&mut F`: it reads what `read` makes of the place. Rust assigns no value to an unsized
    /// place, so nothing writes through it.
    public static func unsized<Source>(
        _ source: MutRef<Source>, _ read: @escaping (Source) -> Element
    ) -> MutRef<Element> {
        MutRef(get: { read(source.value) }, set: { _ in })
    }
}

/// What `&mut T` is formatted, compared and hashed by: `T`'s impls, of the value in the place.
extension MutRef {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Octal<Held: OctalWitness>: OctalWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum LowerHex<Held: LowerHexWitness>: LowerHexWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum UpperHex<Held: UpperHexWitness>: UpperHexWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Binary<Held: BinaryWitness>: BinaryWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum LowerExp<Held: LowerExpWitness>: LowerExpWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum UpperExp<Held: UpperExpWitness>: UpperExpWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>
        public typealias Other = MutRef<Held.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.value, other.value, at: StdLocations.current.library.mutRefEqValue)
        }

        public static func ne(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool {
            try Held.ne(value.value, other.value)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>
        public typealias Other = MutRef<Held.Other>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(
                value.value, other.value, at: StdLocations.current.library.mutRefPartialCmpValue)
        }

        public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(value.value, other.value, at: StdLocations.current.library.mutRefLtValue)
        }

        public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(value.value, other.value, at: StdLocations.current.library.mutRefLeValue)
        }

        public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(value.value, other.value, at: StdLocations.current.library.mutRefGtValue)
        }

        public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(value.value, other.value, at: StdLocations.current.library.mutRefGeValue)
        }

        public static func chainingLess(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingLess(value.value, other.value)
        }

        public static func chainingGreater(_ value: Value, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingGreater(value.value, other.value)
        }
    }

    /// `Ord`: its value's `cmp`, and Rust's `max`, `min` and `clamp` by the reference's
    /// comparisons, which are its value's.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Held.cmp(value.value, other.value)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Element {
        public typealias Value = MutRef<Element>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: MutRef<Element>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.value, state, hashing)
        }
    }
}

extension MutRef {
    /// `impl Iterator for &mut I`: `next`, `size_hint`, `nth` and `try_fold` are `Held`'s, as
    /// Rust's hands them to the impl of what the borrow reaches, `fold` its `try_fold`, and the
    /// other methods Rust's defaults over them, which drop an item they pass over by `ItemGlue`.
    /// A borrow drops nothing it borrows.
    public enum Iterator<Held: IteratorWitness, ItemGlue: DropGlue>: IteratorImplWitness
    where Held.Value == Element, ItemGlue.Value == Held.Item {
        public typealias Value = MutRef<Element>
        public typealias Item = Held.Item

        public static func next(_ iterator: MutRef<MutRef<Element>>) throws(Panic) -> Held.Item? {
            try Held.next(iterator.value)
        }

        public static func sizeHint(_ iterator: MutRef<Element>) throws(Panic) -> SizeHint {
            try Held.sizeHint(iterator.value)
        }

        public static func nth(_ iterator: MutRef<MutRef<Element>>, _ index: Swift.UInt) throws(Panic) -> Held.Item? {
            try Held.nth(iterator.value, index)
        }

        public static func fold<Accumulated>(
            _ iterator: MutRef<Element>, _ initial: Accumulated, _ folder: Owning<Accumulated, Held.Item, Accumulated>
        ) throws(Panic) -> Accumulated {
            folded(try Held.tryFold(iterator, initial) {
                (accumulated: Accumulated, item: Held.Item) throws(Panic) -> Flow<Accumulated, Never> in
                .proceed(try folder.call(accumulated, item))
            })
        }

        public static func tryFold<Accumulated, Stop>(
            _ iterator: MutRef<MutRef<Element>>, _ initial: Accumulated,
            _ folder: (Accumulated, Held.Item) throws(Panic) -> Flow<Accumulated, Stop>
        ) throws(Panic) -> Flow<Accumulated, Stop> {
            try Held.tryFold(iterator.value, initial, folder)
        }

        public static func _dropItem(_ item: Held.Item) throws(Panic) {
            try ItemGlue.drop(item)
        }

        public static func _dropValue(_ iterator: MutRef<Element>) throws(Panic) {}
    }

    /// `impl DoubleEndedIterator for &mut I`: `next_back`, `nth_back` and `try_rfold` are `Held`'s,
    /// and `rfold` its `try_rfold`.
    public enum DoubleEndedIterator<Held: DoubleEndedIteratorWitness, ItemGlue: DropGlue>:
        DoubleEndedIteratorWitness
    where Held.Value == Element, ItemGlue.Value == Held.Bound0.Item {
        public typealias Value = MutRef<Element>
        public typealias Bound0 = Iterator<Held.Bound0, ItemGlue>

        public static func nextBack(_ iterator: MutRef<MutRef<Element>>) throws(Panic) -> Held.Bound0.Item? {
            try Held.nextBack(iterator.value)
        }

        public static func nthBack(_ iterator: MutRef<MutRef<Element>>, _ index: Swift.UInt) throws(Panic) -> Held.Bound0.Item? {
            try Held.nthBack(iterator.value, index)
        }

        public static func rfold<Accumulated>(
            _ iterator: MutRef<Element>, _ initial: Accumulated,
            _ folder: Owning<Accumulated, Held.Bound0.Item, Accumulated>
        ) throws(Panic) -> Accumulated {
            folded(try Held.tryRfold(iterator, initial) {
                (accumulated: Accumulated, item: Held.Bound0.Item) throws(Panic) -> Flow<Accumulated, Never> in
                .proceed(try folder.call(accumulated, item))
            })
        }

        public static func tryRfold<Accumulated, Stop>(
            _ iterator: MutRef<MutRef<Element>>, _ initial: Accumulated,
            _ folder: (Accumulated, Held.Bound0.Item) throws(Panic) -> Flow<Accumulated, Stop>
        ) throws(Panic) -> Flow<Accumulated, Stop> {
            try Held.tryRfold(iterator.value, initial, folder)
        }
    }

    /// `impl ExactSizeIterator for &mut I`: `len` is `Held`'s.
    public enum ExactSizeIterator<Held: ExactSizeIteratorWitness, ItemGlue: DropGlue>:
        ExactSizeIteratorWitness
    where Held.Value == Element, ItemGlue.Value == Held.Bound0.Item {
        public typealias Value = MutRef<Element>
        public typealias Bound0 = Iterator<Held.Bound0, ItemGlue>

        public static func len(_ iterator: MutRef<Element>) throws(Panic) -> Swift.UInt {
            try Held.len(iterator.value)
        }
    }
}
