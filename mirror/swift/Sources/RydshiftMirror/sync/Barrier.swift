/// `sync::Barrier`: each thread that waits on it is held until as many as it was made for have
/// arrived, and the last to arrive leads. Its count and generation are Rust's `BarrierState`.
public final class Barrier: @unchecked Sendable {
    // `count` and `generation` are read and written only with `monitor`'s lock held.
    let monitor = Monitor()
    let threads: Swift.UInt
    var count: Swift.UInt = 0
    var generation: Swift.UInt = 0

    /// `Barrier::new`.
    public init(_ threads: Swift.UInt) {
        self.threads = threads
    }

    /// `Barrier::wait`: a thread that arrives before the last waits until the generation it
    /// arrived in ends; the last ends it.
    public func wait() -> BarrierWaitResult {
        monitor.locked { () -> BarrierWaitResult in
            let arrived = generation
            count += 1
            if count < threads {
                while arrived == generation { monitor.wait() }
                return BarrierWaitResult(leader: false)
            }
            count = 0
            generation &+= 1
            monitor.notifyAll()
            return BarrierWaitResult(leader: true)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Barrier

        public static func fmt(_ value: Barrier, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Barrier")).finishNonExhaustive()
        }
    }
}

/// `sync::BarrierWaitResult`: whether the thread that waited was the last to arrive.
public struct BarrierWaitResult: Sendable {
    let leader: Swift.Bool

    /// `BarrierWaitResult::is_leader`.
    public func isLeader() -> Swift.Bool { leader }

    /// `BarrierWaitResult { is_leader: true }`.
    public enum Debug: DebugWitness {
        public typealias Value = BarrierWaitResult

        public static func fmt(_ value: BarrierWaitResult, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("BarrierWaitResult"),
                [
                    (
                        Str("is_leader"),
                        DynDebug { (inner: Formatter) throws(Panic) in try Boolean.Debug.fmt(value.leader, inner) }
                    )
                ])
        }
    }
}
