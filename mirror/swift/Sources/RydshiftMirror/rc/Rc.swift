import Synchronization

/// What the `Rc`s and `Weak`s of one value share: the value, and how many of each there are,
/// which the counts say (`RcCounts.swift`).
public final class RcAllocation<Element> {
    /// None of an allocation the island gave a weak reference to, until the program upgrades one.
    private var stored: Element?
    let counts: RcCounts

    var value: Element {
        get {
            guard let stored else {
                fatalError("rydshift: the value of an allocation was read that the island has not given")
            }
            return stored
        }
        set { stored = newValue }
        _modify {
            var reached = value
            stored = nil
            defer { stored = reached }
            yield &reached
        }
    }

    var strong: Swift.UInt { counts.strong }

    var weak: Swift.UInt { counts.weak }

    /// One strong reference more, as `Arc::clone` counts it.
    func retainStrong() {
        counts.retainStrong()
    }

    /// One strong reference fewer: true where it was the last, as `Arc`'s drop counts it.
    func releaseStrong() -> Swift.Bool {
        counts.releaseStrong()
    }

    func retainWeak() {
        counts.retainWeak()
    }

    func releaseWeak() {
        counts.releaseWeak()
    }

    /// One strong reference more where one is left, as `Weak::upgrade` makes one.
    func upgraded() -> Swift.Bool {
        counts.upgraded()
    }

    init(_ value: Element, counts: RcCounts = RcCounts()) {
        stored = value
        self.counts = counts
    }

    /// An allocation the island gave a weak reference to.
    init(unread counts: RcCounts) {
        stored = nil
        self.counts = counts
    }
}

/// `rc::Rc<T>`: a strong reference to a shared allocation. An object, so a `&mut` of one is the
/// object, which `make_mut` points at an allocation of its own.
public final class Rc<Subject> {
    var allocation: RcAllocation<Subject>

    init(allocation: RcAllocation<Subject>) {
        self.allocation = allocation
    }

    /// `Rc::new`.
    public convenience init(_ value: Subject) {
        self.init(allocation: RcAllocation(value))
    }

    /// What it points to, which `Deref` reads.
    public var value: Subject { allocation.value }

    /// The drop: one strong reference fewer, and the value dropped with `dropValue` once none is
    /// left.
    public func release(_ dropValue: (Subject) throws(Panic) -> Void = { (_: Subject) in }) throws(Panic) {
        if allocation.releaseStrong() { try dropValue(allocation.value) }
    }

    public static func strongCount(_ rc: Rc<Subject>) -> Swift.UInt { rc.allocation.strong }

    public static func weakCount(_ rc: Rc<Subject>) -> Swift.UInt { rc.allocation.weak }

    public static func ptrEq(_ left: Rc<Subject>, _ right: Rc<Subject>) -> Swift.Bool {
        left.allocation.counts === right.allocation.counts
    }

    public static func downgrade(_ rc: Rc<Subject>) -> Weak<Subject> {
        rc.allocation.retainWeak()
        return Weak(allocation: rc.allocation)
    }

    /// `is_unique`: the one strong reference, and no weak one.
    var unique: Swift.Bool { allocation.strong == 1 && allocation.weak == 0 }

    /// `is_unique`, and the value then the program's alone to change.
    private func madeUnique() -> Swift.Bool {
        guard unique else { return false }
        allocation.counts.sever()
        return true
    }

    /// A `&mut` of the value in its allocation.
    var place: MutRef<Subject> {
        let allocation = self.allocation
        return MutRef(get: { allocation.value }, set: { element in allocation.value = element })
            .placed(at: lying)
    }

    /// `Rc::get_mut`: the value, where this is its one reference.
    public static func getMut(_ rc: Rc<Subject>) -> MutRef<Subject>? { rc.madeUnique() ? rc.place : nil }

    /// `Rc::get_mut` of a value that is an object of the runtime's, which is its `&mut`.
    public static func getMutObject(_ rc: Rc<Subject>) -> Subject? { rc.madeUnique() ? rc.value : nil }

    /// `Rc::make_mut`: where others share the value, a clone of it in an allocation of its own;
    /// where only weak references do, the value moved to one, which they no longer reach.
    public static func makeMut<Cloned: CloneWitness>(_ rc: Rc<Subject>, _ cloning: Cloned.Type) throws(Panic)
        -> MutRef<Subject> where Cloned.Value == Subject
    {
        try makeUnique(rc, cloning)
        return rc.place
    }

    public static func makeMutObject<Cloned: CloneWitness>(_ rc: Rc<Subject>, _ cloning: Cloned.Type) throws(Panic)
        -> Subject where Cloned.Value == Subject
    {
        try makeUnique(rc, cloning)
        return rc.value
    }

    static func makeUnique<Cloned: CloneWitness>(_ rc: Rc<Subject>, _ cloning: Cloned.Type) throws(Panic)
    where Cloned.Value == Subject {
        let previous = rc.allocation
        if previous.strong != 1 {
            let cloned = try Cloned.clone(
                previous.value, at: StdLocations.current.library.rcMakeMutCloneValue)
            _ = previous.releaseStrong()
            rc.allocation = RcAllocation(cloned)
        } else if previous.weak != 0 {
            _ = previous.releaseStrong()
            rc.allocation = RcAllocation(previous.value)
        } else {
            previous.counts.sever()
        }
    }

    /// `Rc::try_unwrap`: the value, where this is its one strong reference, which is then none,
    /// and this reference otherwise.
    public static func tryUnwrap(_ rc: Rc<Subject>) -> RustResult<Subject, Rc<Subject>> {
        rc.allocation.counts.unwrapped() ? .ok(rc.allocation.value) : .err(rc)
    }

    /// `Rc::into_inner`: the value, where this was its last strong reference, and otherwise none,
    /// the reference dropped.
    public static func intoInner(_ rc: Rc<Subject>) -> Subject? {
        rc.allocation.releaseStrong() ? rc.allocation.value : nil
    }

    /// `Rc::clone`: one more strong reference to the same allocation.
    public enum Clone: CloneWitness {
        public typealias Value = Rc<Subject>

        public static func clone(_ value: Rc<Subject>, at location: Location) throws(Panic) -> Rc<Subject> {
            value.allocation.retainStrong()
            return Rc(allocation: value.allocation)
        }
    }

    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == Subject {
        public typealias Value = Rc<Subject>

        public static func fmt(_ value: Rc<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum Display<Held: DisplayWitness>: DisplayWitness where Held.Value == Subject {
        public typealias Value = Rc<Subject>

        public static func fmt(_ value: Rc<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Held.fmt(value.value, formatter)
        }
    }

    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = Rc<Subject>
        public typealias Other = Rc<Subject>

        public static func eq(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value.value, other.value, at: StdLocations.current.library.rcEqValue)
        }

        public static func ne(_ value: Rc<Subject>, _ other: Rc<Subject>) throws(Panic) -> Swift.Bool {
            try Held.ne(value.value, other.value)
        }
    }

    /// `==` of what is `Eq`, which Rust specializes: one allocation is equal to itself without
    /// what it holds being asked.
    public enum PartialEqIdentity<Held: PartialEqWitness>: PartialEqWitness
    where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = Rc<Subject>
        public typealias Other = Rc<Subject>

        public static func eq(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            if ptrEq(value, other) { return true }
            return try Held.eq(
                value.value, other.value, at: StdLocations.current.library.rcEqIdentityValue)
        }

        public static func ne(_ value: Rc<Subject>, _ other: Rc<Subject>) throws(Panic) -> Swift.Bool {
            if ptrEq(value, other) { return false }
            return try Held.ne(value.value, other.value)
        }
    }

    /// `Rc` equality selected from the `Eq` fact generic evidence carries.
    public enum PartialEqAdaptive<Held: PartialEqWitness>: PartialEqWitness
    where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = Rc<Subject>
        public typealias Other = Rc<Subject>

        public static func eq(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            if Held.isEq && ptrEq(value, other) { return true }
            return try Held.eq(value.value, other.value, at: StdLocations.current.library.rcEqValue)
        }

        public static func ne(_ value: Rc<Subject>, _ other: Rc<Subject>) throws(Panic) -> Swift.Bool {
            if Held.isEq && ptrEq(value, other) { return false }
            return try Held.ne(value.value, other.value)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Subject, Held.Other == Subject {
        public typealias Value = Rc<Subject>
        public typealias Other = Rc<Subject>

        public static func partialCmp(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(
                value.value, other.value, at: StdLocations.current.library.rcPartialCmpValue)
        }

        public static func lt(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(value.value, other.value, at: StdLocations.current.library.rcLtValue)
        }

        public static func le(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(value.value, other.value, at: StdLocations.current.library.rcLeValue)
        }

        public static func gt(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(value.value, other.value, at: StdLocations.current.library.rcGtValue)
        }

        public static func ge(_ value: Rc<Subject>, _ other: Rc<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(value.value, other.value, at: StdLocations.current.library.rcGeValue)
        }
    }

    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Subject {
        public typealias Value = Rc<Subject>
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Rc<Subject>, _ other: Rc<Subject>) throws(Panic) -> Ordering {
            try Held.cmp(value.value, other.value)
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Subject {
        public typealias Value = Rc<Subject>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Rc<Subject>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.value, state, hashing)
        }
    }

    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == Subject {
        public typealias Value = Rc<Subject>

        public static func `default`() throws(Panic) -> Rc<Subject> { Rc(try Held.default()) }
    }
}

/// `rc::Weak<T>`: a reference that keeps the allocation but not the value, which it upgrades to an
/// `Rc` while a strong reference holds it.
public struct Weak<Element> {
    let allocation: RcAllocation<Element>?

    /// `Weak::new`, of no allocation.
    public init() {
        allocation = nil
    }

    public enum Default: DefaultWitness {
        public typealias Value = Weak<Element>

        public static func `default`() throws(Panic) -> Weak<Element> { Weak() }
    }

    init(allocation: RcAllocation<Element>) {
        self.allocation = allocation
    }

    public static func upgrade(_ weak: Weak<Element>) -> Rc<Element>? {
        guard let allocation = weak.allocation, allocation.upgraded() else { return nil }
        return Rc(allocation: allocation)
    }

    /// `Weak::strong_count`: how many strong references hold the value, none of no allocation.
    public static func strongCount(_ weak: Weak<Element>) -> Swift.UInt {
        weak.allocation?.strong ?? 0
    }

    /// `Weak::weak_count`: how many weak references there are while a strong one holds the
    /// value, and none once none does.
    public static func weakCount(_ weak: Weak<Element>) -> Swift.UInt {
        guard let allocation = weak.allocation, allocation.strong > 0 else { return 0 }
        return allocation.weak
    }

    /// The drop: one weak reference fewer.
    public func release() {
        if let allocation { allocation.releaseWeak() }
    }

    public enum Clone: CloneWitness {
        public typealias Value = Weak<Element>

        public static func clone(_ value: Weak<Element>, at location: Location) throws(Panic) -> Weak<Element> {
            guard let allocation = value.allocation else { return value }
            allocation.retainWeak()
            return Weak(allocation: allocation)
        }
    }

    /// Rust writes every `Weak` as `(Weak)`, whatever it points to.
    public enum Debug: DebugWitness {
        public typealias Value = Weak<Element>

        public static func fmt(_ value: Weak<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("(Weak)"))
        }
    }
}

extension Rc {
    /// `mem::replace` of the `Rc` a `&mut` is, and an assignment through one: it points where
    /// `other` does, and what it pointed to is an `Rc` of its own; no count changes.
    public func replace(with other: Rc<Subject>) -> Rc<Subject> {
        let old = Rc(allocation: allocation)
        allocation = other.allocation
        return old
    }

    /// `mem::swap` of two `Rc`s.
    public func swap(with other: Rc<Subject>) {
        if self === other { return }
        Swift.swap(&allocation, &other.allocation)
    }
}
