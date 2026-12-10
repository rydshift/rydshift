/// `mpsc::Receiver<T>`: the one receiver of a channel, which its drop gives up, dropping the
/// messages the channel still holds.
public final class Receiver<Element>: @unchecked Sendable {
    // Its one field is a constant; Rust's `Send` bound on `T` is what lets it cross threads.
    let end: ChannelEnd<Element>

    init(_ end: ChannelEnd<Element>) {
        self.end = end
    }

    /// `mpsc::channel`: a channel with no bound, of messages `dropMessage` drops where they have a
    /// destructor.
    public static func channel(_ dropMessage: ((Element) throws(Panic) -> Void)? = nil) -> (Sender<Element>, Receiver<Element>) {
        let core = ChannelCore<Element>(.list, dropMessage)
        return (Sender(ChannelEnd(core)), Receiver(ChannelEnd(core)))
    }

    /// `mpsc::sync_channel`: a channel of `bound` messages, or, of none, one whose every send
    /// waits for the receive that takes it.
    public static func syncChannel(_ bound: Swift.UInt, _ dropMessage: ((Element) throws(Panic) -> Void)? = nil)
        -> (SyncSender<Element>, Receiver<Element>)
    {
        let core = ChannelCore<Element>(bound == 0 ? .zero : .array(bound), dropMessage)
        return (SyncSender(ChannelEnd(core)), Receiver(ChannelEnd(core)))
    }

    /// `Receiver::recv`: waits for a message while a sender is left.
    public func recv() -> RustResult<Element, RecvError> {
        switch end.receive(.forever) {
        case .received(let message): return .ok(message)
        // A receive that waits as long as it must ends only with a message or without senders.
        case .disconnected, .unready: return .err(RecvError())
        }
    }

    /// `Receiver::try_recv`.
    public func tryRecv() -> RustResult<Element, TryRecvError> {
        switch end.receive(.never) {
        case .received(let message): return .ok(message)
        case .disconnected: return .err(.Disconnected)
        case .unready: return .err(.Empty)
        }
    }

    /// `Receiver::recv_timeout`: a timeout past what an `Instant` holds waits as `recv` does.
    public func recvTimeout(_ timeout: RustDuration) throws(Panic) -> RustResult<Element, RecvTimeoutError> {
        guard let deadline = try Instant.now().checkedAdd(timeout) else {
            switch recv() {
            case .ok(let message): return .ok(message)
            case .err: return .err(.Disconnected)
            }
        }
        switch try end.receiveUntil(deadline) {
        case .received(let message): return .ok(message)
        case .disconnected: return .err(.Disconnected)
        case .unready: return .err(.Timeout)
        }
    }

    /// `Receiver::iter`: what `recv` gives, until every sender is gone.
    public func iter() -> ReceiverIter<Element> {
        ReceiverIter(self)
    }

    /// `Receiver::try_iter`: what `try_recv` gives, until the channel holds nothing.
    public func tryIter() -> ReceiverTryIter<Element> {
        ReceiverTryIter(self)
    }

    /// `IntoIterator::into_iter`: the receiver's own iterator, which drops it.
    public func intoIter() -> ReceiverIntoIter<Element> {
        ReceiverIntoIter(self)
    }

    /// The drop: every send that waits ends, and what the channel holds is dropped.
    public func drop() throws(Panic) {
        try end.releaseReceiver()
    }

    public enum Debug: DebugWitness {
        public typealias Value = Receiver<Element>

        public static func fmt(_ value: Receiver<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Receiver")).finishNonExhaustive()
        }
    }
}

/// `mpsc::Iter`, which borrows its receiver.
public final class ReceiverIter<Element>: Iter<Element> {
    let receiver: Receiver<Element>

    init(_ receiver: Receiver<Element>) {
        self.receiver = receiver
    }

    override func nextImpl() throws(Panic) -> Element? {
        if case .ok(let message) = receiver.recv() { return message }
        return nil
    }
}

/// `mpsc::TryIter`, which borrows its receiver.
public final class ReceiverTryIter<Element>: Iter<Element> {
    let receiver: Receiver<Element>

    init(_ receiver: Receiver<Element>) {
        self.receiver = receiver
    }

    override func nextImpl() throws(Panic) -> Element? {
        if case .ok(let message) = receiver.tryRecv() { return message }
        return nil
    }
}

/// `mpsc::IntoIter`, which owns its receiver and drops it as it drops.
public final class ReceiverIntoIter<Element>: Iter<Element> {
    let receiver: Receiver<Element>

    init(_ receiver: Receiver<Element>) {
        self.receiver = receiver
    }

    override func nextImpl() throws(Panic) -> Element? {
        if case .ok(let message) = receiver.recv() { return message }
        return nil
    }

    override func dropImpl() throws(Panic) {
        try receiver.drop()
    }
}

extension Receiver {
    /// `IntoIterator` of a receiver: what `recv` gives until every sender is gone, from an
    /// iterator that owns the receiver and drops it as it drops, and drops by `Glue` the messages
    /// the standard library drops.
    public enum IntoIterator<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Element {
        public typealias Value = Receiver<Element>
        public typealias Item = Element
        public typealias IntoIter = Iter<Element>
        public typealias IntoIterBound0 = Iterating<Element>

        public static func intoIter(_ value: Receiver<Element>) throws(Panic) -> Iter<Element> {
            value.intoIter().dropping { (message: Element) throws(Panic) in try Glue.drop(message) }
        }

        /// The receiver, as its iterator drops it.
        public static func _dropValue(_ iterable: Receiver<Element>) throws(Panic) {
            try intoIter(iterable).drop()
        }
    }

    /// `IntoIterator` of a shared borrow of a receiver: what `recv` gives until every sender is
    /// gone, from an iterator that leaves the receiver to its owner.
    public enum IntoIteratorShared<Glue: DropGlue>: IntoIteratorWitness where Glue.Value == Element {
        public typealias Value = Receiver<Element>
        public typealias Item = Element
        public typealias IntoIter = Iter<Element>
        public typealias IntoIterBound0 = Iterating<Element>

        public static func intoIter(_ value: Receiver<Element>) throws(Panic) -> Iter<Element> {
            value.iter().dropping { (message: Element) throws(Panic) in try Glue.drop(message) }
        }

        /// A borrow drops nothing of the receiver it borrows.
        public static func _dropValue(_ iterable: Receiver<Element>) throws(Panic) {}
    }
}
