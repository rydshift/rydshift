/// `mpsc::Receiver<T>`: the one receiver of a channel, which its drop gives up, dropping the
/// messages the channel still holds.
public final class Receiver<T>: @unchecked Sendable {
    // Its one field is a constant; Rust's `Send` bound on `T` is what lets it cross threads.
    let core: ChannelCore<T>

    init(_ core: ChannelCore<T>) {
        self.core = core
    }

    /// `mpsc::channel`: a channel with no bound, of messages `dropMessage` drops where they have a
    /// destructor.
    public static func channel(_ dropMessage: ((T) throws(Panic) -> Void)? = nil) -> (Sender<T>, Receiver<T>) {
        let core = ChannelCore<T>(.list, dropMessage)
        return (Sender(core), Receiver(core))
    }

    /// `mpsc::sync_channel`: a channel of `bound` messages, or, of none, one whose every send
    /// waits for the receive that takes it.
    public static func syncChannel(_ bound: Swift.UInt, _ dropMessage: ((T) throws(Panic) -> Void)? = nil)
        -> (SyncSender<T>, Receiver<T>)
    {
        let core = ChannelCore<T>(bound == 0 ? .zero : .array(bound), dropMessage)
        return (SyncSender(core), Receiver(core))
    }

    /// `Receiver::recv`: waits for a message while a sender is left.
    public func recv() -> RustResult<T, RecvError> {
        switch core.receive(core.waitForever) {
        case .received(let message): return .ok(message)
        // A receive that waits as long as it must ends only with a message or without senders.
        case .disconnected, .unready: return .err(RecvError())
        }
    }

    /// `Receiver::try_recv`.
    public func tryRecv() -> RustResult<T, TryRecvError> {
        switch core.receive(core.waitNever) {
        case .received(let message): return .ok(message)
        case .disconnected: return .err(.Disconnected)
        case .unready: return .err(.Empty)
        }
    }

    /// `Receiver::recv_timeout`: a timeout past what an `Instant` holds waits as `recv` does.
    public func recvTimeout(_ timeout: RustDuration) throws(Panic) -> RustResult<T, RecvTimeoutError> {
        guard let deadline = try Instant.now().checkedAdd(timeout) else {
            switch recv() {
            case .ok(let message): return .ok(message)
            case .err: return .err(.Disconnected)
            }
        }
        switch try core.receive({ () throws(Panic) -> Swift.Bool in try core.waitUntil(deadline) }) {
        case .received(let message): return .ok(message)
        case .disconnected: return .err(.Disconnected)
        case .unready: return .err(.Timeout)
        }
    }

    /// `Receiver::iter`: what `recv` gives, until every sender is gone.
    public func iter() -> ReceiverIter<T> {
        ReceiverIter(self)
    }

    /// `Receiver::try_iter`: what `try_recv` gives, until the channel holds nothing.
    public func tryIter() -> ReceiverTryIter<T> {
        ReceiverTryIter(self)
    }

    /// `IntoIterator::into_iter`: the receiver's own iterator, which drops it.
    public func intoIter() -> ReceiverIntoIter<T> {
        ReceiverIntoIter(self)
    }

    /// The drop: every send that waits ends, and what the channel holds is dropped.
    public func drop() throws(Panic) {
        try core.releaseReceiver()
    }

    public enum Debug: DebugWitness {
        public typealias Value = Receiver<T>

        public static func fmt(_ value: Receiver<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Receiver")).finishNonExhaustive()
        }
    }
}

/// `mpsc::Iter`, which borrows its receiver.
public final class ReceiverIter<T>: Iter<T> {
    let receiver: Receiver<T>

    init(_ receiver: Receiver<T>) {
        self.receiver = receiver
    }

    override public func next() throws(Panic) -> T? {
        if case .ok(let message) = receiver.recv() { return message }
        return nil
    }
}

/// `mpsc::TryIter`, which borrows its receiver.
public final class ReceiverTryIter<T>: Iter<T> {
    let receiver: Receiver<T>

    init(_ receiver: Receiver<T>) {
        self.receiver = receiver
    }

    override public func next() throws(Panic) -> T? {
        if case .ok(let message) = receiver.tryRecv() { return message }
        return nil
    }
}

/// `mpsc::IntoIter`, which owns its receiver and drops it as it drops.
public final class ReceiverIntoIter<T>: Iter<T> {
    let receiver: Receiver<T>

    init(_ receiver: Receiver<T>) {
        self.receiver = receiver
    }

    override public func next() throws(Panic) -> T? {
        if case .ok(let message) = receiver.recv() { return message }
        return nil
    }

    override public func drop() throws(Panic) {
        try receiver.drop()
    }
}

extension Receiver {
    /// `IntoIterator` of a receiver: what `recv` gives until every sender is gone, from an
    /// iterator that owns the receiver and drops it as it drops, and drops by `Glue` the messages
    /// the standard library drops.
    public enum IntoIterator<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = Receiver<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: Receiver<T>) throws(Panic) -> Iter<T> {
            value.intoIter().dropping { (message: T) throws(Panic) in try Glue.drop(message) }
        }

        /// The receiver, as its iterator drops it.
        public static func _dropValue(_ iterable: Receiver<T>) throws(Panic) {
            try intoIter(iterable).drop()
        }
    }

    /// `IntoIterator` of a shared borrow of a receiver: what `recv` gives until every sender is
    /// gone, from an iterator that leaves the receiver to its owner.
    public enum IntoIteratorShared<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == T {
        public typealias Value = Receiver<T>
        public typealias Item = T
        public typealias IntoIter = Iter<T>
        public typealias IntoIterBound0 = Iterating<T>

        public static func intoIter(_ value: Receiver<T>) throws(Panic) -> Iter<T> {
            value.iter().dropping { (message: T) throws(Panic) in try Glue.drop(message) }
        }

        /// A borrow drops nothing of the receiver it borrows.
        public static func _dropValue(_ iterable: Receiver<T>) throws(Panic) {}
    }
}
