/// What a channel of Rust's `mpmc` holds, which its senders and its receiver share: an unbounded
/// list, an array of a bound, or no room at all, where each send waits for the receive that takes
/// its message. Its senders and receivers are counted as Rust's `counter` counts them.
final class ChannelCore<Element>: @unchecked Sendable {
    // Every field but the constants is read and written only with `monitor`'s lock held; Rust's
    // `Send` bound on what a channel carries is what lets its messages cross threads.

    enum Flavor {
        case list
        case array(Swift.UInt)
        case zero
    }

    let flavor: Flavor
    let monitor = Monitor()
    /// The drop of a message, where messages have a destructor: what the last receiver's drop
    /// runs on those it still holds.
    let dropMessage: ((Element) throws(Panic) -> Void)?
    var queue = MessageQueue<Element>()
    /// The senders of a channel of no room waiting for a receive, first come first.
    var offers: [Offer<Element>] = []
    /// The receivers of a channel of no room waiting for a send, first come first.
    var slots: [Slot<Element>] = []
    var senders: Swift.UInt = 1
    var receivers: Swift.UInt = 1
    var sendersGone = false
    var receiversGone = false

    init(_ flavor: Flavor, _ dropMessage: ((Element) throws(Panic) -> Void)?) {
        self.flavor = flavor
        self.dropMessage = dropMessage
    }

    /// Waits for another thread to change the channel, with the lock held: whether to look again.
    func waitForever() -> Swift.Bool {
        monitor.wait()
        return true
    }

    /// A try's wait, which gives up at once.
    func waitNever() -> Swift.Bool {
        false
    }

    /// Waits until `deadline` at most: whether to look again, which once it has passed is not,
    /// as Rust's channels give up once `Instant::now() >= deadline`.
    func waitUntil(_ deadline: Instant) throws(Panic) -> Swift.Bool {
        let now = try Instant.now()
        guard let left = deadline.checkedDurationSince(now), !left.isZero() else { return false }
        _ = monitor.wait(for: left)
        return true
    }

    /// Sends `message`, waiting by `wait` while it cannot: a list never waits, an array while it
    /// is full, and a channel of no room until a receive takes the message.
    func send<Failure: Error>(_ message: Element, _ wait: () throws(Failure) -> Swift.Bool) throws(Failure) -> Sent<Element> {
        try monitor.locked { () throws(Failure) -> Sent<Element> in
            switch flavor {
            case .list:
                if receiversGone { return .disconnected(message) }
                queue.push(message)
                monitor.notifyAll()
                return .sent
            case .array(let capacity):
                while true {
                    if receiversGone { return .disconnected(message) }
                    if queue.count < capacity {
                        queue.push(message)
                        monitor.notifyAll()
                        return .sent
                    }
                    if !(try wait()) { return .unready(message) }
                }
            case .zero:
                return try offered(message, wait)
            }
        }
    }

    /// A send of no room: to the receiver that has waited longest, or offered until one takes it.
    func offered<Failure: Error>(_ message: Element, _ wait: () throws(Failure) -> Swift.Bool) throws(Failure) -> Sent<Element> {
        if !slots.isEmpty {
            let slot = slots.removeFirst()
            slot.message = message
            monitor.notifyAll()
            return .sent
        }
        if receiversGone { return .disconnected(message) }
        let offer = Offer(message)
        offers.append(offer)
        while true {
            if offer.taken { return .sent }
            if receiversGone {
                withdraw(offer)
                return .disconnected(message)
            }
            let again: Swift.Bool
            do throws(Failure) {
                again = try wait()
            } catch {
                withdraw(offer)
                throw error
            }
            if !again {
                withdraw(offer)
                return .unready(message)
            }
        }
    }

    func withdraw(_ offer: Offer<Element>) {
        offers.removeAll { (waiting: Offer<Element>) in waiting === offer }
    }

    /// Receives the oldest message, waiting by `wait` while there is none and a sender is left.
    func receive<Failure: Error>(_ wait: () throws(Failure) -> Swift.Bool) throws(Failure) -> Received<Element> {
        try monitor.locked { () throws(Failure) -> Received<Element> in
            switch flavor {
            case .list, .array:
                while true {
                    if let message = queue.pop() {
                        // A send waiting for room may go on.
                        monitor.notifyAll()
                        return .received(message)
                    }
                    if sendersGone { return .disconnected }
                    if !(try wait()) { return .unready }
                }
            case .zero:
                return try met(wait)
            }
        }
    }

    /// A receive of no room: the message the sender that has waited longest offers, or one a send
    /// hands it while it waits.
    func met<Failure: Error>(_ wait: () throws(Failure) -> Swift.Bool) throws(Failure) -> Received<Element> {
        if !offers.isEmpty {
            let offer = offers.removeFirst()
            offer.taken = true
            monitor.notifyAll()
            return .received(offer.message)
        }
        if sendersGone { return .disconnected }
        let slot = Slot<Element>()
        slots.append(slot)
        while true {
            if let message = slot.message { return .received(message) }
            if sendersGone {
                withdraw(slot)
                return .disconnected
            }
            let again: Swift.Bool
            do throws(Failure) {
                again = try wait()
            } catch {
                withdraw(slot)
                throw error
            }
            if !again {
                withdraw(slot)
                return .unready
            }
        }
    }

    func withdraw(_ slot: Slot<Element>) {
        slots.removeAll { (waiting: Slot<Element>) in waiting === slot }
    }

    /// A sender cloned.
    func acquireSender() {
        monitor.locked { senders += 1 }
    }

    /// A sender dropped: once none is left, every receive that waits ends.
    func releaseSender() {
        monitor.locked { () -> Void in
            senders -= 1
            if senders == 0 {
                sendersGone = true
                monitor.notifyAll()
            }
        }
    }

    /// The receiver dropped: once none is left, every send that waits ends, and the messages the
    /// channel holds are dropped, oldest first. One whose drop panics leaves the rest undropped, as
    /// Rust's loop over them does.
    func releaseReceiver() throws(Panic) {
        let discarded = monitor.locked { () -> [Element] in
            receivers -= 1
            guard receivers == 0 else { return [] }
            receiversGone = true
            monitor.notifyAll()
            return queue.takeAll()
        }
        guard let dropMessage else { return }
        for message in discarded {
            try dropMessage(message)
        }
    }
}

/// The messages of a list or an array, oldest first: those taken from the back are reversed into
/// the front once it is empty, so each is moved once.
struct MessageQueue<Element> {
    var front: [Element] = []
    var back: [Element] = []

    var count: Swift.UInt { Swift.UInt(front.count + back.count) }

    mutating func push(_ message: Element) {
        back.append(message)
    }

    mutating func pop() -> Element? {
        if front.isEmpty {
            front = Array(back.reversed())
            back.removeAll()
        }
        return front.popLast()
    }

    /// Every message, oldest first, leaving none.
    mutating func takeAll() -> [Element] {
        let all = Array(front.reversed()) + back
        front.removeAll()
        back.removeAll()
        return all
    }
}

/// A message a sender of a channel of no room offers, and whether a receive took it.
final class Offer<Element> {
    let message: Element
    var taken = false

    init(_ message: Element) {
        self.message = message
    }
}

/// Where a send hands a receiver of a channel of no room its message.
final class Slot<Element> {
    var message: Element?
}

/// How a send ended: with the message given back where it was not sent.
enum Sent<Element> {
    case sent
    /// The receiver is gone.
    case disconnected(Element)
    /// The channel had no room, and the send stopped waiting for some.
    case unready(Element)
}

/// How a receive ended.
enum Received<Element> {
    case received(Element)
    /// Every sender is gone, and nothing is left to receive.
    case disconnected
    /// Nothing came, and the receive stopped waiting.
    case unready
}
