import Testing

@testable import RydshiftMirror

/// A generated body's shape: its first state suspends and its second returns or panics.
private final class ExplicitTwoStateMachine: Future<Int32> {
    var events: [Swift.String] = []
    var locations: [Location] = []
    var state = 0
    let panicOnSecondStep: Swift.Bool

    init(panicOnSecondStep: Swift.Bool = false) {
        self.panicOnSecondStep = panicOnSecondStep
        super.init()
    }

    override func step(_ resumed: Resumption) throws(Panic) -> Poll<Int32> {
        if case .dropped = resumed {
            events.append("dropped from \(state)")
            throw Panic.droppedFuture
        }
        locations.append(try resumed.caller())
        switch state {
        case 0:
            events.append("first")
            state = 1
            return .pending
        default:
            events.append("second")
            if panicOnSecondStep {
                throw Panic("machine panic", at: testPanicLocation)
            }
            return .ready(41)
        }
    }
}

private struct InPlaceFutureValue {
    var polls: Int32
    var location: Location?
}

private enum InPlaceFutureWitness: FutureWitness {
    typealias Value = InPlaceFutureValue
    typealias Output = Int32

    static func poll(_ future: MutRef<Value>, _ context: Context) throws(Panic) -> Poll<Int32> {
        var value = future.value
        value.polls += 1
        future.value = value
        if value.polls == 2 {
            throw Panic("in-place panic", at: testPanicLocation)
        }
        return .ready(value.polls)
    }

    static func poll(
        _ future: MutRef<Value>, _ context: Context, at location: Location
    ) throws(Panic) -> Poll<Int32> {
        var value = future.value
        value.location = location
        future.value = value
        return try poll(future, context)
    }
}

private func stateMachinePanic(_ machine: Future<Int32>, at location: Location) -> Panic? {
    do throws(Panic) {
        _ = try machine.poll(Context(fromWaker: Waker.noop), at: location)
        return nil
    } catch let panic {
        return panic
    }
}

private func inPlacePanic(_ future: inout InPlaceFutureValue, at location: Location) -> Panic? {
    do throws(Panic) {
        _ = try InPlaceFutureWitness.pollInPlace(
            &future, Context(fromWaker: Waker.noop), at: location)
        return nil
    } catch let panic {
        return panic
    }
}

@Test(.stdLocations) func aFutureSubclassStepsOncePerPollAndReceivesEachLocation() throws {
    let first = Location(file: "first-machine.rs", line: 1, column: 2)
    let second = Location(file: "second-machine.rs", line: 3, column: 4)
    let machine = ExplicitTwoStateMachine()
    let context = Context(fromWaker: Waker.noop)
    #expect(try machine.poll(context, at: first).isPending)
    #expect(machine.events == ["first"])
    #expect(try machine.poll(context, at: second).readyValue == 41)
    #expect(machine.events == ["first", "second"])
    #expect(machine.locations == [first, second])

    let panic = stateMachinePanic(machine, at: second)
    #expect(panic?.message == Array("`async fn` resumed after completion".utf8))
    #expect(machine.events == ["first", "second"])
}

@Test(.stdLocations) func droppingASuspendedFutureSubclassUnwindsItsSavedState() throws {
    let machine = ExplicitTwoStateMachine()
    let location = Location(file: "drop-machine.rs", line: 5, column: 6)
    #expect(try machine.poll(Context(fromWaker: Waker.noop), at: location).isPending)
    try machine.drop()
    #expect(machine.events == ["first", "dropped from 1"])
}

@Test(.stdLocations) func aPanickingFutureSubclassIsPoisoned() throws {
    let machine = ExplicitTwoStateMachine(panicOnSecondStep: true)
    let location = Location(file: "panic-machine.rs", line: 7, column: 8)
    let context = Context(fromWaker: Waker.noop)
    #expect(try machine.poll(context, at: location).isPending)
    #expect(stateMachinePanic(machine, at: location)?.message == Array("machine panic".utf8))
    let poisoned = stateMachinePanic(machine, at: location)
    #expect(poisoned?.message == Array("`async fn` resumed after panicking".utf8))
    #expect(machine.events == ["first", "second"])
}

@Test(.stdLocations) func aPlaceAndInPlaceFuturePollKeepTheirWrittenValues() throws {
    let place = Place(Int32(3))
    place.value = 8
    #expect(place.value == 8)

    let location = Location(file: "in-place.rs", line: 9, column: 10)
    var future = InPlaceFutureValue(polls: 0, location: nil)
    let polled = try InPlaceFutureWitness.pollInPlace(
        &future, Context(fromWaker: Waker.noop), at: location)
    #expect(polled.readyValue == 1)
    #expect(future.polls == 1)
    #expect(future.location == location)
    let panic = inPlacePanic(&future, at: location)
    #expect(panic?.message == Array("in-place panic".utf8))
    #expect(future.polls == 2)
}
