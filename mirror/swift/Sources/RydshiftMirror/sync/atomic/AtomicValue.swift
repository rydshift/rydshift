import Synchronization

/// A value an atomic of Rust's holds, a `bool` or an integer: what reaches the `Synchronization`
/// module's `Atomic` of its width, 128 bits included on every Apple target, as Rust's
/// `AtomicU128` is. Swift's orderings must be constants, so each operation chooses one by a
/// `switch` over Rust's, an ordering Rust refuses having panicked before it is asked
/// (`RustAtomic`).
public protocol RustAtomicValue: AtomicRepresentable, Equatable, Sendable {
    static func atomicLoad(_ cell: RustAtomic<Self>, _ ordering: AtomicOrdering) -> Self
    static func atomicStore(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering)
    static func atomicSwap(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) -> Self
    /// A strong compare-exchange, ordered by `ordering` where it succeeds, and by as much of it as
    /// a load has where it fails.
    static func atomicCompareExchange(
        _ cell: RustAtomic<Self>, _ expected: Self, _ desired: Self, _ ordering: AtomicOrdering
    ) -> (exchanged: Swift.Bool, original: Self)
    /// What an atomic of an island's holds until its value is read from there.
    static var unread: Self { get }
}

extension RustAtomicValue where Self: FixedWidthInteger {
    public static var unread: Self { .zero }
}

extension Swift.Bool: RustAtomicValue {
    public static var unread: Swift.Bool { false }
}
extension Swift.Int8: RustAtomicValue {}
extension Swift.UInt8: RustAtomicValue {}
extension Swift.Int16: RustAtomicValue {}
extension Swift.UInt16: RustAtomicValue {}
extension Swift.Int32: RustAtomicValue {}
extension Swift.UInt32: RustAtomicValue {}
extension Swift.Int64: RustAtomicValue {}
extension Swift.UInt64: RustAtomicValue {}
extension Swift.Int: RustAtomicValue {}
extension Swift.UInt: RustAtomicValue {}
extension Swift.Int128: RustAtomicValue {}
extension Swift.UInt128: RustAtomicValue {}

extension RustAtomicValue where AtomicRepresentation == _Atomic8BitStorage {
    public static func atomicLoad(_ cell: RustAtomic<Self>, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.load(ordering: .relaxed)
        case .Acquire: cell.atomic.load(ordering: .acquiring)
        case .Release, .AcqRel, .SeqCst: cell.atomic.load(ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicStore(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) {
        switch ordering {
        case .Relaxed: cell.atomic.store(value, ordering: .relaxed)
        case .Release: cell.atomic.store(value, ordering: .releasing)
        case .Acquire, .AcqRel, .SeqCst: cell.atomic.store(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicSwap(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.exchange(value, ordering: .relaxed)
        case .Release: cell.atomic.exchange(value, ordering: .releasing)
        case .Acquire: cell.atomic.exchange(value, ordering: .acquiring)
        case .AcqRel: cell.atomic.exchange(value, ordering: .acquiringAndReleasing)
        case .SeqCst: cell.atomic.exchange(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicCompareExchange(
        _ cell: RustAtomic<Self>, _ expected: Self, _ desired: Self, _ ordering: AtomicOrdering
    ) -> (exchanged: Swift.Bool, original: Self) {
        switch ordering {
        case .Relaxed: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .relaxed)
        case .Release: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .releasing)
        case .Acquire: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiring)
        case .AcqRel:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiringAndReleasing)
        case .SeqCst:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .sequentiallyConsistent)
        }
    }
}

extension RustAtomicValue where AtomicRepresentation == _Atomic16BitStorage {
    public static func atomicLoad(_ cell: RustAtomic<Self>, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.load(ordering: .relaxed)
        case .Acquire: cell.atomic.load(ordering: .acquiring)
        case .Release, .AcqRel, .SeqCst: cell.atomic.load(ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicStore(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) {
        switch ordering {
        case .Relaxed: cell.atomic.store(value, ordering: .relaxed)
        case .Release: cell.atomic.store(value, ordering: .releasing)
        case .Acquire, .AcqRel, .SeqCst: cell.atomic.store(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicSwap(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.exchange(value, ordering: .relaxed)
        case .Release: cell.atomic.exchange(value, ordering: .releasing)
        case .Acquire: cell.atomic.exchange(value, ordering: .acquiring)
        case .AcqRel: cell.atomic.exchange(value, ordering: .acquiringAndReleasing)
        case .SeqCst: cell.atomic.exchange(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicCompareExchange(
        _ cell: RustAtomic<Self>, _ expected: Self, _ desired: Self, _ ordering: AtomicOrdering
    ) -> (exchanged: Swift.Bool, original: Self) {
        switch ordering {
        case .Relaxed: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .relaxed)
        case .Release: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .releasing)
        case .Acquire: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiring)
        case .AcqRel:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiringAndReleasing)
        case .SeqCst:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .sequentiallyConsistent)
        }
    }
}

extension RustAtomicValue where AtomicRepresentation == _Atomic32BitStorage {
    public static func atomicLoad(_ cell: RustAtomic<Self>, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.load(ordering: .relaxed)
        case .Acquire: cell.atomic.load(ordering: .acquiring)
        case .Release, .AcqRel, .SeqCst: cell.atomic.load(ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicStore(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) {
        switch ordering {
        case .Relaxed: cell.atomic.store(value, ordering: .relaxed)
        case .Release: cell.atomic.store(value, ordering: .releasing)
        case .Acquire, .AcqRel, .SeqCst: cell.atomic.store(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicSwap(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.exchange(value, ordering: .relaxed)
        case .Release: cell.atomic.exchange(value, ordering: .releasing)
        case .Acquire: cell.atomic.exchange(value, ordering: .acquiring)
        case .AcqRel: cell.atomic.exchange(value, ordering: .acquiringAndReleasing)
        case .SeqCst: cell.atomic.exchange(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicCompareExchange(
        _ cell: RustAtomic<Self>, _ expected: Self, _ desired: Self, _ ordering: AtomicOrdering
    ) -> (exchanged: Swift.Bool, original: Self) {
        switch ordering {
        case .Relaxed: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .relaxed)
        case .Release: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .releasing)
        case .Acquire: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiring)
        case .AcqRel:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiringAndReleasing)
        case .SeqCst:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .sequentiallyConsistent)
        }
    }
}

extension RustAtomicValue where AtomicRepresentation == _Atomic64BitStorage {
    public static func atomicLoad(_ cell: RustAtomic<Self>, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.load(ordering: .relaxed)
        case .Acquire: cell.atomic.load(ordering: .acquiring)
        case .Release, .AcqRel, .SeqCst: cell.atomic.load(ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicStore(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) {
        switch ordering {
        case .Relaxed: cell.atomic.store(value, ordering: .relaxed)
        case .Release: cell.atomic.store(value, ordering: .releasing)
        case .Acquire, .AcqRel, .SeqCst: cell.atomic.store(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicSwap(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.exchange(value, ordering: .relaxed)
        case .Release: cell.atomic.exchange(value, ordering: .releasing)
        case .Acquire: cell.atomic.exchange(value, ordering: .acquiring)
        case .AcqRel: cell.atomic.exchange(value, ordering: .acquiringAndReleasing)
        case .SeqCst: cell.atomic.exchange(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicCompareExchange(
        _ cell: RustAtomic<Self>, _ expected: Self, _ desired: Self, _ ordering: AtomicOrdering
    ) -> (exchanged: Swift.Bool, original: Self) {
        switch ordering {
        case .Relaxed: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .relaxed)
        case .Release: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .releasing)
        case .Acquire: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiring)
        case .AcqRel:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiringAndReleasing)
        case .SeqCst:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .sequentiallyConsistent)
        }
    }
}

extension RustAtomicValue where AtomicRepresentation == _Atomic128BitStorage {
    public static func atomicLoad(_ cell: RustAtomic<Self>, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.load(ordering: .relaxed)
        case .Acquire: cell.atomic.load(ordering: .acquiring)
        case .Release, .AcqRel, .SeqCst: cell.atomic.load(ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicStore(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) {
        switch ordering {
        case .Relaxed: cell.atomic.store(value, ordering: .relaxed)
        case .Release: cell.atomic.store(value, ordering: .releasing)
        case .Acquire, .AcqRel, .SeqCst: cell.atomic.store(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicSwap(_ cell: RustAtomic<Self>, _ value: Self, _ ordering: AtomicOrdering) -> Self {
        switch ordering {
        case .Relaxed: cell.atomic.exchange(value, ordering: .relaxed)
        case .Release: cell.atomic.exchange(value, ordering: .releasing)
        case .Acquire: cell.atomic.exchange(value, ordering: .acquiring)
        case .AcqRel: cell.atomic.exchange(value, ordering: .acquiringAndReleasing)
        case .SeqCst: cell.atomic.exchange(value, ordering: .sequentiallyConsistent)
        }
    }

    public static func atomicCompareExchange(
        _ cell: RustAtomic<Self>, _ expected: Self, _ desired: Self, _ ordering: AtomicOrdering
    ) -> (exchanged: Swift.Bool, original: Self) {
        switch ordering {
        case .Relaxed: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .relaxed)
        case .Release: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .releasing)
        case .Acquire: cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiring)
        case .AcqRel:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .acquiringAndReleasing)
        case .SeqCst:
            cell.atomic.compareExchange(expected: expected, desired: desired, ordering: .sequentiallyConsistent)
        }
    }
}
