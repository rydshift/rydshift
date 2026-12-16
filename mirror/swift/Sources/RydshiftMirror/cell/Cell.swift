/// `cell::Cell<T>`: a value changed through a shared reference. An object, so every reference to
/// one reaches the same value.
public final class Cell<Subject> {
    /// What it holds, where it holds it itself: none of one in an island not read here yet.
    private var held: Subject?
    /// Where it reads and writes what it holds otherwise: the cell of an array a cell of a slice
    /// was unsized from, whose elements the two share, or an island the value is in.
    var place: MutRef<Subject>?
    /// What it is to the island it was lent to last.
    var linked: LinkedCell<Subject>?
    public var value: Subject {
        get {
            guard let value = place?.value ?? held else {
                fatalError("rydshift: a cell was read whose value an island has")
            }
            return value
        }
        set {
            if let place {
                place.value = newValue
            } else {
                held = newValue
            }
        }
        _modify {
            var reached = value
            if let place {
                yield &reached
                place.value = reached
            } else {
                // Moved out meanwhile, so what is changed is held once.
                held = nil
                defer { held = reached }
                yield &reached
            }
        }
    }

    /// `Cell::new`.
    public init(_ value: Subject) {
        self.held = value
        self.place = nil
    }

    /// A cell of an island's, whose value is read from there.
    init(unread: Void) {
        held = nil
        place = nil
    }

    /// A cell whose value is what `place` reaches.
    init(placed place: MutRef<Subject>) {
        self.held = place.value
        self.place = place
    }

    /// `Cell::from_mut`: a cell whose value is what `place` reaches.
    public static func fromMut(_ place: MutRef<Subject>) -> Cell<Subject> { Cell(placed: place) }

    public func get() -> Subject { value }

    public func set(_ replacement: Subject) { value = replacement }

    public func set(_ replacement: Subject, _ dropping: (Subject) throws(Panic) -> Void) throws(Panic) {
        let previous = replace(replacement)
        try dropping(previous)
    }

    public func replace(_ replacement: Subject) -> Subject {
        let previous = value
        value = replacement
        return previous
    }

    /// `Cell::take`: the value, its type's default left in its place.
    public func take<Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> Subject where Made.Value == Subject {
        replace(try Made.default())
    }

    public func intoInner() -> Subject { value }

    /// `Cell::get_mut`: the place of its value.
    public func getMut() -> MutRef<Subject> {
        MutRef(get: { self.value }, set: { element in self.value = element })
    }

    /// `get_mut` of a value an object of the runtime's, which its `&mut` is.
    public func getMutObject() -> Subject { value }

    /// `Cell::swap`, which does nothing of a cell with itself.
    public func swap(_ other: Cell<Subject>) {
        if self === other { return }
        (value, other.value) = (other.value, value)
    }

    /// `impl<T: Copy> Clone for Cell<T>`: a cell of what it holds.
    public enum Clone: CloneWitness {
        public typealias Value = Cell<Subject>

        public static func clone(_ value: Cell<Subject>, at location: Location) throws(Panic) -> Cell<Subject> { Cell(value.get()) }
    }

    /// A struct of the value it holds.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Subject {
        public typealias Value = Cell<Subject>

        public static func fmt(_ value: Cell<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let held = value.get()
            return try Formatter.debugStruct(
                formatter, Str("Cell"),
                [(Str("value"), DynDebug { (formatter: Formatter) throws(Panic) in try Held.fmt(held, formatter) })])
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = Cell<Subject>
        public typealias Other = Cell<Subject>

        public static func eq(_ value: Cell<Subject>, _ other: Cell<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.get(), other.get(), at: StdLocations.current.library.cellEqValue)
        }
    }

    /// `PartialOrd`: each comparison is the held type's same method on the two copied values.
    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = Cell<Subject>
        public typealias Other = Cell<Subject>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(
                value.get(), other.get(), at: StdLocations.current.library.cellPartialCmpValue)
        }

        public static func lt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(value.get(), other.get(), at: StdLocations.current.library.cellLtValue)
        }

        public static func le(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(value.get(), other.get(), at: StdLocations.current.library.cellLeValue)
        }

        public static func gt(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(value.get(), other.get(), at: StdLocations.current.library.cellGtValue)
        }

        public static func ge(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(value.get(), other.get(), at: StdLocations.current.library.cellGeValue)
        }
    }

    /// `Ord`: `cmp` of the two copied values, and Rust's defaults for the other methods.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Subject {
        public typealias Value = Cell<Subject>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Held.cmp(value.get(), other.get())
        }
    }

    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Subject {
        public typealias Value = Cell<Subject>

        public static func `default`() throws(Panic) -> Cell<Subject> { Cell(try Held.default()) }
    }
}

extension Cell {
    /// `mem::replace` of the cell a `&mut` is, and an assignment through one.
    public func replace(with other: Cell<Subject>) -> Cell<Subject> {
        Cell(replace(other.value))
    }

    /// `mem::swap` of two cells.
    public func swap(with other: Cell<Subject>) {
        swap(other)
    }
}
