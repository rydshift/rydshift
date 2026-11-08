/// `cell::Cell<T>`: a value changed through a shared reference. An object, so every reference to
/// one reaches the same value.
public final class Cell<T> {
    /// What it holds, where it holds it itself.
    private var held: T
    /// Where it reads and writes what it holds otherwise: the cell of an array a cell of a slice
    /// was unsized from, whose elements the two share.
    private let place: MutRef<T>?
    public var value: T {
        get { place?.value ?? held }
        set {
            if let place {
                place.value = newValue
            } else {
                held = newValue
            }
        }
        _modify {
            if let place {
                var reached = place.value
                yield &reached
                place.value = reached
            } else {
                yield &held
            }
        }
    }

    /// `Cell::new`.
    public init(_ value: T) {
        self.held = value
        self.place = nil
    }

    /// A cell whose value is what `place` reaches.
    init(placed place: MutRef<T>) {
        self.held = place.value
        self.place = place
    }

    public func get() -> T { value }

    public func set(_ replacement: T) { value = replacement }

    public func set(_ replacement: T, _ dropping: (T) throws(Panic) -> Void) throws(Panic) {
        let previous = replace(replacement)
        try dropping(previous)
    }

    public func replace(_ replacement: T) -> T {
        let previous = value
        value = replacement
        return previous
    }

    /// `Cell::take`: the value, its type's default left in its place.
    public func take<Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> T where Made.Value == T {
        replace(try Made.default())
    }

    public func intoInner() -> T { value }

    /// `Cell::get_mut`: the place of its value.
    public func getMut() -> MutRef<T> {
        MutRef(get: { self.value }, set: { self.value = $0 })
    }

    /// `get_mut` of a value an object of the runtime's, which its `&mut` is.
    public func getMutObject() -> T { value }

    /// `Cell::swap`, which does nothing of a cell with itself.
    public func swap(_ other: Cell<T>) {
        if self === other { return }
        (value, other.value) = (other.value, value)
    }

    /// `impl<T: Copy> Clone for Cell<T>`: a cell of what it holds.
    public enum Clone: CloneWitness {
        public typealias Value = Cell<T>

        public static func clone(_ value: Cell<T>, at location: Location) throws(Panic) -> Cell<T> { Cell(value.get()) }
    }

    /// A struct of the value it holds.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = Cell<T>

        public static func fmt(_ value: Cell<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let held = value.get()
            return try Formatter.debugStruct(
                formatter, Str("Cell"),
                [(Str("value"), DynDebug { (formatter: Formatter) throws(Panic) in try Held.fmt(held, formatter) })])
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = Cell<T>
        public typealias Other = Cell<T>

        public static func eq(_ value: Cell<T>, _ other: Cell<T>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.get(), other.get(), at: StdLocations.current.library.cellEqValue)
        }
    }

    /// `PartialOrd`: each comparison is the held type's same method on the two copied values.
    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == T, Held.Other == T {
        public typealias Value = Cell<T>
        public typealias Other = Cell<T>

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
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == T {
        public typealias Value = Cell<T>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Held.cmp(value.get(), other.get())
        }
    }

    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = Cell<T>

        public static func `default`() throws(Panic) -> Cell<T> { Cell(try Held.default()) }
    }
}

/// The borrows of a `RefCell`, which a cell of a trait object made of its value shares.
final class BorrowFlag {
    var count = 0
}

/// `cell::RefCell<T>`: a value borrowed through a shared reference, its borrows counted as they are
/// made and dropped: many shared at once, or one mutable.
public final class RefCell<T> {
    /// What it holds, where it holds it itself.
    private var held: T
    /// Where it reads and writes what it holds otherwise: the cell of an array a cell of a slice
    /// was unsized from, whose elements the two share.
    private let place: MutRef<T>?
    public internal(set) var value: T {
        get { place?.value ?? held }
        set {
            if let place {
                place.value = newValue
            } else {
                held = newValue
            }
        }
        _modify {
            if let place {
                var reached = place.value
                yield &reached
                place.value = reached
            } else {
                yield &held
            }
        }
    }
    /// How many shared borrows there are, or -1 while there is a mutable one, which a cell of a
    /// trait object made of this cell's value shares.
    let flag: BorrowFlag
    var borrows: Swift.Int {
        get { flag.count }
        set { flag.count = newValue }
    }

    /// `RefCell::new`.
    public convenience init(_ value: T) {
        self.init(value, flag: BorrowFlag())
    }

    init(_ value: T, flag: BorrowFlag) {
        self.held = value
        self.place = nil
        self.flag = flag
    }

    /// A cell whose value is what `place` reaches, and whose borrows are `flag`.
    init(placed place: MutRef<T>, flag: BorrowFlag) {
        self.held = place.value
        self.place = place
        self.flag = flag
    }

    /// `RefCell::borrow`.
    public func borrow(at location: Location) throws(Panic) -> Ref<T> {
        if borrows < 0 { try Panics.raise("RefCell already mutably borrowed", at: location) }
        return borrowAssumingAvailable()
    }

    /// A shared borrow after its caller has established that no mutable borrow exists.
    private func borrowAssumingAvailable() -> Ref<T> {
        borrows += 1
        return Ref(read: { self.value }, retain: { self.borrows += 1 }, release: { self.borrows -= 1 })
    }

    /// `RefCell::borrow_mut`.
    public func borrowMut(at location: Location) throws(Panic) -> RefMut<T> {
        if borrows != 0 { try Panics.raise("RefCell already borrowed", at: location) }
        borrows = -1
        return RefMut(place: MutRef(get: { self.value }, set: { self.value = $0 }), release: { self.borrows = 0 })
    }

    /// `RefCell::try_borrow`: a shared borrow, or the error while a mutable one exists.
    public func tryBorrow() -> RustResult<Ref<T>, BorrowError> {
        borrows < 0 ? .err(BorrowError()) : .ok(borrowAssumingAvailable())
    }

    /// `RefCell::try_borrow_mut`: a mutable borrow, or the error while any borrow exists.
    public func tryBorrowMut() -> RustResult<RefMut<T>, BorrowMutError> {
        if borrows != 0 { return .err(BorrowMutError()) }
        borrows = -1
        return .ok(RefMut(place: MutRef(get: { self.value }, set: { self.value = $0 }), release: { self.borrows = 0 }))
    }

    public func intoInner() -> T { value }

    /// `RefCell::swap`: the values swapped, this cell borrowed mutably, then `other`, so a cell
    /// swapped with itself panics at the second.
    public func swap(_ other: RefCell<T>) throws(Panic) {
        let mine = try borrowMut(at: StdLocations.current.library.refCellSwapSelf)
        defer { mine.release() }
        let theirs = try other.borrowMut(at: StdLocations.current.library.refCellSwapOther)
        defer { theirs.release() }
        let held = mine.place.value
        mine.place.value = theirs.place.value
        theirs.place.value = held
    }

    /// `RefCell::replace`: `mem::replace(&mut *self.borrow_mut(), t)`.
    public func replace(_ replacement: T, at location: Location) throws(Panic) -> T {
        let guarded = try borrowMut(at: location)
        defer { guarded.release() }
        let previous = guarded.place.value
        guarded.place.value = replacement
        return previous
    }

    /// `RefCell::replace_with`: the replacement made of a `&mut` of the value, borrowed for both.
    public func replaceWith(_ replacing: (MutRef<T>) throws(Panic) -> T, at location: Location) throws(Panic) -> T {
        let guarded = try borrowMut(at: location)
        defer { guarded.release() }
        let replacement = try replacing(guarded.place)
        let previous = guarded.place.value
        guarded.place.value = replacement
        return previous
    }

    /// `replace_with` of a value an object of the runtime's, which its `&mut` is.
    public func replaceWithObject(_ replacing: (T) throws(Panic) -> T, at location: Location) throws(Panic) -> T {
        try replaceWith({ (place: MutRef<T>) throws(Panic) in try replacing(place.value) }, at: location)
    }

    /// `RefCell::take`: the default made, then the value replaced by it.
    public func take<Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> T where Made.Value == T {
        try replace(try Made.default(), at: StdLocations.current.library.refCellTake)
    }

    /// `Debug`: a struct of the value, or of `<borrowed>` while it is borrowed mutably.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RefCell<T>

        public static func fmt(_ value: RefCell<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            guard value.borrows >= 0 else {
                return try Formatter.debugStruct(
                    formatter, Str("RefCell"),
                    [(Str("value"), DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str("<borrowed>")) })])
            }
            let guarded = value.borrowAssumingAvailable()
            defer { guarded.release() }
            let held = guarded.value
            return try Formatter.debugStruct(
                formatter, Str("RefCell"),
                [(Str("value"), DynDebug { (formatter: Formatter) throws(Panic) in try Held.fmt(held, formatter) })])
        }
    }

    /// `Clone`: a cell of a clone of the value, borrowed while it is cloned.
    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = RefCell<T>

        public static func clone(_ value: RefCell<T>, at location: Location) throws(Panic) -> RefCell<T> {
            let guarded = try value.borrow(at: location)
            defer { guarded.release() }
            return RefCell(try Held.clone(guarded.value, at: location))
        }

        public static func cloneFrom(
            _ value: inout RefCell<T>, _ source: RefCell<T>, at location: Location
        ) throws(Panic) {
            let guarded = try source.borrow(at: location)
            defer { guarded.release() }
            try Held.cloneFrom(&value.value, guarded.value, at: location)
        }
    }

    /// `PartialEq`: the values compared, each borrowed, the left first.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == T, Held.Other == T {
        public typealias Value = RefCell<T>
        public typealias Other = RefCell<T>

        public static func eq(
            _ value: RefCell<T>, _ other: RefCell<T>, at location: Location
        ) throws(Panic) -> Swift.Bool {
            let left = try value.borrow(at: location)
            defer { left.release() }
            let right = try other.borrow(at: location)
            defer { right.release() }
            return try Held.eq(left.value, right.value, at: location)
        }
    }

    /// `PartialOrd`: both values borrowed for the whole comparison, the left first.
    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == T, Held.Other == T {
        public typealias Value = RefCell<T>
        public typealias Other = RefCell<T>

        static func compared<Result>(
            _ value: RefCell<T>, _ other: RefCell<T>,
            at location: Location,
            _ compare: (T, T) throws(Panic) -> Result
        ) throws(Panic) -> Result {
            let left = try value.borrow(at: location)
            defer { left.release() }
            let right = try other.borrow(at: location)
            defer { right.release() }
            return try compare(left.value, right.value)
        }

        public static func partialCmp(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Ordering? {
            try compared(value, other, at: location) {
                (left: T, right: T) throws(Panic) -> Ordering? in
                try Held.partialCmp(left, right, at: location)
            }
        }

        public static func lt(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: T, right: T) throws(Panic) -> Swift.Bool in
                try Held.lt(left, right, at: location)
            }
        }

        public static func le(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: T, right: T) throws(Panic) -> Swift.Bool in
                try Held.le(left, right, at: location)
            }
        }

        public static func gt(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: T, right: T) throws(Panic) -> Swift.Bool in
                try Held.gt(left, right, at: location)
            }
        }

        public static func ge(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: T, right: T) throws(Panic) -> Swift.Bool in
                try Held.ge(left, right, at: location)
            }
        }
    }

    /// `Ord`: both values borrowed for `cmp`, the left first.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == T {
        public typealias Value = RefCell<T>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            let left = try value.borrow(at: StdLocations.current.library.partialOrdChainingLessPartialCmp)
            defer { left.release() }
            let right = try other.borrow(at: StdLocations.current.library.partialOrdChainingLessPartialCmp)
            defer { right.release() }
            return try Held.cmp(left.value, right.value)
        }
    }

    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = RefCell<T>

        public static func `default`() throws(Panic) -> RefCell<T> { RefCell(try Held.default()) }
    }
}

extension Cell {
    /// `mem::replace` of the cell a `&mut` is, and an assignment through one.
    public func replace(with other: Cell<T>) -> Cell<T> {
        Cell(replace(other.value))
    }

    /// `mem::swap` of two cells.
    public func swap(with other: Cell<T>) {
        swap(other)
    }
}

extension RefCell {
    /// `mem::replace` of the cell a `&mut` is, and an assignment through one: neither is borrowed,
    /// so each keeps its own flag.
    public func replace(with other: RefCell<T>) -> RefCell<T> {
        let old = RefCell(value)
        value = other.value
        return old
    }

    /// `mem::swap` of two cells, neither borrowed.
    public func swap(with other: RefCell<T>) {
        if self === other { return }
        Swift.swap(&value, &other.value)
    }
}
