/// Whether a cell written once, or a lazy cell, is a `Cell`, of one thread, or a `Lock`, of any:
/// what differs is what initializing one from within its own closure does. A `Cell` panics; a
/// `Lock` waits for the initialization it is inside of, which never ends.
public enum CellKind {
    case cell
    case lock
}

/// What makes a cell's value: a closure the program shares, or one that owns what it captured,
/// which a cell that never calls it drops.
public struct CellMaker<T> {
    let call: () throws(Panic) -> T
    let owning: Owning<T>?

    public init(_ call: @escaping () throws(Panic) -> T) {
        self.call = call
        owning = nil
    }

    public init(_ owning: Owning<T>) {
        call = { () throws(Panic) in try owning.call() }
        self.owning = owning
    }

    /// Drops it uncalled.
    func drop() throws(Panic) {
        try owning?.drop()
    }
}

/// Waits for the initialization it is inside of, as Rust's `Once` does: it never ends.
func waitForever() -> Swift.Never {
    while true {
        // No other thread finishes the initialization this one is inside of.
    }
}

/// `cell::OnceCell<T>` and `sync::OnceLock<T>`: empty, or the value set the first time one was
/// asked of it. An object, so every reference to one reaches the same value.
public final class OnceCell<T> {
    /// What it holds, where it holds it itself.
    private var stored: T?
    /// Where it reads and writes what it holds otherwise: the cell generic code holds as its own
    /// type of another's, whose value the two share (`Crossed.swift`).
    private let place: MutRef<T?>?
    var slot: T? {
        get { place?.value ?? stored }
        set {
            if let place {
                place.value = newValue
            } else {
                stored = newValue
            }
        }
    }
    let kind: CellKind
    var initializing = false

    public init(kind: CellKind) {
        stored = nil
        place = nil
        self.kind = kind
    }

    /// `From<T>`: a cell that holds `value`.
    public init(_ value: T, kind: CellKind) {
        stored = value
        place = nil
        self.kind = kind
    }

    /// A cell whose value is what `place` reaches.
    init(placed place: MutRef<T?>, kind: CellKind) {
        stored = nil
        self.place = place
        self.kind = kind
    }

    public func get() -> T? { slot }

    /// `get_mut`: the place of its value, where it holds one.
    public func getMut() -> MutRef<T>? {
        guard slot != nil else { return nil }
        return MutRef(get: { self.held() }, set: { self.slot = $0 })
    }

    /// `get_mut` of a value an object of the runtime's, which its `&mut` is.
    public func getMutObject() -> T? { slot }

    /// `set`: the value stored where the cell is empty, and given back where it is not.
    public func set(_ value: T) -> RustResult<(), T> {
        if slot != nil { return .err(value) }
        slot = value
        return .ok(())
    }

    /// The value, made by `maker` where the cell is empty. A `OnceCell` initialized from within
    /// `maker` panics, dropping what `maker` gave; a `OnceLock` waits for itself. Where the cell
    /// holds a value, `maker` is dropped uncalled.
    public func getOrInit(
        _ maker: CellMaker<T>, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> T {
        if let held = slot {
            try maker.drop()
            return held
        }
        if kind == .lock && initializing { waitForever() }
        initializing = true
        defer { initializing = false }
        let value = try maker.call()
        if slot != nil {
            if kind == .lock { waitForever() }
            do throws(Panic) {
                try Panics.raise(
                    Str("reentrant init"), at: StdLocations.current.library.onceCellReentrantInit)
            } catch {
                Panics.unwinding(error) { () throws(Panic) in try dropping?(value) }
                throw error
            }
        }
        slot = value
        return value
    }

    /// `get_mut_or_init`: the place of the value, made where the cell is empty.
    public func getMutOrInit(
        _ maker: CellMaker<T>, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<T> {
        _ = try getOrInit(maker, dropping)
        return MutRef(get: { self.held() }, set: { self.slot = $0 })
    }

    /// `get_mut_or_init` of a value an object of the runtime's.
    public func getMutOrInitObject(
        _ maker: CellMaker<T>, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> T {
        try getOrInit(maker, dropping)
    }

    /// The value, which it holds.
    func held() -> T {
        guard let held = slot else { preconditionFailure("a cell written once read before it was") }
        return held
    }

    public func take() -> T? {
        let held = slot
        slot = nil
        return held
    }

    public func intoInner() -> T? { slot }

    /// The drop: its value, where it holds one.
    public func drop(_ dropping: (T) throws(Panic) -> Void) throws(Panic) {
        if let held = slot { try dropping(held) }
    }

    /// `Clone`: a cell that holds a clone of the value, where it holds one.
    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == T {
        public typealias Value = OnceCell<T>

        public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
            guard let held = value.slot else { return OnceCell(kind: value.kind) }
            let site =
                value.kind == .cell
                ? StdLocations.current.library.onceCellCloneValue
                : StdLocations.current.library.onceLockCloneValue
            return OnceCell(try Held.clone(held, at: site), kind: value.kind)
        }
    }

    /// `impl<T: PartialEq>`: their `get`s compared, as options of references to the values.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness
    where Held.Value == T, Held.Other == T {
        public typealias Value = OnceCell<T>
        public typealias Other = OnceCell<T>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            switch (value.slot, other.slot) {
            case (nil, nil): return true
            case (.some(let left), .some(let right)):
                return try Held.eq(left, right, at: StdLocations.current.library.refEqValue)
            case (nil, .some), (.some, nil): return false
            }
        }
    }

    public enum DefaultCell: DefaultWitness {
        public typealias Value = OnceCell<T>

        public static func `default`() throws(Panic) -> Value { OnceCell(kind: .cell) }
    }

    public enum DefaultLock: DefaultWitness {
        public typealias Value = OnceCell<T>

        public static func `default`() throws(Panic) -> Value { OnceCell(kind: .lock) }
    }

    /// `OnceCell(value)`, or `OnceCell(<uninit>)` where it holds none; a lock's says `OnceLock`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = OnceCell<T>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try unfilled(
                formatter, value.kind == .cell ? "OnceCell" : "OnceLock", value.slot,
                { (held: T, formatter: Formatter) throws(Panic) in try Held.fmt(held, formatter) })
        }
    }
}

/// A cell's tuple, of its value or of `<uninit>`, which is written as it is.
func unfilled<T>(
    _ formatter: Formatter, _ name: StaticString, _ held: T?,
    _ written: @escaping (T, Formatter) throws(Panic) -> FmtResult
) throws(Panic) -> FmtResult {
    let field: DynDebug
    if let held {
        field = DynDebug { (inner: Formatter) throws(Panic) in try written(held, inner) }
    } else {
        field = DynDebug { (inner: Formatter) throws(Panic) in
            try inner.writeStr(Str("<uninit>"))
        }
    }
    return try Formatter.debugTuple(formatter, Str(name), [field])
}

/// `cell::LazyCell<T, F>` and `sync::LazyLock<T, F>`: the closure it has not run, its value, or
/// neither, once the closure it ran panicked or while it runs.
public final class LazyCell<T> {
    enum State {
        case uninit(CellMaker<T>)
        case initialized(T)
        case poisoned
    }

    var state: State
    let kind: CellKind
    var running = false

    public init(_ maker: CellMaker<T>, kind: CellKind) {
        state = .uninit(maker)
        self.kind = kind
    }

    init(state: State, kind: CellKind) {
        self.state = state
        self.kind = kind
    }

    func poisoned() throws(Panic) -> Swift.Never {
        switch kind {
        case .cell:
            try Panics.raise(
                Str("LazyCell instance has previously been poisoned"),
                at: StdLocations.current.library.lazyCellPoisoned)
        case .lock:
            try Panics.raise(
                Str("LazyLock instance has previously been poisoned"),
                at: StdLocations.current.library.lazyLockPoisoned)
        }
    }

    /// `force` and `Deref`: the value, made where it was not, which poisons it while the
    /// closure runs and where the closure panics.
    public func force() throws(Panic) -> T {
        switch state {
        case .initialized(let value): return value
        case .poisoned:
            // A `LazyLock` forced from within its own closure waits for itself.
            if kind == .lock && running { waitForever() }
            try poisoned()
        case .uninit(let maker):
            state = .poisoned
            running = true
            defer { running = false }
            let value = try maker.call()
            state = .initialized(value)
            return value
        }
    }

    /// `force_mut` and `DerefMut`: the place of the value, made where it was not.
    public func forceMut() throws(Panic) -> MutRef<T> {
        _ = try force()
        return MutRef(get: { self.held() }, set: { self.state = .initialized($0) })
    }

    /// `force_mut` of a value an object of the runtime's.
    public func forceMutObject() throws(Panic) -> T { try force() }

    func held() -> T {
        guard case .initialized(let value) = state else {
            preconditionFailure("a lazy cell read before it was made")
        }
        return value
    }

    public func get() -> T? {
        if case .initialized(let value) = state { return value }
        return nil
    }

    public func getMut() -> MutRef<T>? {
        guard case .initialized = state else { return nil }
        return MutRef(get: { self.held() }, set: { self.state = .initialized($0) })
    }

    public func getMutObject() -> T? { get() }

    /// `into_inner`: the value, or the closure it has not run; a poisoned cell panics.
    public func intoInner() throws(Panic) -> RustResult<T, CellMaker<T>> {
        switch state {
        case .initialized(let value): return .ok(value)
        case .uninit(let maker): return .err(maker)
        case .poisoned: try poisoned()
        }
    }

    /// The drop: its value, or the closure it has not run.
    public func drop(_ dropping: ((T) throws(Panic) -> Void)?) throws(Panic) {
        switch state {
        case .initialized(let value): try dropping?(value)
        case .uninit(let maker): try maker.drop()
        case .poisoned: break
        }
    }

    /// `impl<T: Default> Default`: made by `T::default`.
    public enum DefaultCell<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = LazyCell<T>

        public static func `default`() throws(Panic) -> Value {
            LazyCell(CellMaker { () throws(Panic) in try Held.default() }, kind: .cell)
        }
    }

    public enum DefaultLock<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = LazyCell<T>

        public static func `default`() throws(Panic) -> Value {
            LazyCell(CellMaker { () throws(Panic) in try Held.default() }, kind: .lock)
        }
    }

    /// `LazyCell(value)`, or `LazyCell(<uninit>)` where it holds none.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = LazyCell<T>

        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try unfilled(
                formatter, value.kind == .cell ? "LazyCell" : "LazyLock", value.get(),
                { (held: T, formatter: Formatter) throws(Panic) in try Held.fmt(held, formatter) })
        }
    }
}

extension OnceCell {
    /// `mem::replace` of the cell a `&mut` is, and an assignment through one: it holds what
    /// `other` holds, and what it held is a cell of its own.
    public func replace(with other: OnceCell<T>) -> OnceCell<T> {
        let old = OnceCell(kind: kind)
        old.slot = slot
        slot = other.slot
        return old
    }

    /// `mem::swap` of two cells.
    public func swap(with other: OnceCell<T>) {
        if self === other { return }
        Swift.swap(&slot, &other.slot)
    }
}

extension LazyCell {
    /// `mem::replace` of the cell a `&mut` is, and an assignment through one.
    public func replace(with other: LazyCell<T>) -> LazyCell<T> {
        let old = LazyCell(state: state, kind: kind)
        state = other.state
        return old
    }

    /// `mem::swap` of two cells.
    public func swap(with other: LazyCell<T>) {
        if self === other { return }
        Swift.swap(&state, &other.state)
    }
}

extension LazyCell {
    /// `Deref` of a lazy cell or lock: its value, made where it was not.
    public enum Deref: DerefWitness {
        public typealias Value = LazyCell<T>
        public typealias Target = T

        public static func deref(_ value: LazyCell<T>) throws(Panic) -> T { try value.force() }
    }

    /// `DerefMut` of a lazy cell or lock whose value Swift holds in a place: the place of it.
    public enum DerefMut: DerefMutWitness {
        public typealias Value = LazyCell<T>
        public typealias Lent = MutRef<T>
        public typealias Bound0 = Deref

        public static func derefMut(_ value: MutRef<LazyCell<T>>) throws(Panic) -> MutRef<T> {
            try value.value.forceMut()
        }
    }

    /// `DerefMut` of a lazy cell or lock whose value is an object: the object.
    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = LazyCell<T>
        public typealias Lent = T
        public typealias Bound0 = Deref

        public static func derefMut(_ value: MutRef<LazyCell<T>>) throws(Panic) -> T {
            try value.value.forceMutObject()
        }
    }
}
