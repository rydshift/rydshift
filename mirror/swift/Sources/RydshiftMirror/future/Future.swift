// A Rust future: lazy until polled, its body stepped once per `poll` from where it stopped to
// where it next suspends or ends, and unwound from where it stopped when it is dropped suspended.

/// What a suspended body is resumed with: the context of a poll, or the drop of its future, which
/// unwinds it from where it stopped as `Panic.dropped`.
public enum Resumption {
    case polled(Context)
    case dropped

    /// The poll's context, or, where the future is dropped, the unwinding of the body from where
    /// it stopped.
    public func polled() throws(Panic) -> Context {
        switch self {
        case .polled(let context): return context
        case .dropped: throw Panic.droppedFuture
        }
    }
}

public final class Future<Output> {
    private let body: (Resumption) throws(Panic) -> Poll<Output>
    private let dropUnstarted: (() throws(Panic) -> Void)?
    /// What a poll after the future was ready panics with.
    private let exhausted: [UInt8]
    private var started = false
    private var finished = false

    /// A future of `body`. A body that took values by move drops them itself once it runs;
    /// `dropUnstarted` drops them for a future dropped before its first poll.
    public init(
        _ body: @escaping (Resumption) throws(Panic) -> Poll<Output>,
        dropUnstarted: (() throws(Panic) -> Void)? = nil
    ) {
        self.body = body
        self.dropUnstarted = dropUnstarted
        self.exhausted = Array("`async fn` resumed after completion".utf8)
    }

    /// A future of an async body, stepped by `step`, which the body's suspensions replace:
    /// `owned`, what the body took by move, is dropped once the body ends, however it ends, and
    /// for a future dropped before its first poll.
    public static func stepping(
        owned: @escaping () throws(Panic) -> Void,
        _ step: @escaping (Resumption) throws(Panic) -> StepEnd<Output>
    ) -> Future<Output> {
        Future({ (resumed: Resumption) throws(Panic) -> Poll<Output> in
            let flow: StepEnd<Output>
            do throws(Panic) {
                flow = try step(resumed)
            } catch let panic {
                throw Panics.unwound(panic, owned)
            }
            switch flow {
            case .ready(let value):
                try owned()
                return .ready(value)
            case .pending:
                return .pending
            case .fell, .again:
                try Panics.raise("internal error: an async body ended a step within a part of it")
            }
        }, dropUnstarted: owned)
    }

    private init(ready value: Output, dropping: ((Output) throws(Panic) -> Void)?) {
        body = { _ throws(Panic) in .ready(value) }
        if let dropping {
            dropUnstarted = { () throws(Panic) in try dropping(value) }
        } else {
            dropUnstarted = nil
        }
        exhausted = Array("`Ready` polled after completion".utf8)
    }

    /// `future::ready`: ready with `value` when first polled, which a later poll panics at;
    /// dropped before then, it drops `value` by `dropping`.
    public static func ready(_ value: Output, dropping: ((Output) throws(Panic) -> Void)? = nil) -> Future<Output> {
        Future(ready: value, dropping: dropping)
    }

    /// A future of `value`, of the program's, whose `Future` is `witness`'s: each poll polls the
    /// value, which `dropping` drops once it is ready, as an executor drops what it ran, or with
    /// the future.
    public static func polling<W: FutureWitness>(
        _ witness: W.Type,
        _ value: W.Value,
        dropping: @escaping (W.Value) throws(Panic) -> Void
    ) -> Future<Output> where W.Output == Output {
        var held = value
        var live = true
        let drop = { () throws(Panic) in
            if live {
                live = false
                try dropping(held)
            }
        }
        return Future({ (resumed: Resumption) throws(Panic) -> Poll<Output> in
            guard case .polled(let context) = resumed else {
                try drop()
                return .pending
            }
            let polled: Poll<Output>
            do throws(Panic) {
                polled = try W.poll(MutRef(get: { held }, set: { written in held = written }), context)
            } catch let panic {
                throw Panics.unwound(panic, drop)
            }
            if polled.isReady {
                try drop()
            }
            return polled
        }, dropUnstarted: drop)
    }

    /// `Future::poll`: the body stepped to where it next suspends, or to its end.
    public func poll(_ context: Context) throws(Panic) -> Poll<Output> {
        if finished {
            try Panics.raise(bytes: exhausted, .literal)
        }
        started = true
        let polled: Poll<Output>
        do {
            polled = try body(.polled(context))
        } catch let panic {
            // A body that panicked has unwound: nothing of it is left to drop.
            finished = true
            throw panic
        }
        if polled.isReady {
            finished = true
        }
        return polled
    }

    /// Drops the future. One that has finished holds nothing, one that never started drops what
    /// it took, and one that is suspended unwinds from where it stopped, which drops what was
    /// alive there: a destructor that panics there panics out of the drop.
    public func drop() throws(Panic) {
        if finished {
            return
        }
        finished = true
        if !started {
            try dropUnstarted?()
            return
        }
        do {
            _ = try body(.dropped)
        } catch let panic {
            if !panic.dropped {
                throw panic
            }
        }
    }
}

/// The impl of `Future` of a type of the program's: its `poll`, on the pinned value, which a pin
/// of a `&mut` is.
public protocol FutureWitness {
    associatedtype Value
    associatedtype Output
    static func poll(_ future: MutRef<Value>, _ context: Context) throws(Panic) -> Poll<Output>
}

/// The runtime's own futures' `Future`, which generic code bounded by it is handed.
public enum Polled<Output>: FutureWitness {
    public typealias Value = Future<Output>

    public static func poll(_ future: MutRef<Future<Output>>, _ context: Context) throws(Panic) -> Poll<Output> {
        try future.value.poll(context)
    }
}
