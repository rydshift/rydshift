// `std::task::Wake`, and the wakers made of what an `Arc` shares and of a closure.

import Synchronization

/// `std::task::Wake` of `Value`: how the wakers made of an `Arc` of one wake.
public protocol WakeWitness {
    associatedtype Value
    static func wake(_ waker: Rc<Value>) throws(Panic)
    static func wakeByRef(_ waker: Rc<Value>) throws(Panic)
}

extension WakeWitness {
    /// The trait's own `wake_by_ref`, which wakes a clone.
    public static func wakeByRef(_ waker: Rc<Value>) throws(Panic) {
        try wake(try Rc<Value>.Clone.clone(waker, at: .libraryCall))
    }
}

/// `From<Arc<W>>` of a `Waker`, which `Waking` wakes, and whose last `Arc` `Glue` drops.
public enum WakerOfShared<Waking: WakeWitness, Glue: DropGlue>: FromWitness where Glue.Value == Waking.Value {
    public static func from(_ value: Rc<Waking.Value>) throws(Panic) -> Waker {
        Waker(shared: value, by: Waking.self, cloned: .another, dropping: Glue.drop)
    }
}

/// `From<Arc<W>>` of a `RawWaker`.
public enum RawWakerOfShared<Waking: WakeWitness, Glue: DropGlue>: FromWitness where Glue.Value == Waking.Value {
    public static func from(_ value: Rc<Waking.Value>) throws(Panic) -> RawWaker {
        RawWaker(shared: value, by: Waking.self, cloned: .another, dropping: Glue.drop)
    }
}

/// `From<Rc<W>>` of a `LocalWaker`, which `Waking`, the `LocalWake` of `W`, wakes.
public enum LocalWakerOfShared<Waking: WakeWitness, Glue: DropGlue>: FromWitness where Glue.Value == Waking.Value {
    public static func from(_ value: Rc<Waking.Value>) throws(Panic) -> Waker {
        Waker(shared: value, by: Waking.self, cloned: .same, dropping: Glue.drop)
    }
}

/// `From<Rc<W>>` of a `RawWaker`, of a `LocalWake`.
public enum RawLocalWakerOfShared<Waking: WakeWitness, Glue: DropGlue>: FromWitness where Glue.Value == Waking.Value {
    public static func from(_ value: Rc<Waking.Value>) throws(Panic) -> RawWaker {
        RawWaker(shared: value, by: Waking.self, cloned: .same, dropping: Glue.drop)
    }
}

/// Whether a clone of a waker made of an allocation has the table of the waker it is cloned of:
/// an `Arc`'s has another, as a program built as cargo builds it has a constant of its own for
/// it, and an `Rc`'s has the same.
public enum ClonedTable {
    case another
    case same
}

extension RawWaker {
    /// `RawWaker::from(arc)` and `RawWaker::from(rc)`, whose data is the pointer `into_raw` gives,
    /// and whose clones' table `cloned` says.
    public convenience init<Waking: WakeWitness>(
        shared: Rc<Waking.Value>, by waking: Waking.Type, cloned: ClonedTable,
        dropping: ((Waking.Value) throws(Panic) -> Void)? = nil
    ) {
        let allocation = shared.allocation
        let clones: SharedTable<Waking>? =
            switch cloned {
            case .another: SharedTable<Waking>(allocation, kind: .sharedClone, clones: nil, dropping: dropping)
            case .same: nil
            }
        let made = SharedTable<Waking>(allocation, kind: .shared, clones: clones, dropping: dropping)
        self.init(RawPointers.Valued<Waking.Value>.erased(shared.intoRaw()), made.table())
    }
}

/// What makes the table of the wakers of one allocation. Every table of one kind stands for the
/// same one of Rust's, and the wakers of two allocations differ by their data.
private final class SharedTable<Waking: WakeWitness> {
    private let allocation: RcAllocation<Waking.Value>
    private let kind: RawWakerVTable.Kind
    /// What makes the table of a clone: this, where it is a clone's.
    private let clones: SharedTable<Waking>?
    private let dropping: ((Waking.Value) throws(Panic) -> Void)?

    init(
        _ allocation: RcAllocation<Waking.Value>, kind: RawWakerVTable.Kind, clones: SharedTable<Waking>?,
        dropping: ((Waking.Value) throws(Panic) -> Void)?
    ) {
        self.allocation = allocation
        self.kind = kind
        self.clones = clones
        self.dropping = dropping
    }

    func table() -> RawWakerVTable {
        RawWakerVTable(
            kind: kind,
            clone: { [self] (data: AnyObject?) throws(Panic) in
                allocation.retainStrong()
                return RawWaker(data, (clones ?? self).table())
            },
            wake: { [self] (_: AnyObject?) throws(Panic) in
                try Waking.wake(Rc(allocation: allocation))
            },
            wakeByRef: { [self] (_: AnyObject?) throws(Panic) in
                try Waking.wakeByRef(Rc(allocation: allocation))
            },
            drop: { [self] (_: AnyObject?) throws(Panic) in
                if allocation.releaseStrong() { try dropping?(allocation.value) }
            })
    }
}

/// The closure the wakers of a program share, which the last of them drops. Rust's is `Send` and
/// `Sync`, so any thread may call it.
final class CalledByWakers: @unchecked Sendable {
    private let wakeup: () throws(Panic) -> Void
    private let dropping: ((@escaping () throws(Panic) -> Void) throws(Panic) -> Void)?
    private let count = Atomic<Swift.UInt>(1)

    init(
        _ wakeup: @escaping () throws(Panic) -> Void,
        dropping: ((@escaping () throws(Panic) -> Void) throws(Panic) -> Void)?
    ) {
        self.wakeup = wakeup
        self.dropping = dropping
    }

    static let table = made(.closure)
    private static let clonedTable = made(.closureClone)

    private static func made(_ kind: RawWakerVTable.Kind) -> RawWakerVTable {
        RawWakerVTable(
            kind: kind,
            clone: { (data: AnyObject?) throws(Panic) in
                held(data).count.wrappingAdd(1, ordering: .relaxed)
                return RawWaker(data, clonedTable)
            },
            wake: { (data: AnyObject?) throws(Panic) in
                let held = held(data)
                do throws(Panic) {
                    try held.wakeup()
                } catch {
                    throw Panics.unwound(error) { () throws(Panic) in try held.release() }
                }
                try held.release()
            },
            wakeByRef: { (data: AnyObject?) throws(Panic) in try held(data).wakeup() },
            drop: { (data: AnyObject?) throws(Panic) in try held(data).release() })
    }

    private static func held(_ data: AnyObject?) -> CalledByWakers {
        guard let held = data as? CalledByWakers else { fatalError("rydshift: a waker of no closure") }
        return held
    }

    private func release() throws(Panic) {
        if count.wrappingSubtract(1, ordering: .acquiringAndReleasing).newValue == 0 {
            try dropping?(wakeup)
        }
    }
}
