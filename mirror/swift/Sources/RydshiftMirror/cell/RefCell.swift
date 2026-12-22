/// The borrows of a `RefCell`, which a cell of a trait object made of its value shares.
final class BorrowFlag {
    var count = 0
    /// The island the value is in, which each borrow asks.
    var link: (any BorrowLink)?
}

/// A `RefCell` whose value is in an island (`island/IslandCells.swift`).
protocol BorrowLink: AnyObject {
    /// Begins a shared borrow, with the value the island has: false where one it made prevents it.
    func borrowed() -> Swift.Bool
    /// Begins the mutable borrow, the value taken from the island until `put`.
    func taken() -> Swift.Bool
    func released()
    func put()
}

/// `cell::RefCell<T>`: a value borrowed through a shared reference, its borrows counted as they are
/// made and dropped: many shared at once, or one mutable.
public final class RefCell<Subject> {
    /// What it holds, where it holds it itself: none of one in an island not read here yet.
    private var held: Subject?
    /// Where it reads and writes what it holds otherwise: the cell of an array a cell of a slice
    /// was unsized from, whose elements the two share.
    private let place: MutRef<Subject>?
    public internal(set) var value: Subject {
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
    /// How many shared borrows there are, or -1 while there is a mutable one, which a cell of a
    /// trait object made of this cell's value shares.
    let flag: BorrowFlag
    /// What it is to the island it was lent to last.
    var linked: LinkedRefCell<Subject>?
    var borrows: Swift.Int {
        get { flag.count }
        set { flag.count = newValue }
    }

    /// `RefCell::new`.
    public convenience init(_ value: Subject) {
        self.init(value, flag: BorrowFlag())
    }

    init(_ value: Subject, flag: BorrowFlag) {
        self.held = value
        self.place = nil
        self.flag = flag
    }

    /// A cell of an island's, whose value is read from there as it is borrowed.
    init(unread: Void) {
        held = nil
        place = nil
        flag = BorrowFlag()
    }

    /// A cell whose value is what `place` reaches, and whose borrows are `flag`.
    init(placed place: MutRef<Subject>, flag: BorrowFlag) {
        self.held = place.value
        self.place = place
        self.flag = flag
    }

    /// `RefCell::borrow`.
    public func borrow(at location: Location) throws(Panic) -> Ref<Subject> {
        guard let borrow = borrowedShared() else {
            try Panics.raise("RefCell already mutably borrowed", at: location)
        }
        return borrow
    }

    /// A shared borrow, where no mutable one exists.
    private func borrowedShared() -> Ref<Subject>? {
        if borrows < 0 || flag.link?.borrowed() == false { return nil }
        borrows += 1
        return Ref(
            read: { self.value },
            retain: {
                _ = self.flag.link?.borrowed()
                self.borrows += 1
            },
            release: {
                self.borrows -= 1
                self.flag.link?.released()
            })
    }

    /// The mutable borrow, where no other exists.
    private func borrowedMutable() -> RefMut<Subject>? {
        if borrows != 0 || flag.link?.taken() == false { return nil }
        borrows = -1
        return RefMut(
            place: MutRef(get: { self.value }, set: { element in self.value = element }),
            release: {
                self.borrows = 0
                self.flag.link?.put()
            })
    }

    /// `RefCell::borrow_mut`.
    public func borrowMut(at location: Location) throws(Panic) -> RefMut<Subject> {
        guard let borrow = borrowedMutable() else {
            try Panics.raise("RefCell already borrowed", at: location)
        }
        return borrow
    }

    /// `RefCell::try_borrow`: a shared borrow, or the error while a mutable one exists.
    public func tryBorrow() -> RustResult<Ref<Subject>, BorrowError> {
        borrowedShared().map { .ok($0) } ?? .err(BorrowError())
    }

    /// `RefCell::try_borrow_mut`: a mutable borrow, or the error while any borrow exists.
    public func tryBorrowMut() -> RustResult<RefMut<Subject>, BorrowMutError> {
        borrowedMutable().map { .ok($0) } ?? .err(BorrowMutError())
    }

    /// `borrow` of a cell whose value lies `offset` bytes into it, where the program reads that.
    public func borrowPlaced(_ offset: Swift.UInt, at location: Location) throws(Panic) -> Ref<Subject> {
        placed(try borrow(at: location), offset)
    }

    /// `borrow_mut` of a cell whose value lies `offset` bytes into it.
    public func borrowMutPlaced(_ offset: Swift.UInt, at location: Location) throws(Panic) -> RefMut<Subject> {
        placed(try borrowMut(at: location), offset)
    }

    /// `try_borrow` of a cell whose value lies `offset` bytes into it.
    public func tryBorrowPlaced(_ offset: Swift.UInt) -> RustResult<Ref<Subject>, BorrowError> {
        borrowedShared().map { .ok(placed($0, offset)) } ?? .err(BorrowError())
    }

    /// `try_borrow_mut` of a cell whose value lies `offset` bytes into it.
    public func tryBorrowMutPlaced(_ offset: Swift.UInt) -> RustResult<RefMut<Subject>, BorrowMutError> {
        borrowedMutable().map { .ok(placed($0, offset)) } ?? .err(BorrowMutError())
    }

    /// `guarded`, a borrow of the value, at where the value lies: `offset` bytes into this cell.
    private func placed(_ guarded: Ref<Subject>, _ offset: Swift.UInt) -> Ref<Subject> {
        var placed = guarded
        placed.lying = PlaceAddress(self, offset: offset)
        return placed
    }

    private func placed(_ guarded: RefMut<Subject>, _ offset: Swift.UInt) -> RefMut<Subject> {
        RefMut(place: guarded.place.placed(at: PlaceAddress(self, offset: offset)), release: guarded.release)
    }

    public func intoInner() -> Subject { value }

    /// `RefCell::swap`: the values swapped, this cell borrowed mutably, then `other`, so a cell
    /// swapped with itself panics at the second.
    public func swap(_ other: RefCell<Subject>) throws(Panic) {
        let mine = try borrowMut(at: StdLocations.current.library.refCellSwapSelf)
        defer { mine.release() }
        let theirs = try other.borrowMut(at: StdLocations.current.library.refCellSwapOther)
        defer { theirs.release() }
        let held = mine.place.value
        mine.place.value = theirs.place.value
        theirs.place.value = held
    }

    /// `RefCell::replace`: `mem::replace(&mut *self.borrow_mut(), t)`.
    public func replace(_ replacement: Subject, at location: Location) throws(Panic) -> Subject {
        let guarded = try borrowMut(at: location)
        defer { guarded.release() }
        let previous = guarded.place.value
        guarded.place.value = replacement
        return previous
    }

    /// `RefCell::replace_with`: the replacement made of a `&mut` of the value, borrowed for both.
    public func replaceWith(_ replacing: (MutRef<Subject>) throws(Panic) -> Subject, at location: Location) throws(Panic) -> Subject {
        let guarded = try borrowMut(at: location)
        defer { guarded.release() }
        let replacement = try replacing(guarded.place)
        let previous = guarded.place.value
        guarded.place.value = replacement
        return previous
    }

    /// `replace_with` of a value an object of the runtime's, which its `&mut` is.
    public func replaceWithObject(_ replacing: (Subject) throws(Panic) -> Subject, at location: Location) throws(Panic) -> Subject {
        try replaceWith({ (place: MutRef<Subject>) throws(Panic) in try replacing(place.value) }, at: location)
    }

    /// `RefCell::take`: the default made, then the value replaced by it.
    public func take<Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> Subject where Made.Value == Subject {
        try replace(try Made.default(), at: StdLocations.current.library.refCellTake)
    }

    /// `Debug`: a struct of the value, or of `<borrowed>` while it is borrowed mutably.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Subject {
        public typealias Value = RefCell<Subject>

        public static func fmt(_ value: RefCell<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            guard let guarded = value.borrowedShared() else {
                return try Formatter.debugStruct(
                    formatter, Str("RefCell"),
                    [(Str("value"), DynDebug { (formatter: Formatter) throws(Panic) in try formatter.writeStr(Str("<borrowed>")) })])
            }
            defer { guarded.release() }
            let held = guarded.value
            return try Formatter.debugStruct(
                formatter, Str("RefCell"),
                [(Str("value"), DynDebug { (formatter: Formatter) throws(Panic) in try Held.fmt(held, formatter) })])
        }
    }

    /// `Clone`: a cell of a clone of the value, borrowed while it is cloned.
    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Subject {
        public typealias Value = RefCell<Subject>

        public static func clone(_ value: RefCell<Subject>, at location: Location) throws(Panic) -> RefCell<Subject> {
            let guarded = try value.borrow(at: location)
            defer { guarded.release() }
            return RefCell(try Held.clone(guarded.value, at: location))
        }

        public static func cloneFrom(
            _ value: inout RefCell<Subject>, _ source: RefCell<Subject>, at location: Location
        ) throws(Panic) {
            let guarded = try source.borrow(at: location)
            defer { guarded.release() }
            try Held.cloneFrom(&value.value, guarded.value, at: location)
        }
    }

    /// `PartialEq`: the values compared, each borrowed, the left first.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = RefCell<Subject>
        public typealias Other = RefCell<Subject>

        public static func eq(
            _ value: RefCell<Subject>, _ other: RefCell<Subject>, at location: Location
        ) throws(Panic) -> Swift.Bool {
            let left = try value.borrow(at: location)
            defer { left.release() }
            let right = try other.borrow(at: location)
            defer { right.release() }
            return try Held.eq(left.value, right.value, at: location)
        }
    }

    /// `PartialOrd`: both values borrowed for the whole comparison, the left first.
    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = RefCell<Subject>
        public typealias Other = RefCell<Subject>

        static func compared<Result>(
            _ value: RefCell<Subject>, _ other: RefCell<Subject>,
            at location: Location,
            _ compare: (Subject, Subject) throws(Panic) -> Result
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
                (left: Subject, right: Subject) throws(Panic) -> Ordering? in
                try Held.partialCmp(left, right, at: location)
            }
        }

        public static func lt(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: Subject, right: Subject) throws(Panic) -> Swift.Bool in
                try Held.lt(left, right, at: location)
            }
        }

        public static func le(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: Subject, right: Subject) throws(Panic) -> Swift.Bool in
                try Held.le(left, right, at: location)
            }
        }

        public static func gt(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: Subject, right: Subject) throws(Panic) -> Swift.Bool in
                try Held.gt(left, right, at: location)
            }
        }

        public static func ge(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Swift.Bool {
            try compared(value, other, at: location) {
                (left: Subject, right: Subject) throws(Panic) -> Swift.Bool in
                try Held.ge(left, right, at: location)
            }
        }
    }

    /// `Ord`: both values borrowed for `cmp`, the left first.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Subject {
        public typealias Value = RefCell<Subject>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            let left = try value.borrow(at: StdLocations.current.library.partialOrdChainingLessPartialCmp)
            defer { left.release() }
            let right = try other.borrow(at: StdLocations.current.library.partialOrdChainingLessPartialCmp)
            defer { right.release() }
            return try Held.cmp(left.value, right.value)
        }
    }

    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Subject {
        public typealias Value = RefCell<Subject>

        public static func `default`() throws(Panic) -> RefCell<Subject> { RefCell(try Held.default()) }
    }
}

extension RefCell {
    /// `mem::replace` of the cell a `&mut` is, and an assignment through one: neither is borrowed,
    /// so each keeps its own flag.
    public func replace(with other: RefCell<Subject>) -> RefCell<Subject> {
        let old = RefCell(value)
        value = other.value
        return old
    }

    /// `mem::swap` of two cells, neither borrowed.
    public func swap(with other: RefCell<Subject>) {
        if self === other { return }
        Swift.swap(&value, &other.value)
    }
}
