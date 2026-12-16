import Synchronization

/// `sync::atomic::Atomic<T>`, of a `bool` or an integer: an object over the `Synchronization`
/// module's `Atomic`, which cannot be copied, so Rust's shared `&Atomic<T>` is the object. Each
/// read-modify-write Rust's library has an instruction for is a compare-exchange loop here, which
/// gives what the instruction gives, as one atomic step.
public final class RustAtomic<Element: RustAtomicValue>: Sendable {
    let atomic: Atomic<Element>
    /// The island its value is in while it is lent to one (`IslandSyncCells.swift`).
    let linking = IslandLinking<LinkedAtomic<Element>>()

    /// `Atomic::new`.
    public init(_ value: Element) {
        atomic = Atomic(value)
    }

    /// The value, from the island it is in where it is lent to one.
    func loaded(_ ordering: AtomicOrdering) -> Element {
        if let link = linking.current, let held = link.load() { return held }
        return Element.atomicLoad(self, ordering)
    }

    func stored(_ value: Element, _ ordering: AtomicOrdering) {
        if let link = linking.current, link.store(value) { return }
        Element.atomicStore(self, value, ordering)
    }

    func swapped(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        if linking.current != nil { return modified(ordering) { _ in value } }
        return Element.atomicSwap(self, value, ordering)
    }

    func compareExchanged(_ current: Element, _ new: Element, _ ordering: AtomicOrdering)
        -> (exchanged: Swift.Bool, original: Element)
    {
        if let link = linking.current, let exchange = link.exchange(current, new) { return exchange }
        return Element.atomicCompareExchange(self, current, new, ordering)
    }

    /// `Atomic::load`.
    public func load(_ ordering: AtomicOrdering) throws(Panic) -> Element {
        try ordering.checkLoad()
        return loaded(ordering)
    }

    /// `Atomic::store`.
    public func store(_ value: Element, _ ordering: AtomicOrdering) throws(Panic) {
        try ordering.checkStore()
        stored(value, ordering)
    }

    /// `Atomic::swap`: the value it held.
    public func swap(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        swapped(value, ordering)
    }

    /// `Atomic::compare_exchange`: `Ok` of the value it held where that was `current` and is now
    /// `new`, and `Err` of the value it holds otherwise.
    public func compareExchange(_ current: Element, _ new: Element, _ success: AtomicOrdering, _ failure: AtomicOrdering)
        throws(Panic) -> RustResult<Element, Element>
    {
        try failure.checkFailure()
        return exchanged(current, new, success, failure)
    }

    /// `Atomic::compare_exchange_weak`, which Rust's never lets fail where the value is `current`
    /// on Apple's processors, whose exchange is one instruction: the strong one.
    public func compareExchangeWeak(_ current: Element, _ new: Element, _ success: AtomicOrdering, _ failure: AtomicOrdering)
        throws(Panic) -> RustResult<Element, Element>
    {
        try failure.checkWeakFailure()
        return exchanged(current, new, success, failure)
    }

    private func exchanged(_ current: Element, _ new: Element, _ success: AtomicOrdering, _ failure: AtomicOrdering)
        -> RustResult<Element, Element>
    {
        let exchange = compareExchanged(current, new, success.joined(failure))
        return exchange.exchanged ? .ok(exchange.original) : .err(exchange.original)
    }

    /// `Atomic::fetch_update`, which is `try_update`.
    public func fetchUpdate(
        _ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (Element) throws(Panic) -> Element?
    ) throws(Panic) -> RustResult<Element, Element> {
        try tryUpdate(setOrder, fetchOrder, change)
    }

    /// `Atomic::try_update`: `change` asked of the value until it gives none, or a compare-exchange
    /// of what it gives holds.
    public func tryUpdate(
        _ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (Element) throws(Panic) -> Element?
    ) throws(Panic) -> RustResult<Element, Element> {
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
    public func update(_ setOrder: AtomicOrdering, _ fetchOrder: AtomicOrdering, _ change: (Element) throws(Panic) -> Element)
        throws(Panic) -> Element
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
    func modified(_ ordering: AtomicOrdering, _ change: (Element) -> Element) -> Element {
        var current = loaded(.Relaxed)
        while true {
            let exchange = compareExchanged(current, change(current), ordering)
            if exchange.exchanged { return exchange.original }
            current = exchange.original
        }
    }

    /// `Atomic::get_mut`: the value itself, which nothing else reaches while it is borrowed.
    public func getMut() -> MutRef<Element> {
        MutRef(
            get: { self.loaded(.Relaxed) },
            set: { (value: Element) in self.stored(value, .Relaxed) })
    }

    /// `Atomic::into_inner`.
    public func intoInner() -> Element {
        loaded(.Relaxed)
    }

    /// The `Debug` of the value it holds, loaded `Relaxed`.
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Element {
        public typealias Value = RustAtomic<Element>

        public static func fmt(_ value: RustAtomic<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.loaded(.Relaxed), formatter)
        }
    }

    /// An atomic of its value's default.
    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Element {
        public typealias Value = RustAtomic<Element>

        public static func `default`() throws(Panic) -> RustAtomic<Element> { RustAtomic(try Held.default()) }
    }
}

/// The read-modify-writes of an atomic integer, each giving the value it replaced; arithmetic
/// wraps.
extension RustAtomic where Element: FixedWidthInteger {
    public func fetchAdd(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in held &+ value }
    }

    public func fetchSub(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in held &- value }
    }

    public func fetchAnd(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in held & value }
    }

    public func fetchNand(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in ~(held & value) }
    }

    public func fetchOr(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in held | value }
    }

    public func fetchXor(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in held ^ value }
    }

    public func fetchMax(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in Swift.max(held, value) }
    }

    public func fetchMin(_ value: Element, _ ordering: AtomicOrdering) -> Element {
        modified(ordering) { (held: Element) in Swift.min(held, value) }
    }
}

/// The read-modify-writes of an atomic `bool`, each giving the value it replaced.
extension RustAtomic where Element == Swift.Bool {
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
    public func replace(with other: RustAtomic<Element>) -> RustAtomic<Element> {
        let old = RustAtomic(loaded(.Relaxed))
        stored(other.loaded(.Relaxed), .Relaxed)
        return old
    }

    /// `mem::swap` of two atomics.
    public func swap(with other: RustAtomic<Element>) {
        let held = loaded(.Relaxed)
        stored(other.loaded(.Relaxed), .Relaxed)
        other.stored(held, .Relaxed)
    }
}
