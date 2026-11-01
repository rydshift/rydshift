/// One thread's value of a `thread_local!`.
final class LocalSlot<Value> {
    var value: Value

    init(_ value: Value) {
        self.value = value
    }
}

/// `thread::LocalKey<Value>`: a `thread_local!`, each thread's value made by `initializer` the
/// first time the thread reads it. Each thread's values go with the thread.
public final class LocalKey<Value>: @unchecked Sendable {
    // Shared across threads safely: the initializer is only called, and each thread reads and
    // writes only the values it holds itself.
    let initializer: () throws(Panic) -> Value

    public init(_ initializer: @escaping () throws(Panic) -> Value) {
        self.initializer = initializer
    }

    /// The calling thread's slot, where it has one.
    private var slot: LocalSlot<Value>? {
        ThreadState.current.locals[ObjectIdentifier(self)] as? LocalSlot<Value>
    }

    /// Makes `value` the calling thread's.
    private func store(_ value: Value) {
        ThreadState.current.locals[ObjectIdentifier(self)] = LocalSlot(value)
    }

    /// The calling thread's value, made the first time it is read. An initializer that reads
    /// the key itself makes a value the outer one then replaces, as Rust's lazy storage does.
    func value() throws(Panic) -> Value {
        if let slot { return slot.value }
        let made = try initializer()
        store(made)
        return made
    }

    /// `LocalKey::with`.
    @discardableResult
    public func with<Result>(_ body: (Value) throws(Panic) -> Result) throws(Panic) -> Result {
        try body(try value())
    }

    /// `with` of a closure that owns a value with glue, which it drops once it returns.
    @discardableResult
    public func with<Result>(_ body: Owning<Value, Result>) throws(Panic) -> Result {
        let held = try value()
        return try Panics.withCleanup(
            { () throws(Panic) -> Result in try body.call(held) },
            { () throws(Panic) in try body.drop() })
    }

    /// `try_with`: `Err` only for a key read as its thread destroys its values, which a key of a
    /// value with no destructor, the only one translated, never is.
    public func tryWith<Result>(_ body: (Value) throws(Panic) -> Result) throws(Panic)
        -> RustResult<Result, AccessError>
    {
        .ok(try with(body))
    }

    public func tryWith<Result>(_ body: Owning<Value, Result>) throws(Panic)
        -> RustResult<Result, AccessError>
    {
        .ok(try with(body))
    }
}

/// `thread::AccessError`: a key read as its thread destroys its values.
public struct AccessError: Sendable {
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
}

// What a key of a `Cell` gives and takes, as Rust's `LocalKey<Cell<T>>` does.
extension LocalKey {
    /// `set`: the value the thread's cell holds, which is made of it without the initializer
    /// running where the thread has none yet.
    public func set<Held>(_ replacement: Held) throws(Panic) where Value == Cell<Held> {
        guard let slot else { return store(Cell(replacement)) }
        slot.value.set(replacement)
    }

    public func get<Held>() throws(Panic) -> Held where Value == Cell<Held> {
        try value().get()
    }

    public func take<Held, Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> Held
    where Value == Cell<Held>, Made.Value == Held {
        try value().take(making)
    }

    public func replace<Held>(_ replacement: Held) throws(Panic) -> Held where Value == Cell<Held> {
        try value().replace(replacement)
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
    public func set<Held>(_ replacement: Held) throws(Panic) where Value == RefCell<Held> {
        guard let slot else { return store(RefCell(replacement)) }
        let borrowed = try slot.value.borrowMut()
        borrowed.place.value = replacement
        borrowed.drop()
    }

    public func take<Held, Made: DefaultWitness>(_ making: Made.Type) throws(Panic) -> Held
    where Value == RefCell<Held>, Made.Value == Held {
        try value().take(making)
    }

    public func replace<Held>(_ replacement: Held) throws(Panic) -> Held where Value == RefCell<Held> {
        try value().replace(replacement)
    }

    /// `with_borrow`: `body` handed a shared borrow of the value.
    public func withBorrow<Held, Result>(_ body: (Held) throws(Panic) -> Result) throws(Panic) -> Result
    where Value == RefCell<Held> {
        let borrowed = try value().borrow()
        return try Panics.withCleanup(
            { () throws(Panic) -> Result in try body(borrowed.value) },
            { () throws(Panic) in borrowed.drop() })
    }

    /// `with_borrow_mut`: `body` handed the place of the value.
    public func withBorrowMut<Held, Result>(_ body: (MutRef<Held>) throws(Panic) -> Result) throws(Panic)
        -> Result where Value == RefCell<Held>
    {
        let borrowed = try value().borrowMut()
        return try Panics.withCleanup(
            { () throws(Panic) -> Result in try body(borrowed.place) },
            { () throws(Panic) in borrowed.drop() })
    }

    /// `with_borrow_mut` of a value that is an object of the runtime's, which is its own `&mut`.
    public func withBorrowMutObject<Held, Result>(_ body: (Held) throws(Panic) -> Result) throws(Panic)
        -> Result where Value == RefCell<Held>
    {
        let borrowed = try value().borrowMut()
        return try Panics.withCleanup(
            { () throws(Panic) -> Result in try body(borrowed.value) },
            { () throws(Panic) in borrowed.drop() })
    }
}
