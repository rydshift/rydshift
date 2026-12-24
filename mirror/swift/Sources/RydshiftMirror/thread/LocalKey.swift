/// One thread's value of a `thread_local!`: alive, or destroyed once its destructor has begun,
/// after which the key gives that thread no value.
final class LocalSlot<Value> {
    enum State {
        case alive(Value)
        case destroyed
    }

    var state: State

    init(_ value: Value) {
        state = .alive(value)
    }

    init(state: State) {
        self.state = state
    }

    /// The value, while it is alive.
    var value: Value? {
        guard case .alive(let held) = state else { return nil }
        return held
    }

    /// Rust's `destroy`: the slot is destroyed before its value is dropped, so the value's
    /// destructor cannot reach it.
    func destroy(_ drop: (Value) throws(Panic) -> Void) throws(Panic) {
        guard case .alive(let held) = state else { return }
        state = .destroyed
        try drop(held)
    }
}

/// `thread::LocalKey<Value>`: a `thread_local!`, each thread's value made by `initializer` the
/// first time the thread reads it. A value with glue is dropped as its thread exits, the main
/// thread's as the process ends, the last made first, and the key gives that thread no value
/// from then on; one without glue is never dropped, so its key is never destroyed, as Rust's.
public final class LocalKey<Value>: @unchecked Sendable {
    // Shared across threads safely: the initializer and the glue are only called, and each
    // thread reads and writes only the values it holds itself.
    let initializer: () throws(Panic) -> Value
    /// The glue of the value, where it has any.
    let drop: ((Value) throws(Panic) -> Void)?
    /// When a thread has its value: as it first reads it, or, for a `const { .. }` one, from the
    /// start, so that a `set` replaces it rather than stands in for it.
    let made: Made
    /// The key this one is a view of, whose every thread's value it reads and writes, made
    /// another side's (`LocalKeyPlaced.swift`).
    var viewing: LocalViewing<Value>? = nil

    /// When a thread has the value of a key.
    enum Made {
        case lazily
        case constantly
    }

    public init(_ initializer: @escaping () throws(Panic) -> Value) {
        self.initializer = initializer
        drop = nil
        made = .lazily
    }

    /// A key of a value with glue, which `drop` runs.
    public init(
        _ initializer: @escaping () throws(Panic) -> Value,
        drop: @escaping (Value) throws(Panic) -> Void
    ) {
        self.initializer = initializer
        self.drop = drop
        made = .lazily
    }

    /// A key of a `const { .. }` value with glue, which `drop` runs.
    public init(
        constant initializer: @escaping () throws(Panic) -> Value,
        drop: @escaping (Value) throws(Panic) -> Void
    ) {
        self.initializer = initializer
        self.drop = drop
        made = .constantly
    }

    /// The calling thread's slot for a `set`: a `const { .. }` value is the thread's before it is
    /// first read, so it is made for the `set` to replace.
    private func settingSlot() throws(Panic) -> LocalSlot<Value>? {
        if made == .constantly, slot == nil {
            _ = try accessed()
        }
        return slot
    }

    /// The calling thread's slot, where it has one.
    var slot: LocalSlot<Value>? {
        if let viewing { return viewing.slot() }
        return ThreadState.current.locals[ObjectIdentifier(self)] as? LocalSlot<Value>
    }

    /// Makes `value` the calling thread's, which has none yet: one with glue is dropped as the
    /// thread exits, as Rust registers its destructor where it first makes it.
    func store(_ value: Value) {
        if let viewing { return viewing.store(value) }
        let state = ThreadState.current
        let made = LocalSlot(value)
        state.locals[ObjectIdentifier(self)] = made
        guard let drop else { return }
        state.register { () throws(Panic) in try made.destroy(drop) }
    }

    /// The calling thread's value, made the first time it is read, or nil once it is destroyed.
    /// An initializer that reads the key itself makes a value the outer one then replaces and
    /// drops, as Rust's lazy storage does.
    func accessed() throws(Panic) -> Value? {
        if let viewing { return try viewing.accessed() }
        if let slot { return slot.value }
        let made = try initializer()
        guard let slot else {
            store(made)
            return made
        }
        switch slot.state {
        case .alive(let replaced):
            slot.state = .alive(made)
            try drop?(replaced)
        case .destroyed:
            fatalError("rydshift: a `thread_local!` made again once its thread destroyed it")
        }
        return made
    }

    /// The calling thread's value, as `with` reaches it.
    func value() throws(Panic) -> Value {
        guard let reached = try accessed() else { try AccessError.raised() }
        return reached
    }

    /// The calling thread's value, as `with` reaches it for a closure that owns `handed`, a value
    /// of the key's type: Rust drops the closure as the initializer's panic unwinds, and before
    /// it panics where the key is destroyed.
    private func value(holding handed: Value) throws(Panic) -> Value {
        let reached: Value?
        do throws(Panic) {
            reached = try accessed()
        } catch let panic {
            dropping(handed, panic)
            throw panic
        }
        guard let reached else {
            try drop?(handed)
            try AccessError.raised()
        }
        return reached
    }

    /// Drops `handed` as `panic` unwinds, where the key's value has glue.
    private func dropping(_ handed: Value, _ panic: Panic) {
        guard let drop else { return }
        Panics.unwinding(panic) { () throws(Panic) in try drop(handed) }
    }

    /// The panic of `set` on a destroyed key, which drops the value it made as the panic unwinds.
    private func refused(_ made: Value) throws(Panic) -> Never {
        do throws(Panic) {
            try AccessError.raised()
        } catch let panic {
            dropping(made, panic)
            throw panic
        }
    }

    /// `LocalKey::with`.
    @discardableResult
    public func with<Result>(_ body: (Value) throws(Panic) -> Result) throws(Panic) -> Result {
        try body(try value())
    }

    /// `with` of a closure that owns a value with glue, which it drops once it returns.
    @discardableResult
    public func with<Result>(_ body: Owning<Value, Result>) throws(Panic) -> Result {
        switch try tryWith(body) {
        case .ok(let result):
            return result
        case .err:
            try AccessError.raised()
        }
    }

    /// `try_with`: `Err`, with `body` never called, once the key is destroyed.
    public func tryWith<Result>(_ body: (Value) throws(Panic) -> Result) throws(Panic)
        -> RustResult<Result, AccessError>
    {
        guard let reached = try accessed() else { return .err(AccessError()) }
        return .ok(try body(reached))
    }

    /// `try_with` of a closure that owns a value with glue: dropped once it returns, uncalled
    /// where the key is destroyed, and as the initializer's panic unwinds.
    public func tryWith<Result>(_ body: Owning<Value, Result>) throws(Panic)
        -> RustResult<Result, AccessError>
    {
        let reached: Value?
        do throws(Panic) {
            reached = try accessed()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try body.drop() }
            throw panic
        }
        guard let reached else {
            try body.drop()
            return .err(AccessError())
        }
        return .ok(
            try Panics.withCleanup(
                { () throws(Panic) -> Result in try body.call(reached) },
                { () throws(Panic) in try body.drop() }))
    }
}

/// `thread::AccessError`: a key read as its thread destroys its values.
public struct AccessError: Sendable, Equatable {
    /// Rust's `panic_access_error`: `with` of a key its thread has destroyed.
    static func raised() throws(Panic) -> Never {
        try Panics.raise(
            bytes: Array(
                "cannot access a Thread Local Storage value during or after destruction: AccessError".utf8),
            at: StdLocations.current.library.threadLocalAccess)
    }

    /// `AccessError`, as a struct's builder with no fields writes it.
    public enum Debug: DebugWitness {
        public typealias Value = AccessError

        public static func fmt(_ value: AccessError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("AccessError"))
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = AccessError

        public static func fmt(_ value: AccessError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Str("already destroyed"))
        }
    }

    /// Derived, of a value with no fields.
    public typealias Clone = Copied<AccessError>
    public typealias Copy = Copied<AccessError>
    public typealias PartialEq = Primitive<AccessError>
}

// What a key of a `Cell` gives and takes, as Rust's `LocalKey<Cell<T>>` does.
extension LocalKey {
    /// `set`: the value the thread's cell holds, which is made of it without the initializer
    /// running where the thread has none yet, and the value it held dropped once replaced.
    public func set<Held>(_ replacement: Held) throws(Panic) where Value == Cell<Held> {
        guard let slot = try settingSlot() else { return store(Cell(replacement)) }
        guard let cell = slot.value else { try refused(Cell(replacement)) }
        let replaced = cell.replace(replacement)
        try drop?(Cell(replaced))
    }

    public func get<Held>() throws(Panic) -> Held where Value == Cell<Held> {
        try value().get()
    }

    public func take<Held, Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> Held
    where Value == Cell<Held>, Made.Value == Held {
        try value().take(making)
    }

    public func replace<Held>(_ replacement: Held) throws(Panic) -> Held where Value == Cell<Held> {
        try value(holding: Cell(replacement)).replace(replacement)
    }

    /// `update`: what `change` makes of the value, held in its place.
    public func update<Held>(_ change: (Held) throws(Panic) -> Held) throws(Panic)
    where Value == Cell<Held> {
        let cell = try value()
        cell.set(try change(cell.get()))
    }
}

// What a key of a `RefCell` gives and takes, as Rust's `LocalKey<RefCell<T>>` does, each borrow
// given back however the closure ends.
extension LocalKey {
    /// `set`, as `*cell.borrow_mut() = value`: the value is dropped where the borrow panics, and
    /// the value held is dropped in its place, which takes the new one however that drop ends.
    public func set<Held>(_ replacement: Held) throws(Panic) where Value == RefCell<Held> {
        guard let slot = try settingSlot() else { return store(RefCell(replacement)) }
        guard let cell = slot.value else { try refused(RefCell(replacement)) }
        let borrowed: RefMut<Held>
        do throws(Panic) {
            borrowed = try cell.borrowMut(at: StdLocations.current.library.refCellThreadLocal)
        } catch let panic {
            dropping(RefCell(replacement), panic)
            throw panic
        }
        try Panics.withCleanup(
            { () throws(Panic) -> Void in
                if let drop { try drop(RefCell(borrowed.place.value)) }
            },
            { () throws(Panic) in
                borrowed.place.value = replacement
                borrowed.drop()
            })
    }

    public func take<Held, Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> Held
    where Value == RefCell<Held>, Made.Value == Held {
        try value().take(making)
    }

    /// `replace`: the value is dropped where the borrow panics, before it is moved in.
    public func replace<Held>(_ replacement: Held) throws(Panic) -> Held where Value == RefCell<Held> {
        let cell = try value(holding: RefCell(replacement))
        do throws(Panic) {
            return try cell.replace(replacement, at: StdLocations.current.library.refCellThreadLocal)
        } catch let panic {
            dropping(RefCell(replacement), panic)
            throw panic
        }
    }

    /// `with_borrow`: `body` handed a shared borrow of the value.
    public func withBorrow<Held, Result>(_ body: (Held) throws(Panic) -> Result) throws(Panic) -> Result
    where Value == RefCell<Held> {
        let borrowed = try value().borrow(at: StdLocations.current.library.refCellThreadLocal)
        return try Panics.withCleanup(
            { () throws(Panic) -> Result in try body(borrowed.value) },
            { () throws(Panic) in borrowed.drop() })
    }

    /// `with_borrow_mut`: `body` handed the place of the value.
    public func withBorrowMut<Held, Result>(_ body: (MutRef<Held>) throws(Panic) -> Result) throws(Panic)
        -> Result where Value == RefCell<Held>
    {
        let borrowed = try value().borrowMut(at: StdLocations.current.library.refCellThreadLocal)
        return try Panics.withCleanup(
            { () throws(Panic) -> Result in try body(borrowed.place) },
            { () throws(Panic) in borrowed.drop() })
    }

    /// `with_borrow_mut` of a value that is an object of the runtime's, which is its own `&mut`.
    public func withBorrowMutObject<Held, Result>(_ body: (Held) throws(Panic) -> Result) throws(Panic)
        -> Result where Value == RefCell<Held>
    {
        let borrowed = try value().borrowMut(at: StdLocations.current.library.refCellThreadLocal)
        return try Panics.withCleanup(
            { () throws(Panic) -> Result in try body(borrowed.value) },
            { () throws(Panic) in borrowed.drop() })
    }
}
