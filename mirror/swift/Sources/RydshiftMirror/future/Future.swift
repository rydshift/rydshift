// A Rust future: lazy until polled, its body stepped once per `poll` from where it stopped to
// where it next suspends or ends, and unwound from where it stopped when it is dropped suspended.

/// What a suspended body is resumed with: the context of a poll and the location the poll was
/// handed, none where the platform's executor polls it, or the drop of its future, which unwinds
/// it from where it stopped as `Panic.dropped`.
public enum Resumption {
    case polled(Context, Location?)
    case dropped

    /// The poll's context, or, where the future is dropped, the unwinding of the body from where
    /// it stopped.
    @inlinable public func polled() throws(Panic) -> Context {
        switch self {
        case .polled(let context, _): return context
        case .dropped: throw Panic.droppedFuture
        }
    }

    /// The location the poll was handed, which a `#[track_caller]` async body reports as its
    /// caller's. Rust's every poll hands one; the platform's executors stand for no Rust code.
    public func caller() throws(Panic) -> Location {
        switch self {
        case .polled(_, .some(let location)): return location
        case .polled(_, .none):
            fatalError(
                "rydshift: a `#[track_caller]` async body polled by the platform's executor, which hands it no location")
        case .dropped: throw Panic.droppedFuture
        }
    }
}

/// What Rust's async bodies, of an `async fn`, a block or a closure alike, panic with where they
/// are polled after they gave their output, and after they panicked.
private let asyncResumedAfterCompletion = Array("`async fn` resumed after completion".utf8)
private let asyncResumedAfterPanicking = Array("`async fn` resumed after panicking".utf8)
private let readyPolledAfterCompletion = Array("`Ready` polled after completion".utf8)

/// A Rust future backed by a closure or by a generated subclass overriding `step(_:)`. Poll and
/// drop stage transitions, completion checks and panic poisoning belong to this base class.
open class Future<Output> {
    /// Another future moved into this object's stable place.
    private var exchange: Future<Output>?
    /// The old contents of a future whose stable object now holds another.
    private var original: Future<Output>?
    /// Where a future is: not yet polled, polled and not ended, ended, after which a poll panics
    /// with the message it holds and its drop drops nothing, or dropped.
    private enum Stage {
        case unstarted
        case started
        case ended(Ended)
        case dropped
    }

    /// What a poll of a future that has ended panics with: its message and Rust's payload of it.
    struct Ended {
        let message: [UInt8]
        let payload: PanicPayload
    }

    private let body: ((Resumption) throws(Panic) -> Poll<Output>)?
    private let dropUnstarted: (() throws(Panic) -> Void)?
    /// What a poll after the body gave its output panics with, and one after the body panicked;
    /// where there is none, the future goes on, and the next poll runs the body again.
    private let afterCompletion: Ended?
    private let afterPanic: Ended?
    private var stage = Stage.unstarted
    /// The layout of the future a `dyn Future` was made of, given where the program unsizes it.
    var unsizedLayout: RustLayout?

    init(
        _ body: @escaping (Resumption) throws(Panic) -> Poll<Output>,
        dropUnstarted: (() throws(Panic) -> Void)?,
        afterCompletion: Ended?,
        afterPanic: Ended?
    ) {
        self.body = body
        self.dropUnstarted = dropUnstarted
        self.afterCompletion = afterCompletion
        self.afterPanic = afterPanic
    }

    /// An async state machine whose subclass overrides `step(_:)`. The base class owns its poll
    /// stage, including completion and panic poisoning, and asks the override to unwind on drop.
    public init() {
        body = nil
        dropUnstarted = nil
        afterCompletion = Ended(message: asyncResumedAfterCompletion, payload: .literal)
        afterPanic = Ended(message: asyncResumedAfterPanicking, payload: .literal)
    }

    public func replace(with other: Future<Output>) -> Future<Output> {
        let previous: Future<Output>
        if let exchange {
            previous = exchange
        } else {
            previous = Future<Output>()
            previous.original = self
        }
        exchange = other
        return previous
    }

    public func swap(with other: Future<Output>) {
        if self === other { return }
        let previous = replaceableContents()
        let otherPrevious = other.replaceableContents()
        exchange = otherPrevious
        other.exchange = previous
    }

    private func replaceableContents() -> Future<Output> {
        if let exchange { return exchange }
        let previous = Future<Output>()
        previous.original = self
        return previous
    }

    /// The original this proxy stands for, with no exchange of its own while the proxy reaches it.
    private func reachingOriginal() -> (Future<Output>, Future<Output>?) {
        guard let original else {
            fatalError("rydshift: a future proxy without its original")
        }
        let exchange = original.exchange
        original.exchange = nil
        return (original, exchange)
    }

    /// `poll` of the original this proxy stands for, at `location` where Rust code hands one.
    private func pollOriginal(_ context: Context, at location: Location?) throws(Panic) -> Poll<Output> {
        let (original, exchange) = reachingOriginal()
        defer { original.exchange = exchange }
        guard let location else { return try original.poll(context) }
        return try original.poll(context, at: location)
    }

    /// Drops the original this proxy stands for.
    private func dropOriginal() throws(Panic) {
        let (original, exchange) = reachingOriginal()
        defer { original.exchange = exchange }
        try original.drop()
    }

    /// A future of `body`. A body that took values by move drops them itself once it runs;
    /// `dropUnstarted` drops them for a future dropped before its first poll. Once it has ended, by
    /// giving its output or by panicking, a poll panics as one of an `async fn` after completion.
    public convenience init(
        _ body: @escaping (Resumption) throws(Panic) -> Poll<Output>,
        dropUnstarted: (() throws(Panic) -> Void)? = nil
    ) {
        let completed = Ended(message: asyncResumedAfterCompletion, payload: .literal)
        self.init(body, dropUnstarted: dropUnstarted, afterCompletion: completed, afterPanic: completed)
    }

    /// A future of an async body, stepped by `step`, which the body's suspensions replace:
    /// `owned`, what the body took by move, is dropped once the body ends, however it ends, and
    /// for a future dropped before its first poll. A body that panicked has unwound and is
    /// poisoned, as Rust's coroutine is: a poll after it panics, and its drop drops nothing.
    public static func stepping(
        owned: @escaping () throws(Panic) -> Void,
        _ step: @escaping (Resumption) throws(Panic) -> StepEnd<Output>
    ) -> Future<Output> {
        Future(
            { (resumed: Resumption) throws(Panic) -> Poll<Output> in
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
                    try Panics.raise(
                        "internal error: an async body ended a step within a part of it",
                        at: StdLocations.current.library.futurePollAfterEnd)
                }
            },
            dropUnstarted: owned,
            afterCompletion: Ended(message: asyncResumedAfterCompletion, payload: .literal),
            afterPanic: Ended(message: asyncResumedAfterPanicking, payload: .literal)
        )
    }

    /// `future::ready`: ready with `value` when first polled, which a later poll panics at, as
    /// `Option::expect` does, with a `String`; dropped before then, it drops `value` by
    /// `dropping`. Its poll cannot panic.
    public static func ready(_ value: Output, dropping: ((Output) throws(Panic) -> Void)? = nil) -> Future<Output> {
        let dropUnstarted: (() throws(Panic) -> Void)?
        if let dropping {
            dropUnstarted = { () throws(Panic) in try dropping(value) }
        } else {
            dropUnstarted = nil
        }
        return Future(
            { _ throws(Panic) in .ready(value) },
            dropUnstarted: dropUnstarted,
            afterCompletion: Ended(message: readyPolledAfterCompletion, payload: .formatted),
            afterPanic: nil
        )
    }

    /// A future of `value`, of the program's, whose `Future` is `witness`'s, as an executor of the
    /// platform's polls it: each poll polls the value, which `dropping` drops once it is ready or
    /// as a poll panics, as the executor drops what it ran, or with the future.
    public static func polling<Witness: FutureWitness>(
        _ witness: Witness.Type,
        _ value: Witness.Value,
        dropping: @escaping (Witness.Value) throws(Panic) -> Void
    ) -> Future<Output> where Witness.Output == Output {
        var held = value
        var live = true
        let place = MutRef(get: { held }, set: { written in held = written })
        let drop = { () throws(Panic) in
            if live {
                live = false
                try dropping(held)
            }
        }
        return Future({ (resumed: Resumption) throws(Panic) -> Poll<Output> in
            guard case .polled(let context, _) = resumed else {
                try drop()
                return .pending
            }
            let polled: Poll<Output>
            do throws(Panic) {
                polled = try Witness.poll(place, context)
            } catch let panic {
                throw Panics.unwound(panic, drop)
            }
            if polled.isReady {
                try drop()
            }
            return polled
        }, dropUnstarted: drop)
    }

    /// A future of `value`, of the program's, whose `Future` is `witness`'s, as a `Box<dyn Future>`
    /// holds it: each poll polls the value, whatever an earlier poll gave or panicked with, and
    /// `dropping` drops it with the future.
    public static func boxing<Witness: FutureWitness>(
        _ witness: Witness.Type,
        _ value: Witness.Value,
        dropping: @escaping (Witness.Value) throws(Panic) -> Void
    ) -> Future<Output> where Witness.Output == Output {
        var held = value
        let place = MutRef(get: { held }, set: { written in held = written })
        let drop = { () throws(Panic) in try dropping(held) }
        return Future(
            { (resumed: Resumption) throws(Panic) -> Poll<Output> in
                guard case .polled(let context, _) = resumed else {
                    try drop()
                    return .pending
                }
                return try Witness.poll(place, context)
            },
            dropUnstarted: drop,
            afterCompletion: nil,
            afterPanic: nil
        )
    }

    /// A future in an `Rc`'s allocation, polled in its place there and dropped with the
    /// allocation, which the `Rc`s of it before and after the coercion share.
    public static func placing<Witness: FutureWitness>(
        _ witness: Witness.Type,
        _ place: MutRef<Witness.Value>,
        dropping: @escaping (Witness.Value) throws(Panic) -> Void
    ) -> Future<Output> where Witness.Output == Output {
        let drop = { () throws(Panic) in try dropping(place.value) }
        return Future(
            { (resumed: Resumption) throws(Panic) -> Poll<Output> in
                guard case .polled(let context, _) = resumed else {
                    try drop()
                    return .pending
                }
                return try Witness.poll(place, context)
            },
            dropUnstarted: drop,
            afterCompletion: nil,
            afterPanic: nil
        )
    }

    /// A borrowed future, polled in its original place and never dropped by this view.
    public static func lending<Witness: FutureWitness>(
        _ witness: Witness.Type,
        _ value: MutRef<Witness.Value>
    ) -> Future<Output> where Witness.Output == Output {
        Future(
            { (resumed: Resumption) throws(Panic) -> Poll<Output> in
                guard case .polled(let context, _) = resumed else { return .pending }
                return try Witness.poll(value, context)
            },
            dropUnstarted: nil,
            afterCompletion: nil,
            afterPanic: nil
        )
    }

    /// A shared future reference, which valid Rust can hold but cannot poll or drop.
    public static func observing<Held>(_ value: Held) -> Future<Output> {
        _ = value
        return Future(
            { (resumed: Resumption) throws(Panic) -> Poll<Output> in
                guard case .polled = resumed else { return .pending }
                fatalError("rydshift: a shared future reference was polled")
            },
            dropUnstarted: nil,
            afterCompletion: nil,
            afterPanic: nil
        )
    }

    /// `Future::poll` as the platform's executor calls it, which hands no location.
    public func poll(_ context: Context) throws(Panic) -> Poll<Output> {
        if original != nil { return try pollOriginal(context, at: nil) }
        if let exchange { return try exchange.poll(context) }
        return try resume(.polled(context, nil))
    }

    /// `Future::poll` as Rust code calls it, handing `location`.
    public func poll(_ context: Context, at location: Location) throws(Panic) -> Poll<Output> {
        if original != nil { return try pollOriginal(context, at: location) }
        if let exchange { return try exchange.poll(context, at: location) }
        return try resume(.polled(context, location))
    }

    /// Steps a generated async state machine from its saved state. A subclass overrides this one
    /// method; closure-backed futures use the body they were initialized with.
    open func step(_ resumed: Resumption) throws(Panic) -> Poll<Output> {
        guard let body else {
            fatalError("rydshift: a future with no body that steps none of its own")
        }
        return try body(resumed)
    }

    /// The body stepped to where it next suspends, or to its end.
    private func resume(_ resumed: Resumption) throws(Panic) -> Poll<Output> {
        switch stage {
        case .unstarted, .started:
            break
        case .ended(let ended):
            try Panics.raise(bytes: ended.message, ended.payload, at: StdLocations.current.library.futurePollAfterEnd)
        case .dropped:
            fatalError("rydshift: a future polled after its runtime object was dropped")
        }
        stage = .started
        let polled: Poll<Output>
        do {
            polled = try step(resumed)
        } catch let panic {
            // A body that panicked has unwound: nothing of it is left to drop.
            if let afterPanic {
                stage = .ended(afterPanic)
            }
            throw panic
        }
        if polled.isReady, let afterCompletion {
            stage = .ended(afterCompletion)
        }
        return polled
    }

    /// Gives the future what `glue` drops, once its body ends, however it ends, or after what it
    /// took where it is dropped before then. Says whether the future is not yet polled, as one
    /// that is takes nothing more.
    func holdUnpolled(_ glue: @escaping () throws(Panic) -> Void) -> Bool {
        guard case .unstarted = stage else { return false }
        let inner = replaceableContents()
        let dropped = { () throws(Panic) in
            do throws(Panic) {
                try inner.drop()
            } catch let panic {
                throw Panics.unwound(panic, glue)
            }
            try glue()
        }
        let completed = Ended(message: asyncResumedAfterCompletion, payload: .literal)
        exchange = Future(
            { (resumed: Resumption) throws(Panic) -> Poll<Output> in
                guard case .polled(let context, let location) = resumed else {
                    try dropped()
                    return .pending
                }
                let polled: Poll<Output>
                do throws(Panic) {
                    if let location {
                        polled = try inner.poll(context, at: location)
                    } else {
                        polled = try inner.poll(context)
                    }
                } catch let panic {
                    throw Panics.unwound(panic, glue)
                }
                if polled.isReady { try glue() }
                return polled
            },
            dropUnstarted: dropped,
            afterCompletion: completed,
            afterPanic: Ended(message: asyncResumedAfterPanicking, payload: .literal)
        )
        return true
    }

    /// Drops the future. One that has ended holds nothing, one that never started drops what it
    /// took, and one that is started unwinds from where it stopped, which drops what was alive
    /// there: a destructor that panics there panics out of the drop.
    public func drop() throws(Panic) {
        if original != nil {
            try dropOriginal()
            return
        }
        if let exchange {
            self.exchange = nil
            try exchange.drop()
            return
        }
        switch stage {
        case .ended, .dropped:
            stage = .dropped
        case .unstarted:
            stage = .dropped
            if body == nil {
                do {
                    _ = try step(.dropped)
                } catch let panic {
                    if !panic.dropped {
                        throw panic
                    }
                }
            } else {
                try dropUnstarted?()
            }
        case .started:
            stage = .dropped
            do {
                _ = try step(.dropped)
            } catch let panic {
                if !panic.dropped {
                    throw panic
                }
            }
        }
    }
}

/// The impl of `Future` of a type of the program's: its `poll`, on the pinned value, which a pin
/// of a `&mut` is. Generic code hands the location of its call, which only the runtime's own
/// future, an async body's, reads.
public protocol FutureWitness {
    associatedtype Value
    associatedtype Output
    static func poll(_ future: MutRef<Value>, _ context: Context) throws(Panic) -> Poll<Output>
    static func poll(_ future: MutRef<Value>, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
    static func pollInPlace(_ future: inout Value, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
}

extension FutureWitness {
    /// A program's own `poll` takes no location.
    public static func poll(_ future: MutRef<Value>, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
    {
        try poll(future, context)
    }

    /// Polls a value in its place, writing back every change even where its poll panics.
    public static func pollInPlace(
        _ future: inout Value, _ context: Context, at location: Location
    ) throws(Panic) -> Poll<Output> {
        let place = Place(future)
        defer { future = place.value }
        return try poll(
            MutRef(get: { place.value }, set: { written in place.value = written }),
            context,
            at: location)
    }
}

/// The runtime's own futures' `Future`, which generic code bounded by it is handed.
public enum Polled<Output>: FutureWitness {
    public typealias Value = Future<Output>

    public static func poll(_ future: MutRef<Future<Output>>, _ context: Context) throws(Panic) -> Poll<Output> {
        try future.value.poll(context)
    }

    public static func poll(_ future: MutRef<Future<Output>>, _ context: Context, at location: Location) throws(Panic)
        -> Poll<Output>
    {
        try future.value.poll(context, at: location)
    }
}
