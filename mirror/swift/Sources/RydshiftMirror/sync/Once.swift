/// What `call_once_force` runs: a closure of the `OnceState` it is lent, which the program shares
/// or which owns what it captured, and which a `Once` that never calls it drops.
public struct OnceForceMaker {
    let call: (OnceState) throws(Panic) -> Void
    let owning: Owning<OnceState, Void>?

    public init(_ call: @escaping (OnceState) throws(Panic) -> Void) {
        self.call = call
        owning = nil
    }

    public init(_ owning: Owning<OnceState, Void>) {
        call = { (state: OnceState) throws(Panic) in try owning.call(state) }
        self.owning = owning
    }

    /// Drops it uncalled.
    func drop() throws(Panic) {
        try owning?.drop()
    }
}

/// `sync::Once`: runs a closure the first time it is asked to, on whichever thread asks first,
/// and never again. A thread that asks while the closure runs waits for it, as one that asks from
/// within the closure does forever; a closure that panics poisons it.
public final class Once: @unchecked Sendable {
    enum Status {
        case incomplete
        case running
        case poisoned
        case complete
    }

    /// What a call finds once no closure runs: the `Once` complete, a poisoned one it refuses, or
    /// the closure is to run, lent whether the `Once` was poisoned.
    enum Claim {
        case complete
        case refused
        case run(OnceState)
    }

    static let poisonedMessage: StaticString = "Once instance has previously been poisoned"

    // `status` is read and written only with `monitor`'s lock held.
    let monitor = Monitor()
    var status = Status.incomplete

    /// `Once::new` and `ONCE_INIT`.
    public init() {}

    /// Waits while another closure runs, then claims the `Once` where its closure is to run.
    func claim(ignoringPoison: Swift.Bool) -> Claim {
        monitor.locked { () -> Claim in
            while true {
                switch status {
                case .complete: return .complete
                case .running: monitor.wait()
                case .poisoned where !ignoringPoison: return .refused
                case .poisoned, .incomplete:
                    let poisoned = status == .poisoned
                    status = .running
                    return .run(OnceState(poisoned: poisoned))
                }
            }
        }
    }

    /// Runs the closure it claimed the `Once` for, which completes it, or poisons it as it unwinds.
    func run(_ body: () throws(Panic) -> Void) throws(Panic) {
        do throws(Panic) {
            try body()
        } catch {
            Panics.unwinding(error) { () throws(Panic) in self.settle(.poisoned) }
            throw error
        }
        settle(.complete)
    }

    func settle(_ settled: Status) {
        monitor.locked { () -> Void in
            status = settled
            monitor.notifyAll()
        }
    }

    /// `call_once`: `maker` run where the `Once` has not completed, and dropped uncalled where it
    /// has. A poisoned one panics at `location`, dropping `maker` as it unwinds.
    public func callOnce(_ maker: CellMaker<Void>, at location: Location) throws(Panic) {
        switch claim(ignoringPoison: false) {
        case .complete:
            try maker.drop()
        case .refused:
            do throws(Panic) {
                try Panics.raise(Str(Once.poisonedMessage), at: location)
            } catch {
                Panics.unwinding(error) { () throws(Panic) in try maker.drop() }
                throw error
            }
        case .run:
            try run { () throws(Panic) in _ = try maker.call() }
        }
    }

    /// `call_once_force`: `maker` run where the `Once` has not completed, poisoned or not, and
    /// told whether it was.
    public func callOnceForce(_ maker: OnceForceMaker) throws(Panic) {
        switch claim(ignoringPoison: true) {
        // A call that ignores poisoning is never refused.
        case .complete, .refused:
            try maker.drop()
        case .run(let state):
            try run { () throws(Panic) in try maker.call(state) }
        }
    }

    public func isCompleted() -> Swift.Bool {
        monitor.locked { () -> Swift.Bool in status == .complete }
    }

    /// `wait`: returns once the `Once` completes, and panics where it is poisoned.
    public func wait() throws(Panic) {
        let poisoned = monitor.locked { () -> Swift.Bool in
            while true {
                switch status {
                case .complete: return false
                case .poisoned: return true
                case .incomplete, .running: monitor.wait()
                }
            }
        }
        if poisoned {
            try Panics.raise(
                Str(Once.poisonedMessage), at: StdLocations.current.library.onceWaitPoisoned)
        }
    }

    /// `wait_force`: returns once the `Once` completes, waiting on a poisoned one as on one whose
    /// closure has not run.
    public func waitForce() {
        monitor.locked { () -> Void in
            while status != .complete { monitor.wait() }
        }
    }

    /// `Once { .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = Once

        public static func fmt(_ value: Once, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Once")).finishNonExhaustive()
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = Once

        public static func `default`() throws(Panic) -> Once { Once() }
    }
}

/// `sync::OnceState`: whether the `Once` whose closure it is lent to was poisoned.
public struct OnceState: Sendable {
    let poisoned: Swift.Bool

    public func isPoisoned() -> Swift.Bool { poisoned }

    /// `OnceState { poisoned: .. }`.
    public enum Debug: DebugWitness {
        public typealias Value = OnceState

        public static func fmt(_ value: OnceState, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("OnceState"))
                .field(
                    Str("poisoned"),
                    DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                        try Boolean.Debug.fmt(value.poisoned, inner)
                    }
                )
                .finish()
        }
    }
}
