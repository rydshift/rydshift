import Testing

@testable import RydshiftMirror

@Suite struct BorrowedWitnessTests {
    @Test func sharedBorrowsIterateWithoutTakingTheirCollection() throws {
        let array = try Arrays<Int32>.IntoIteratorShared.intoIter([1, 2])
        #expect(try array.next() == 1)
        #expect(try array.next() == 2)
        #expect(try array.next() == nil)

        let slice = try Slices<Int32>.IntoIteratorShared.intoIter([3, 4][1...])
        #expect(try slice.next() == 4)
        #expect(try slice.next() == nil)

        let present = try Option<Int32>.IntoIteratorShared.intoIter(5)
        #expect(try present.next() == 5)
        let absent = try Option<Int32>.IntoIteratorShared.intoIter(nil)
        #expect(try absent.next() == nil)
    }

    @Test func emptyDefaultsAskNothingOfTheirElements() throws {
        #expect(try Arrays<Str>.DefaultEmpty.default().isEmpty)
        #expect(try Box<Str>.Default<Str.Default>.default().value.bytes.isEmpty)
        #expect(try Rc<ArraySlice<UInt8>>.Default<Slices<UInt8>.Default>.default().value.isEmpty)
    }

    @Test(.stdLocations) func textExtendsByEachKindOfItem() throws {
        var text = RustString()
        let place = MutRef(get: { text }, set: { (written: RustString) in text = written })
        let characters = Elements<Unicode.Scalar>(["a", "b"], .sequential)
        try RustString.ExtendChars.extend(
            place, characters, Iterable<IteratingAs<Unicode.Scalar, Elements<Unicode.Scalar>>>.self, at: gatheringCall)
        let parts = Elements<Str>([Str("cd")], .sequential)
        try RustString.ExtendStrs.extend(
            place, parts, Iterable<IteratingAs<Str, Elements<Str>>>.self, at: gatheringCall)
        let boxes = Elements<Box<Str>>([Box(Str("ef"))], .sequential)
        try RustString.ExtendBoxes.extend(
            place, boxes, Iterable<IteratingAs<Box<Str>, Elements<Box<Str>>>>.self, at: gatheringCall)
        let cows = Elements<Cow<Str, RustString>>(
            [.Borrowed(Str("g")), .Owned(RustString(Str("h")))], .sequential)
        try RustString.ExtendCows.extend(
            place, cows,
            Iterable<IteratingAs<Cow<Str, RustString>, Elements<Cow<Str, RustString>>>>.self, at: gatheringCall)
        #expect(Array(text.str.bytes) == Array("abcdefgh".utf8))
    }

    @Test(.stdLocations) func tupleExtendDistributesEachItem() throws {
        var pair = (Vec<Int32>(), RustString())
        let place = MutRef(get: { pair }, set: { value in pair = value })
        let items = Elements<(Int32, Unicode.Scalar)>([(1, "a"), (2, "b")], .sequential)
        try TupleExtend<
            ExtendedField<Vec<Int32>.Extend, NoGlue<Int32>>,
            ExtendedField<RustString.ExtendChars, NoGlue<Unicode.Scalar>>
        >.extendIterator(place, items)
        #expect(pair.0.elements == [1, 2])
        #expect(Array(pair.1.str.bytes) == Array("ab".utf8))
    }

    @Test func guardsDereferenceToWhatTheyLend() throws {
        let read = Ref<Int32>(read: { 7 }, retain: {}, release: {})
        #expect(try Ref<Int32>.Deref.deref(read) == 7)
    }

    @Test func derivedImplsOfAccessErrorAndAtomicOrdering() throws {
        let location = Location(file: "source.rs", line: 1, column: 1)
        #expect(try AccessError.PartialEq.eq(AccessError(), AccessError(), at: location))
        #expect(AtomicOrdering.Acquire.rawValue == 2)
    }
}
