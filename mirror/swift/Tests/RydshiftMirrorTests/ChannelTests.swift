import Dispatch
import class Foundation.Thread
import Testing

@testable import RydshiftMirror

/// Runs `body` on a thread of its own: what waits for it to end.
private func channelThread(_ body: @escaping @Sendable () throws(Panic) -> Void) -> DispatchGroup {
    let group = DispatchGroup()
    group.enter()
    Thread {
        do throws(Panic) {
            try body()
        } catch let panic {
            Issue.record("a channel's thread panicked: \(Swift.String(decoding: panic.message, as: UTF8.self))")
        }
        group.leave()
    }.start()
    return group
}

private func channelValue<Element, Failure>(_ result: RustResult<Element, Failure>) -> Element? {
    if case .ok(let value) = result { return value }
    return nil
}

private func channelError<Element, Failure>(_ result: RustResult<Element, Failure>) -> Failure? {
    if case .err(let error) = result { return error }
    return nil
}

/// What `write` writes, as text.
private func channelText(_ write: @escaping (Formatter) throws(Panic) -> FmtResult) throws -> Swift.String {
    try text(Arguments([placeholder(0)], [Argument { formatter throws(Panic) in try write(formatter) }]))
}

/// The messages a channel's drop dropped, in order.
private final class ChannelDropLog {
    var dropped: [Int32] = []
}

@Test(.stdLocations) func anUnboundedChannelDeliversInOrderUntilItsSendersAreGone() throws {
    let (sender, receiver) = Receiver<UInt32>.channel()
    let producer = channelThread { () throws(Panic) in
        for value in UInt32(0)..<6 { _ = sender.send(value * value) }
        try sender.drop()
    }
    var received: [UInt32] = []
    let items = receiver.iter()
    while let value = try items.next() { received.append(value) }
    producer.wait()
    #expect(received == [0, 1, 4, 9, 16, 25])
    #expect(channelError(receiver.recv()) == RecvError())
    try receiver.drop()
}

@Test(.stdLocations) func aTryReceiveTellsAnEmptyChannelFromAClosedOne() throws {
    let (sender, receiver) = Receiver<Int32>.channel()
    #expect(channelError(receiver.tryRecv()) == .Empty)
    #expect(sender.send(5).isOk)
    let other = sender.cloned()
    try sender.drop()
    #expect(other.send(6).isOk)
    try other.drop()
    let ready = receiver.tryIter()
    #expect(try ready.next() == 5)
    #expect(try ready.next() == 6)
    #expect(try ready.next() == nil)
    #expect(channelError(receiver.tryRecv()) == .Disconnected)
    #expect(try channelText { formatter throws(Panic) in try TryRecvError.Debug.fmt(.Empty, formatter) } == "Empty")
    #expect(
        try channelText { formatter throws(Panic) in try TryRecvError.Display.fmt(.Disconnected, formatter) }
            == "receiving on a closed channel")
    #expect(try channelText { formatter throws(Panic) in try RecvError.Debug.fmt(RecvError(), formatter) } == "RecvError")
    try receiver.drop()
}

@Test(.stdLocations) func aSendToAChannelWithoutItsReceiverGivesTheMessageBack() throws {
    let (sender, receiver) = Receiver<Int32>.channel()
    try receiver.drop()
    guard let error = channelError(sender.send(9)) else {
        Issue.record("a send without a receiver was sent")
        return
    }
    #expect(error._0 == 9)
    #expect(
        try channelText { formatter throws(Panic) in try SendError<Int32>.Debug.fmt(error, formatter) }
            == "SendError { .. }")
    #expect(
        try channelText { formatter throws(Panic) in try SendError<Int32>.Display.fmt(error, formatter) }
            == "sending on a closed channel")
    try sender.drop()
}

@Test(.stdLocations) func aBoundedChannelRefusesATrySendOnceItIsFull() throws {
    let (sender, receiver) = Receiver<Int32>.syncChannel(1)
    #expect(sender.trySend(1).isOk)
    guard case .err(.Full(let refused)) = sender.trySend(2) else {
        Issue.record("a full channel took a message")
        return
    }
    #expect(refused == 2)
    #expect(channelValue(receiver.recv()) == 1)
    try receiver.drop()
    guard case .err(let error) = sender.trySend(3), case .Disconnected(let lost) = error else {
        Issue.record("a channel without its receiver took a message")
        return
    }
    #expect(lost == 3)
    #expect(
        try channelText { formatter throws(Panic) in try TrySendError<Int32>.Debug.fmt(error, formatter) }
            == "TrySendError::Disconnected(..)")
    try sender.drop()
}

@Test(.stdLocations) func aChannelOfNoRoomHandsEachMessageToTheReceiveThatTakesIt() throws {
    let (toEcho, echoReceives) = Receiver<UInt32>.syncChannel(0)
    let (toCaller, callerReceives) = Receiver<UInt32>.syncChannel(0)
    guard case .err(.Full(let unwanted)) = toEcho.trySend(7) else {
        Issue.record("a channel of no room took a message nothing waited for")
        return
    }
    #expect(unwanted == 7)
    let echo = channelThread { () throws(Panic) in
        let items = echoReceives.intoIter()
        while let value = try items.next() {
            if !toCaller.send(value + 1).isOk { break }
        }
        try items.drop()
        try toCaller.drop()
    }
    var value: UInt32 = 0
    for _ in 0..<25 {
        #expect(toEcho.send(value).isOk)
        value = (channelValue(callerReceives.recv()) ?? 0) + 1
    }
    try toEcho.drop()
    echo.wait()
    #expect(value == 50)
    #expect(channelError(callerReceives.recv()) == RecvError())
    try callerReceives.drop()
}

@Test(.stdLocations) func theReceiversDropDropsWhatTheChannelHoldsOldestFirst() throws {
    let log = ChannelDropLog()
    let (sender, receiver) = Receiver<Int32>.channel { (message: Int32) throws(Panic) in log.dropped.append(message) }
    for message in Int32(1)...3 { _ = sender.send(message) }
    #expect(channelValue(receiver.recv()) == 1)
    try sender.drop()
    #expect(log.dropped.isEmpty)
    try receiver.drop()
    #expect(log.dropped == [2, 3])
}

@Test(.stdLocations) func aMessageWhoseDropPanicsLeavesTheRestUndropped() throws {
    let log = ChannelDropLog()
    let (sender, receiver) = Receiver<Int32>.syncChannel(4) { (message: Int32) throws(Panic) in
        log.dropped.append(message)
        if message == 2 { try Panics.raise("dropped badly", at: testPanicLocation) }
    }
    for message in Int32(1)...3 { #expect(sender.trySend(message).isOk) }
    #expect(panicMessage { () throws(Panic) in try receiver.drop() } == "dropped badly")
    #expect(log.dropped == [1, 2])
    #expect(channelError(sender.send(4))?._0 == 4)
    try sender.drop()
}

@Test(.stdLocations) func aTimedReceiveGivesUpOnceItsTimeHasPassed() throws {
    let (sender, receiver) = Receiver<Int32>.channel()
    #expect(channelError(try receiver.recvTimeout(RustDuration.fromMillis(5))) == .Timeout)
    #expect(sender.send(8).isOk)
    #expect(channelValue(try receiver.recvTimeout(RustDuration.ZERO)) == 8)
    try sender.drop()
    #expect(channelError(try receiver.recvTimeout(RustDuration.MAX)) == .Disconnected)
    #expect(
        try channelText { formatter throws(Panic) in try RecvTimeoutError.Display.fmt(.Timeout, formatter) }
            == "timed out waiting on channel")
    #expect(
        try channelText { formatter throws(Panic) in try RecvTimeoutError.Display.fmt(.Disconnected, formatter) }
            == "channel is empty and sending half is closed")
    try receiver.drop()
}
