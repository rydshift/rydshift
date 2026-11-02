import Testing

@testable import RydshiftMirror

/// A future whose body records the location each poll handed it, ready on its second poll.
private func recording(_ seen: SeenLocations) -> Future<Int32> {
    Future { (resumed: Resumption) throws(Panic) -> Poll<Int32> in
        seen.locations.append(try resumed.caller())
        return seen.locations.count == 2 ? .ready(7) : .pending
    }
}

private final class SeenLocations {
    var locations: [Location] = []
}

/// What a program's own `poll` gives: its value, ready.
private enum Given: FutureWitness {
    typealias Value = Int32
    typealias Output = Int32

    static func poll(_ future: MutRef<Int32>, _ context: Context) throws(Panic) -> Poll<Int32> {
        .ready(future.value)
    }
}

@Test(.stdLocations) func eachPollHandsTheBodyItsOwnLocation() throws {
    let first = Location(file: "first.rs", line: 1, column: 2)
    let second = Location(file: "second.rs", line: 3, column: 4)
    let seen = SeenLocations()
    let future = recording(seen)
    let context = Context(fromWaker: Waker.noop)
    #expect(try future.poll(context, at: first).isPending)
    #expect(try future.poll(context, at: second).readyValue == 7)
    #expect(seen.locations == [first, second])
}

@Test(.stdLocations) func theRuntimeFuturesWitnessHandsOnTheLocation() throws {
    let location = Location(file: "generic.rs", line: 5, column: 6)
    let seen = SeenLocations()
    var future = recording(seen)
    let held = MutRef(get: { future }, set: { written in future = written })
    let context = Context(fromWaker: Waker.noop)
    #expect(try Polled<Int32>.poll(held, context, at: location).isPending)
    #expect(seen.locations == [location])
}

@Test(.stdLocations) func aProgramsOwnPollIgnoresTheLocation() throws {
    var value: Int32 = 9
    let held = MutRef(get: { value }, set: { written in value = written })
    let location = Location(file: "generic.rs", line: 5, column: 6)
    #expect(try Given.poll(held, Context(fromWaker: Waker.noop), at: location).readyValue == 9)
}

@Test(.stdLocations) func aTrackedBodyThePlatformPollsEndsTheProcess() async {
    let ended = await #expect(processExitsWith: .failure, observing: [\.standardErrorContent]) {
        let future = recording(SeenLocations())
        _ = try future.poll(Context(fromWaker: Waker.noop))
    }
    #expect(endedWith(ended, "polled by the platform's executor, which hands it no location"))
}
