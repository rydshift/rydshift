/// How long a send or a receive waits for the channel to change: not at all, or as long as it must.
enum ChannelWait {
    case never
    case forever
}

/// What a sender or the receiver reaches its channel through: the channel's core, or, for one that
/// crosses a call to generic code holding its messages otherwise, the caller's end, each message
/// crossed back as it is sent and crossed as it is received. The counts and the messages the
/// channel drops stay the core's.
struct ChannelEnd<Element> {
    let send: (Element, ChannelWait) -> Sent<Element>
    let receive: (ChannelWait) -> Received<Element>
    let receiveUntil: (Instant) throws(Panic) -> Received<Element>
    let acquireSender: () -> Void
    let releaseSender: () -> Void
    let releaseReceiver: () throws(Panic) -> Void

    init(
        send: @escaping (Element, ChannelWait) -> Sent<Element>,
        receive: @escaping (ChannelWait) -> Received<Element>,
        receiveUntil: @escaping (Instant) throws(Panic) -> Received<Element>,
        acquireSender: @escaping () -> Void,
        releaseSender: @escaping () -> Void,
        releaseReceiver: @escaping () throws(Panic) -> Void
    ) {
        self.send = send
        self.receive = receive
        self.receiveUntil = receiveUntil
        self.acquireSender = acquireSender
        self.releaseSender = releaseSender
        self.releaseReceiver = releaseReceiver
    }

    /// The end of `core`'s channel.
    init(_ core: ChannelCore<Element>) {
        self.init(
            send: { (message: Element, wait: ChannelWait) -> Sent<Element> in
                switch wait {
                case .never: core.send(message, core.waitNever)
                case .forever: core.send(message, core.waitForever)
                }
            },
            receive: { (wait: ChannelWait) -> Received<Element> in
                switch wait {
                case .never: core.receive(core.waitNever)
                case .forever: core.receive(core.waitForever)
                }
            },
            receiveUntil: { (deadline: Instant) throws(Panic) -> Received<Element> in
                try core.receive({ () throws(Panic) -> Swift.Bool in try core.waitUntil(deadline) })
            },
            acquireSender: core.acquireSender,
            releaseSender: core.releaseSender,
            releaseReceiver: core.releaseReceiver)
    }

    /// This end as the other side of a generic call holds it: what it sends crossed back by
    /// `back`, and what it receives or is given back crossed by `toward`.
    func crossed<Other>(_ toward: @escaping (Element) -> Other, _ back: @escaping (Other) -> Element) -> ChannelEnd<Other> {
        let original = self
        return ChannelEnd<Other>(
            send: { (message: Other, wait: ChannelWait) -> Sent<Other> in
                original.send(back(message), wait).crossed(toward)
            },
            receive: { (wait: ChannelWait) -> Received<Other> in original.receive(wait).crossed(toward) },
            receiveUntil: { (deadline: Instant) throws(Panic) -> Received<Other> in
                try original.receiveUntil(deadline).crossed(toward)
            },
            acquireSender: original.acquireSender,
            releaseSender: original.releaseSender,
            releaseReceiver: original.releaseReceiver)
    }
}

extension Sent {
    /// The message given back, crossed by `toward`.
    func crossed<Other>(_ toward: (Element) -> Other) -> Sent<Other> {
        switch self {
        case .sent: .sent
        case .disconnected(let message): .disconnected(toward(message))
        case .unready(let message): .unready(toward(message))
        }
    }
}

extension Received {
    /// The message received, crossed by `toward`.
    func crossed<Other>(_ toward: (Element) -> Other) -> Received<Other> {
        switch self {
        case .received(let message): .received(toward(message))
        case .disconnected: .disconnected
        case .unready: .unready
        }
    }
}

extension Sender {
    /// `Sender<T>` as generic code that holds its messages otherwise holds it: a sender of the
    /// same channel, which counts as this one, and sends each message crossed back by `back`.
    public func crossed<Other>(_ toward: @escaping (Element) -> Other, _ back: @escaping (Other) -> Element) -> Sender<Other> {
        Sender<Other>(end.crossed(toward, back))
    }
}

extension SyncSender {
    /// `SyncSender<T>` as generic code that holds its messages otherwise holds it.
    public func crossed<Other>(_ toward: @escaping (Element) -> Other, _ back: @escaping (Other) -> Element) -> SyncSender<Other> {
        SyncSender<Other>(end.crossed(toward, back))
    }
}

extension Receiver {
    /// `Receiver<T>` as generic code that holds its messages otherwise holds it: the receiver of
    /// the same channel, each message it receives crossed by `toward`.
    public func crossed<Other>(_ toward: @escaping (Element) -> Other, _ back: @escaping (Other) -> Element) -> Receiver<Other> {
        Receiver<Other>(end.crossed(toward, back))
    }
}
