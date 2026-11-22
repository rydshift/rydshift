import Testing

@testable import RydshiftMirror

/// A value of the program's that counts its calls.
private struct Tally: Equatable {
    var count: UInt32
}

/// What counts a call of a tally, in its place.
private func counted(_ place: MutRef<Tally>) throws(Panic) -> UInt32 {
    place.value.count += 1
    return place.value.count
}

/// The function generic code holds a tally as.
private func held(_ value: Tally) -> RydshiftMirror.Owning<UInt32> {
    RydshiftMirror.Owning<UInt32>.program(holding: value, consumes: false, counted, drop: nil, clone: nil)
}

@Test func whatHoldsAValueReadsAndWritesItsPlace() throws {
    let function = held(Tally(count: 0))
    #expect(try function.call() == 1)
    #expect(function.programValue(Tally.self) == Tally(count: 1))
    function.programPlace(Tally.self).value = Tally(count: 10)
    #expect(try function.call() == 11)
}

@Test func whatHoldsAValueMakesTheFunctionOfAnother() throws {
    let function = held(Tally(count: 0))
    let other = function.remade(Tally(count: 5))
    #expect(try other.call() == 6)
    #expect(function.programValue(Tally.self) == Tally(count: 0))
}

@Test func aRegisteredMakerMakesTheFunctionOfANewValue() throws {
    ProgramMakers.register(Tally.self, RydshiftMirror.Owning<UInt32>.self, ProgramCalledByFnMut.self, held)
    let made = ProgramRegistered<Tally, RydshiftMirror.Owning<UInt32>, ProgramCalledByFnMut>.made(Tally(count: 2))
    #expect(try made.call() == 3)
}

@Test func aSideReadsTheValueItsHolderHoldsAndMakesTheFunctionOfAnother() throws {
    let function = held(Tally(count: 4))
    #expect(ProgramHeld<RydshiftMirror.Owning<UInt32>, Tally>.own(function) == Tally(count: 4))
    let made = ProgramHeld<RydshiftMirror.Owning<UInt32>, Tally>.seen(Tally(count: 7), from: function)
    #expect(try made.call() == 8)
    #expect(ProgramAsIs<RydshiftMirror.Owning<UInt32>, UInt8>.own(9) == 9)
}
