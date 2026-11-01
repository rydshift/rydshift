import Testing

@testable import RydshiftMirror

/// What the messages of one test dropped, in order.
private final class ReceivedLog {
    var dropped: [Int32] = []
}

/// A message whose drop writes its value into its test's log.
private final class ReceivedMark {
    let value: Int32
    let log: ReceivedLog

    init(_ value: Int32, _ log: ReceivedLog) {
        self.value = value
        self.log = log
    }
}

/// The glue of a `ReceivedMark`, as generic code is handed it.
private enum ReceivedMarkGlue: DropGlue {
    static func drop(_ value: ReceivedMark) throws(Panic) { value.log.dropped.append(value.value) }
}

@Test func aReceiverGivenUpDropsWhatItsConsumerPassesOverThenItself() throws {
    let log = ReceivedLog()
    let (sender, receiver) = Receiver<ReceivedMark>.channel { (message: ReceivedMark) throws(Panic) in
        try ReceivedMarkGlue.drop(message)
    }
    for value in Int32(1)...3 { #expect(sender.send(ReceivedMark(value, log)).isOk) }
    try sender.drop()
    typealias Made = Receiver<ReceivedMark>.IntoIterator<ReceivedMarkGlue>
    let iterator = try Made.intoIter(receiver)
    #expect(try Made.IntoIterBound0.count(iterator) == 3)
    #expect(log.dropped == [1, 2, 3])
    try Made._dropIntoIter(iterator)
    #expect(log.dropped == [1, 2, 3])
}

@Test func aReceiverGivenUpDisconnectsItsChannelWhereItsIteratorDropsEarly() throws {
    let log = ReceivedLog()
    let (sender, receiver) = Receiver<Int32>.channel { (message: Int32) throws(Panic) in
        log.dropped.append(message)
    }
    #expect(sender.send(1).isOk)
    #expect(sender.send(2).isOk)
    typealias Made = Receiver<Int32>.IntoIterator<NoGlue<Int32>>
    let iterator = try Made.intoIter(receiver)
    #expect(try iterator.next() == 1)
    try Made._dropIntoIter(iterator)
    #expect(log.dropped == [2])
    #expect(sender.send(3).isErr)
    try sender.drop()
}

@Test func aBorrowedReceiverLeavesItsChannelToItsOwner() throws {
    let (sender, receiver) = Receiver<Int32>.channel()
    #expect(sender.send(4).isOk)
    #expect(sender.send(5).isOk)
    typealias Lent = Receiver<Int32>.IntoIteratorShared<NoGlue<Int32>>
    let iterator = try Lent.intoIter(receiver)
    #expect(try iterator.next() == 4)
    try Lent._dropIntoIter(iterator)
    #expect(sender.send(6).isOk)
    try sender.drop()
    let rest = try Lent.intoIter(receiver)
    #expect(try rest.next() == 5)
    #expect(try rest.next() == 6)
    #expect(try rest.next() == nil)
    try receiver.drop()
}
