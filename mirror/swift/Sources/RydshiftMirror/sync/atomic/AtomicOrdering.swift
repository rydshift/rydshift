import Synchronization

/// `sync::atomic::Ordering`: how an access to an atomic is ordered among the accesses of every
/// thread. Its cases are Rust's, in Rust's order, whose positions its derived `Hash` writes.
public enum AtomicOrdering: Swift.Int, Sendable {
    case Relaxed = 0
    case Release = 1
    case Acquire = 2
    case AcqRel = 3
    case SeqCst = 4

    /// Rust's `atomic_load`, which refuses an ordering a load cannot have.
    func checkLoad() throws(Panic) {
        switch self {
        case .Release:
            try Panics.raise("there is no such thing as a release load", at: StdLocations.current.library.atomicReleaseLoad)
        case .AcqRel:
            try Panics.raise(
                "there is no such thing as an acquire-release load", at: StdLocations.current.library.atomicAcqRelLoad)
        case .Relaxed, .Acquire, .SeqCst: return
        }
    }

    /// Rust's `atomic_store`, which refuses an ordering a store cannot have.
    func checkStore() throws(Panic) {
        switch self {
        case .Acquire:
            try Panics.raise("there is no such thing as an acquire store", at: StdLocations.current.library.atomicAcquireStore)
        case .AcqRel:
            try Panics.raise(
                "there is no such thing as an acquire-release store", at: StdLocations.current.library.atomicAcqRelStore)
        case .Relaxed, .Release, .SeqCst: return
        }
    }

    /// Rust's `atomic_compare_exchange`, which refuses a failure ordering that would store.
    func checkFailure() throws(Panic) {
        try refuseFailure(
            acqRel: StdLocations.current.library.atomicAcqRelFailure,
            release: StdLocations.current.library.atomicReleaseFailure)
    }

    /// Rust's `atomic_compare_exchange_weak`, which refuses the same orderings at lines of its own.
    func checkWeakFailure() throws(Panic) {
        try refuseFailure(
            acqRel: StdLocations.current.library.atomicAcqRelWeakFailure,
            release: StdLocations.current.library.atomicReleaseWeakFailure)
    }

    private func refuseFailure(acqRel: Location, release: Location) throws(Panic) {
        switch self {
        case .AcqRel:
            try Panics.raise("there is no such thing as an acquire-release failure ordering", at: acqRel)
        case .Release:
            try Panics.raise("there is no such thing as a release failure ordering", at: release)
        case .Relaxed, .Acquire, .SeqCst: return
        }
    }

    /// One ordering of a compare-exchange at least as strong as `self` where it succeeds and
    /// `failure` where it fails: an ordering stronger than Rust's asks allows no outcome Rust's
    /// does not, and Swift's orderings must be constants, so each pair is not one of its own.
    func joined(_ failure: AtomicOrdering) -> AtomicOrdering {
        switch (self, failure) {
        case (_, .SeqCst): return .SeqCst
        case (.Relaxed, .Acquire): return .Acquire
        case (.Release, .Acquire): return .AcqRel
        case (_, .Relaxed), (_, .Release), (_, .AcqRel), (.Acquire, .Acquire), (.AcqRel, .Acquire),
            (.SeqCst, .Acquire):
            return self
        }
    }

    /// `atomic::fence`.
    public static func fence(_ ordering: AtomicOrdering) throws(Panic) {
        switch ordering {
        case .Relaxed:
            try Panics.raise("there is no such thing as a relaxed fence", at: StdLocations.current.library.atomicFenceOrdering)
        case .Release: atomicMemoryFence(ordering: .releasing)
        case .Acquire: atomicMemoryFence(ordering: .acquiring)
        case .AcqRel: atomicMemoryFence(ordering: .acquiringAndReleasing)
        case .SeqCst: atomicMemoryFence(ordering: .sequentiallyConsistent)
        }
    }

    /// `atomic::compiler_fence`. Swift has no fence of the compiler alone, and the thread's own
    /// fence orders at least what it orders.
    public static func compilerFence(_ ordering: AtomicOrdering) throws(Panic) {
        try fence(ordering)
    }

    /// Derived: the variant's name.
    public enum Debug: DebugWitness {
        public typealias Value = AtomicOrdering

        public static func fmt(_ value: AtomicOrdering, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Relaxed: return try formatter.writeStr(Str("Relaxed"))
            case .Release: return try formatter.writeStr(Str("Release"))
            case .Acquire: return try formatter.writeStr(Str("Acquire"))
            case .AcqRel: return try formatter.writeStr(Str("AcqRel"))
            case .SeqCst: return try formatter.writeStr(Str("SeqCst"))
            }
        }
    }

    /// Derived: the variant's position, as an `isize`.
    public enum Hash: HashWitness {
        public typealias Value = AtomicOrdering

        public static func hash<State, Hashing: HasherWitness>(
            _ value: AtomicOrdering, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeIsize(state, value.rawValue)
        }
    }

    public typealias Clone = Copied<AtomicOrdering>
    public typealias Copy = Copied<AtomicOrdering>
    public typealias PartialEq = Primitive<AtomicOrdering>
}
