import Synchronization

/// `sync::atomic::Atomic<T>`, of a `bool` or an integer: an object over the `Synchronization`
/// module's `Atomic`, which cannot be copied, so Rust's shared `&Atomic<T>` is the object. Each
/// read-modify-write Rust's library has an instruction for is a compare-exchange loop here, which
/// gives what the instruction gives, as one atomic step.
public final class RustAtomic<T: RustAtomicValue>: Sendable {
    let atomic: Atomic<T>

    /// `Atomic::new`.
    public init(_ value: T) {
        atomic = Atomic(value)
    }

    /// `Atomic::load`.
    public func load(_ ordering: AtomicOrdering) throws(Panic) -> T {
        try ordering.checkLoad()
        return T.atomicLoad(self, ordering)
    }

    /// `Atomic::store`.
    public func store(_ value: T, _ ordering: AtomicOrdering) throws(Panic) {
        try ordering.checkStore()
        T.atomicStore(self, value, ordering)
    }

    /// `Atomic::swap`: the value it held.
    public func swap(_ value: T, _ ordering: AtomicOrdering) -> T {
        T.atomicSwap(self, value, ordering)
    }

    /// `Atomic::compare_exchange`: `Ok` of the value it held where that was `current` and is now
    /// `new`, and `Err` of the value it holds otherwise.
    public func compareExchange(_ current: T, _ new: T, _ success: AtomicOrdering, _ failure: AtomicOrdering)
        throws(Panic) -> RustResult<T, T>
    {
        try failure.checkFailure()
        return exchanged(current, new, success, failure)
    }

    /// `Atomic::compare_exchange_weak`, which Rust's never lets fail where the value is `current`
    /// on Apple's processors, whose exchange is one instruction: the strong one.
    public func compareExchangeWeak(_ current: T, _ new: T, _ success: AtomicOrdering, _ failure: AtomicOrdering)
        throws(Panic) -> RustResult<T, T>
    {
        try failure.checkWeakFailure()
        return exchanged(current, new, success, failure)
    }

    private func exchanged(_ current: T, _ new: T, _ success: AtomicOrdering, _ failure: AtomicOrdering)
        -> RustResult<T, T>
    {
        let exchange = T.atomicCompareExchange(self, current, new, success.joined(failure))
        return exchange.exchanged ? .ok(exchange.original) : .err(exchange.original)
    }

    /// `Atomic::fetch_update`, which is `try_update`.
    public func fetchUpdate(
        _ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (T) throws(Panic) -> T?
    ) throws(Panic) -> RustResult<T, T> {
        try tryUpdate(setOrder, fetchOrder, change)
    }

    /// `Atomic::try_update`: `change` asked of the value until it gives none, or a compare-exchange
    /// of what it gives holds.
    public func tryUpdate(
        _ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (T) throws(Panic) -> T?
    ) throws(Panic) -> RustResult<T, T> {
        var previous = try load(fetchOrder)
        while let next = try change(previous) {
            switch try compareExchangeWeak(previous, next, setOrder, fetchOrder) {
            case .ok(let exchanged): return .ok(exchanged)
            case .err(let current): previous = current
            }
        }
        return .err(previous)
    }

    /// `Atomic::update`: `change` asked of the value until a compare-exchange of what it gives
    /// holds; the value it replaced.
    public func update(_ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (T) throws(Panic) -> T)
        throws(Panic) -> T
    {
        var previous = try load(fetchOrder)
        while true {
            let next = try change(previous)
            switch try compareExchangeWeak(previous, next, setOrder, fetchOrder) {
            case .ok(let exchanged): return exchanged
            case .err(let current): previous = current
            }
        }
    }

    /// The value it held before `change` of it was stored, ordered by `ordering`.
    func modified(_ ordering: AtomicOrdering, _ change: (T) -> T) -> T {
        var current = T.atomicLoad(self, .Relaxed)
        while true {
            let exchange = T.atomicCompareExchange(self, current, change(current), ordering)
            if exchange.exchanged { return exchange.original }
            current = exchange.original
        }
    }

    /// `Atomic::get_mut`: the value itself, which nothing else reaches while it is borrowed.
    public func getMut() -> MutRef<T> {
        MutRef(
            get: { T.atomicLoad(self, .Relaxed) },
            set: { (value: T) in T.atomicStore(self, value, .Relaxed) })
    }

    /// `Atomic::into_inner`.
    public func intoInner() -> T {
        T.atomicLoad(self, .Relaxed)
    }

    /// The `Debug` of the value it holds, loaded `Relaxed`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == T {
        public typealias Value = RustAtomic<T>

        public static func fmt(_ value: RustAtomic<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(T.atomicLoad(value, .Relaxed), formatter)
        }
    }

    /// An atomic of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == T {
        public typealias Value = RustAtomic<T>

        public static func `default`() throws(Panic) -> RustAtomic<T> { RustAtomic(try Held.default()) }
    }
}

/// The read-modify-writes of an atomic integer, each giving the value it replaced; arithmetic
/// wraps.
extension RustAtomic where T: FixedWidthInteger {
    public func fetchAdd(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in held &+ value }
    }

    public func fetchSub(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in held &- value }
    }

    public func fetchAnd(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in held & value }
    }

    public func fetchNand(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in ~(held & value) }
    }

    public func fetchOr(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in held | value }
    }

    public func fetchXor(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in held ^ value }
    }

    public func fetchMax(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in Swift.max(held, value) }
    }

    public func fetchMin(_ value: T, _ ordering: AtomicOrdering) -> T {
        modified(ordering) { (held: T) in Swift.min(held, value) }
    }
}

/// The read-modify-writes of an atomic `bool`, each giving the value it replaced.
extension RustAtomic where T == Swift.Bool {
    public func fetchAnd(_ value: Swift.Bool, _ ordering: AtomicOrdering) -> Swift.Bool {
        modified(ordering) { (held: Swift.Bool) in held && value }
    }

    public func fetchNand(_ value: Swift.Bool, _ ordering: AtomicOrdering) -> Swift.Bool {
        modified(ordering) { (held: Swift.Bool) in !(held && value) }
    }

    public func fetchOr(_ value: Swift.Bool, _ ordering: AtomicOrdering) -> Swift.Bool {
        modified(ordering) { (held: Swift.Bool) in held || value }
    }

    public func fetchXor(_ value: Swift.Bool, _ ordering: AtomicOrdering) -> Swift.Bool {
        modified(ordering) { (held: Swift.Bool) in held != value }
    }

    public func fetchNot(_ ordering: AtomicOrdering) -> Swift.Bool {
        modified(ordering) { (held: Swift.Bool) in !held }
    }
}

extension RustAtomic {
    /// `mem::replace` of the atomic a `&mut` is, and an assignment through one: nothing else
    /// reaches either while it is borrowed.
    public func replace(with other: RustAtomic<T>) -> RustAtomic<T> {
        let old = RustAtomic(T.atomicLoad(self, .Relaxed))
        T.atomicStore(self, T.atomicLoad(other, .Relaxed), .Relaxed)
        return old
    }

    /// `mem::swap` of two atomics.
    public func swap(with other: RustAtomic<T>) {
        let held = T.atomicLoad(self, .Relaxed)
        T.atomicStore(self, T.atomicLoad(other, .Relaxed), .Relaxed)
        T.atomicStore(other, held, .Relaxed)
    }
}
