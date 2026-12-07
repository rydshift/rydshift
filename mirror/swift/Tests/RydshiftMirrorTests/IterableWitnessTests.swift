import Testing

@testable import RydshiftMirror

nonisolated(unsafe) var iterableWitnessDrops: [Int32] = []

enum IterableIntGlue: DropGlue {
    static func drop(_ value: Int32) throws(Panic) {
        iterableWitnessDrops.append(value)
    }
}

@Suite(.serialized) struct IterableWitnessTests {
    @Test func optionsAndDequesDropUntakenElements() throws {
        iterableWitnessDrops = []
        let option = try Option<Int32>.IntoIteratorDropping<IterableIntGlue>.intoIter(7)
        try option.drop()
        #expect(iterableWitnessDrops == [7])

        iterableWitnessDrops = []
        let deque = VecDeque<Int32>(
            elements: [1, 2, 3], head: 0, growth: VecGrowth(size: 4, align: 4), cap: 3)
        let iterator = try VecDeque<Int32>.IntoIteratorDropping<IterableIntGlue>.intoIter(deque)
        #expect(try iterator.next() == 1)
        try iterator.drop()
        #expect(iterableWitnessDrops == [2, 3])
    }

    @Test(.stdLocations) func standardAccumulationsComposeTheirInnerWitness() throws {
        typealias OptionSum = Option<Int32>.Sum<IntegerSum<Integer<Int32>.Add>>
        let options = Elements<Int32?>([1, 2, 3], .sequential)
        #expect(try OptionSum.sum(options, IteratingAs<Int32?, Elements<Int32?>>.self, at: gatheringCall) == 6)

        typealias ResultProduct = RustResult<Int32, Str>.Product<NumberProduct<Integer<Int32>.Mul>>
        let results = Elements<RustResult<Int32, Str>>([.ok(2), .ok(3)], .sequential)
        let product = try ResultProduct.product(
            results, IteratingAs<RustResult<Int32, Str>, Elements<RustResult<Int32, Str>>>.self, at: gatheringCall)
        #expect(product == .ok(6))

        let durations = Elements<RustDuration>([.SECOND, .SECOND], .sequential)
        #expect(
            try RustDuration.Sum.sum(
                durations, IteratingAs<RustDuration, Elements<RustDuration>>.self, at: gatheringCall)
                == RustDuration.fromSecs(2))
    }
}
