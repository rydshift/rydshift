/// `sync::atomic::AtomicPtr<T>`: a raw pointer, which is what a `&mut T` is or `nil`, held under a
/// lock, so each of Rust's operations on it is one atomic step. A pointer to a value Swift holds
/// by value has no address to compare, so only one of a kind with addresses exchanges.
public final class RustAtomicPointer<Kind: PointerKind>: @unchecked Sendable {
    public typealias Pointer = Kind.Pointer

    let monitor = Monitor()
    // Read and written only under `monitor`.
    var pointer: Pointer?

    /// `AtomicPtr::new`.
    public init(_ value: Pointer?) {
        pointer = value
    }

    func withLock<Result>(_ body: (inout Pointer?) -> Result) -> Result {
        monitor.locked { body(&pointer) }
    }

    /// `AtomicPtr::load`.
    public func load(_ ordering: AtomicOrdering) throws(Panic) -> Pointer? {
        try ordering.checkLoad()
        return withLock { $0 }
    }

    /// `AtomicPtr::store`.
    public func store(_ value: Pointer?, _ ordering: AtomicOrdering) throws(Panic) {
        try ordering.checkStore()
        withLock { $0 = value }
    }

    /// `AtomicPtr::swap`: the pointer it held.
    public func swap(_ value: Pointer?, _ ordering: AtomicOrdering) -> Pointer? {
        withLock { current in
            let previous = current
            current = value
            return previous
        }
    }

    /// `AtomicPtr::get_mut`: the pointer itself, which nothing else reaches while it is borrowed.
    public func getMut() -> MutRef<Pointer?> {
        MutRef(
            get: { self.withLock { $0 } },
            set: { (value: Pointer?) in self.withLock { $0 = value } })
    }

    /// `AtomicPtr::into_inner`.
    public func intoInner() -> Pointer? {
        withLock { $0 }
    }

    /// `AtomicPtr::default`: a null pointer.
    public enum Default: DefaultWitness {
        public typealias Value = RustAtomicPointer<Kind>

        public static func `default`() throws(Panic) -> RustAtomicPointer<Kind> {
            RustAtomicPointer(nil)
        }
    }

    /// The `Debug` of the pointer it holds, loaded `Relaxed`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Pointer? {
        public typealias Value = RustAtomicPointer<Kind>

        public static func fmt(_ value: RustAtomicPointer<Kind>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.intoInner(), formatter)
        }
    }
}

extension RustAtomicPointer where Kind: AddressedPointer {
    /// `AtomicPtr::compare_exchange`: `Ok` of the pointer it held where that was `current` and is
    /// now `new`, and `Err` of the pointer it holds otherwise.
    public func compareExchange(
        _ current: Pointer?, _ new: Pointer?, _ success: AtomicOrdering, _ failure: AtomicOrdering
    ) throws(Panic) -> RustResult<Pointer?, Pointer?> {
        try failure.checkFailure()
        return exchanged(current, new)
    }

    /// `AtomicPtr::compare_exchange_weak`, which never fails where the pointer is `current` on
    /// Apple's processors, whose exchange is one instruction: the strong one.
    public func compareExchangeWeak(
        _ current: Pointer?, _ new: Pointer?, _ success: AtomicOrdering, _ failure: AtomicOrdering
    ) throws(Panic) -> RustResult<Pointer?, Pointer?> {
        try failure.checkWeakFailure()
        return exchanged(current, new)
    }

    private func exchanged(_ current: Pointer?, _ new: Pointer?) -> RustResult<Pointer?, Pointer?> {
        withLock { holding in
            let original = holding
            guard Kind.same(original, current) else { return .err(original) }
            holding = new
            return .ok(original)
        }
    }

    /// `AtomicPtr::fetch_update`, which is `try_update`.
    public func fetchUpdate(
        _ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (Pointer?) throws(Panic) -> Pointer??
    ) throws(Panic) -> RustResult<Pointer?, Pointer?> {
        try tryUpdate(setOrder, fetchOrder, change)
    }

    /// `AtomicPtr::try_update`: `change` asked of the pointer until it gives none, or a
    /// compare-exchange of what it gives holds.
    public func tryUpdate(
        _ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (Pointer?) throws(Panic) -> Pointer??
    ) throws(Panic) -> RustResult<Pointer?, Pointer?> {
        var previous = try load(fetchOrder)
        while case .some(let next) = try change(previous) {
            switch try compareExchangeWeak(previous, next, setOrder, fetchOrder) {
            case .ok(let exchanged): return .ok(exchanged)
            case .err(let current): previous = current
            }
        }
        return .err(previous)
    }

    /// `AtomicPtr::update`: `change` asked of the pointer until a compare-exchange of what it
    /// gives holds; the pointer it replaced.
    public func update(
        _ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (Pointer?) throws(Panic) -> Pointer?
    ) throws(Panic) -> Pointer? {
        var previous = try load(fetchOrder)
        while true {
            let next = try change(previous)
            switch try compareExchangeWeak(previous, next, setOrder, fetchOrder) {
            case .ok(let exchanged): return exchanged
            case .err(let current): previous = current
            }
        }
    }
}
