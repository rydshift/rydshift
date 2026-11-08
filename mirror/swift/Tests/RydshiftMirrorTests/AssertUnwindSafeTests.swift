import Testing

@testable import RydshiftMirror

private enum AssertedFutureWitness: FutureWitness {
    struct Value {
        var polls: Int32
    }

    typealias Output = Int32

    static func poll(_ future: MutRef<Value>, _ context: Context) throws(Panic) -> Poll<Int32> {
        var value = future.value
        value.polls += 1
        future.value = value
        return .ready(value.polls)
    }
}

@Test(.stdLocations) func assertUnwindSafeForwardsItsValueImpls() throws {
    let debugged = Argument { formatter throws(Panic) in
        try AssertUnwindSafe<Int32>.Debug<Integer<Int32>.Debug>.fmt(
            AssertUnwindSafe(7), formatter)
    }
    #expect(try text(Arguments([placeholder(0)], [debugged])) == "AssertUnwindSafe(7)")
    #expect(
        try AssertUnwindSafe<Int32>.Default<Integer<Int32>.Default>.default()._0 == 0)
    #expect(try AssertUnwindSafe<Int32>.Deref.deref(AssertUnwindSafe(4)) == 4)
}

@Test func assertUnwindSafeLendsItsField() throws {
    var wrapper = AssertUnwindSafe(Int32(3))
    let place = MutRef(
        get: { wrapper },
        set: { written in wrapper = written })
    let field = try AssertUnwindSafe<Int32>.DerefMut.derefMut(place)
    field.value = 9
    #expect(wrapper._0 == 9)
}

@Test func assertedFunctionWitnessesKeepTypedThrowsOutOfGenericArguments() throws {
    var callable = RydshiftMirror.Owning<Int32, Int32>(
        { (value: Int32) throws(Panic) in value + 1 }, drop: nil)
    #expect(
        try AssertUnwindSafeFunctionDeref<Int32, Int32>.deref(callable).call(4) == 5)
    let place = MutRef(
        get: { callable },
        set: { (written: RydshiftMirror.Owning<Int32, Int32>) in callable = written })
    let lent = try AssertUnwindSafeFunctionDerefMut<Int32, Int32>.derefMut(place)
    lent.value = RydshiftMirror.Owning<Int32, Int32>(
        { (value: Int32) throws(Panic) in value + 2 }, drop: nil)
    #expect(try callable.call(4) == 6)
}

@Test(.stdLocations) func assertUnwindSafePollsItsFutureInPlace() throws {
    var wrapper = AssertUnwindSafe(AssertedFutureWitness.Value(polls: 0))
    let result = try AssertUnwindSafe<AssertedFutureWitness.Value>
        .Future<AssertedFutureWitness>.pollInPlace(
            &wrapper, Context(fromWaker: Waker.noop), at: testPanicLocation)
    #expect(result.readyValue == 1)
    #expect(wrapper._0.polls == 1)
}
