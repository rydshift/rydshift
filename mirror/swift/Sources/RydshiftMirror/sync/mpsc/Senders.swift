/// `mpsc::Sender<T>`: a sender of a channel with no bound, whose sends never wait. Each Rust value
/// of one is an object of its own, which its drop gives up.
public final class Sender<T>: @unchecked Sendable {
    // Its one field is a constant; Rust's `Send` bound on `T` is what lets it cross threads.
    let core: ChannelCore<T>

    init(_ core: ChannelCore<T>) {
        self.core = core
    }

    /// `Sender::send`: the message given back where the receiver is gone.
    public func send(_ message: T) -> RustResult<(), SendError<T>> {
        switch core.send(message, core.waitNever) {
        case .sent: return .ok(())
        // A list always has room, so a send only fails where nothing will receive.
        case .disconnected(let message), .unready(let message): return .err(SendError(message))
        }
    }

    /// `Clone::clone`: another sender of the channel.
    public func cloned() -> Sender<T> {
        core.acquireSender()
        return Sender(core)
    }

    /// The drop: once no sender is left, a receive that waits ends.
    public func drop() throws(Panic) {
        core.releaseSender()
    }

    public enum Clone: CloneWitness {
        public typealias Value = Sender<T>

        public static func clone(_ value: Sender<T>, at location: Location) throws(Panic) -> Sender<T> { value.cloned() }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Sender<T>

        public static func fmt(_ value: Sender<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("Sender")).finishNonExhaustive()
        }
    }
}

/// `mpsc::SyncSender<T>`: a sender of a channel of a bound, whose sends wait for room, or, of no
/// room, for the receive that takes each message.
public final class SyncSender<T>: @unchecked Sendable {
    // Its one field is a constant; Rust's `Send` bound on `T` is what lets it cross threads.
    let core: ChannelCore<T>

    init(_ core: ChannelCore<T>) {
        self.core = core
    }

    /// `SyncSender::send`: waits as long as it must, and gives the message back where the
    /// receiver is gone.
    public func send(_ message: T) -> RustResult<(), SendError<T>> {
        switch core.send(message, core.waitForever) {
        case .sent: return .ok(())
        // A send that waits as long as it must is never given up.
        case .disconnected(let message), .unready(let message): return .err(SendError(message))
        }
    }

    /// `SyncSender::try_send`: the message given back where the channel has no room for it now.
    public func trySend(_ message: T) -> RustResult<(), TrySendError<T>> {
        switch core.send(message, core.waitNever) {
        case .sent: return .ok(())
        case .disconnected(let message): return .err(.Disconnected(message))
        case .unready(let message): return .err(.Full(message))
        }
    }

    /// `Clone::clone`: another sender of the channel.
    public func cloned() -> SyncSender<T> {
        core.acquireSender()
        return SyncSender(core)
    }

    /// The drop: once no sender is left, a receive that waits ends.
    public func drop() throws(Panic) {
        core.releaseSender()
    }

    public enum Clone: CloneWitness {
        public typealias Value = SyncSender<T>

        public static func clone(_ value: SyncSender<T>, at location: Location) throws(Panic) -> SyncSender<T> { value.cloned() }
    }

    public enum Debug: DebugWitness {
        public typealias Value = SyncSender<T>

        public static func fmt(_ value: SyncSender<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("SyncSender")).finishNonExhaustive()
        }
    }
}
