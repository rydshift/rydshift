import Testing

@testable import RydshiftMirror

/// The name rustc writes of `u8`.
enum U8Name: TypeName {
    static func name() -> Str { Str("u8") }
}

/// A clone of an `Int32` that panics on 2.
enum PanickingClone: CloneWitness {
    typealias Value = Int32

    static func clone(_ value: Int32, at location: Location) throws(Panic) -> Int32 {
        if value == 2 { try Panics.raise("clone of 2", at: testPanicLocation) }
        return value
    }
}

enum PanickingBorrow: ToOwnedWitness {
    typealias Value = Int32
    typealias Owned = Int32

    static func toOwned(_ value: Int32) throws(Panic) -> Int32 { value }

    static func borrow(_ owned: Int32) throws(Panic) -> Int32 {
        try Panics.raise("borrow failed", at: testPanicLocation)
    }
}

typealias Ints = Cow<ArraySlice<Int32>, Vec<Int32>>
typealias IntsOwned = OwnedSlice<Int32, Integer<Int32>.Clone, TableItems.Missing>

@Test(.stdLocations) func aBoundIsWrittenComparedAndHashedAsItsDerivesDo() throws {
    typealias Written = Bound<Int32>.Debug<Integer<Int32>.Debug>
    #expect(try debugged(.Included(3), Written.self) == "Included(3)")
    #expect(try debugged(.Excluded(-1), Written.self) == "Excluded(-1)")
    #expect(try debugged(.Unbounded, Written.self) == "Unbounded")
    typealias Equal = Bound<Int32>.PartialEq<Integer<Int32>.PartialEq>
    #expect(try Equal.eq(.Excluded(2), .Excluded(2), at: testPanicLocation))
    #expect(!(try Equal.eq(.Excluded(2), .Included(2), at: testPanicLocation)))
    #expect(try Equal.eq(.Unbounded, .Unbounded, at: testPanicLocation))
    typealias Hashed = Bound<UInt8>.Hash<Integer<UInt8>.Hash>
    #expect(try recorded(.Included(5), Hashed.self) == ["[0, 0, 0, 0, 0, 0, 0, 0]", "[5]"])
    #expect(try recorded(.Unbounded, Hashed.self) == ["[2, 0, 0, 0, 0, 0, 0, 0]"])
}

@Test(.stdLocations) func aBoundIsReadByThePatternsOfItsVariants() throws {
    var bound = Bound<Int32>.Excluded(4)
    #expect(bound.isExcluded && !bound.isIncluded && !bound.isUnbounded)
    #expect(bound.excludedValue == 4)
    bound.excludedValue = 6
    let mapped = try bound.map { (value: Int32) throws(Panic) -> Int32 in value * 10 }
    #expect(mapped.excludedValue == 60)
    #expect(try Bound<Int32>.Unbounded.cloned(Integer<Int32>.Clone.self).isUnbounded)
}

@Test(.stdLocations) func phantomDataWritesTheNameOfWhatItMarks() throws {
    #expect(try debugged(PhantomData(), PhantomData.Debug<U8Name>.self) == "PhantomData<u8>")
    #expect(try PhantomData.Ord.cmp(PhantomData(), PhantomData()) == .Equal)
    #expect(!(try PhantomData.PartialOrd.lt(PhantomData(), PhantomData(), at: testPanicLocation)))
    #expect(try recorded(PhantomData(), PhantomData.Hash.self).isEmpty)
}

@Test(.stdLocations) func toMutOfABorrowedCowOwnsAVectorOfClonesOnce() throws {
    var cow = Ints.Borrowed([1, 2][...])
    let place = MutRef<Ints>(get: { cow }, set: { (written: Ints) in cow = written })
    let owned = try Ints.toMutObject(place, IntsOwned.self)
    owned.elements.append(3)
    #expect(cow.isOwned)
    #expect(try Ints.toMutObject(place, IntsOwned.self) === owned)
    #expect(try cow.deref(IntsOwned.self) == [1, 2, 3])
}

@Test(.stdLocations) func derefOfAnOwnedCowPropagatesBorrowPanics() {
    let message = panicMessage { () throws(Panic) in
        _ = try Cow<Int32, Int32>.Owned(3).deref(PanickingBorrow.self)
    }
    #expect(message == "borrow failed")
}

@Test(.stdLocations) func intoOwnedClonesWhatItBorrowsAndDropsThoseMadeAsAClonePanics() throws {
    #expect(try Ints.Borrowed([1, 2][...]).intoOwned(IntsOwned.self).elements == [1, 2])
    var dropped: [Int32] = []
    let message = panicMessage { () throws(Panic) in
        _ = try Cow<ArraySlice<Int32>, Vec<Int32>>.Borrowed([1, 2, 3][...]).intoOwned(
            OwnedSlice<Int32, PanickingClone, TableItems.Missing>.self
        ) { (vector: Vec<Int32>) throws(Panic) in dropped.append(contentsOf: vector.elements) }
    }
    #expect(message == "clone of 2")
    #expect(dropped == [1])
}

@Test(.stdLocations) func aCowIsWrittenByWhatItHoldsAndComparedByWhatItDerefsTo() throws {
    typealias Written = Ints.Debug<Slices<Int32>.Debug<Integer<Int32>.Debug>, IntsOwned, Vec<Int32>.Debug<Integer<Int32>.Debug>>
    #expect(try debugged(.Borrowed([1][...]), Written.self) == "[1]")
    #expect(try debugged(.Owned(Vec(elements: [2])), Written.self) == "[2]")
    typealias Equal = Ints.PartialEq<Slices<Int32>.PartialEq<Integer<Int32>.PartialEq>, IntsOwned, IntsOwned>
    #expect(try Equal.eq(.Borrowed([4, 5][...]), .Owned(Vec(elements: [4, 5])), at: testPanicLocation))
    let cloned = try Ints.Clone<IntsOwned>.clone(.Owned(Vec(elements: [7])), at: testPanicLocation)
    #expect(cloned.ownedValue.elements == [7])
}

@Test func ownedConversionWitnessesPreserveTheirValuesAndBuffers() throws {
    let character: Unicode.Scalar = "é"
    #expect(try StringFromChar.from(character).str == Str("é"))
    let vector = try StringIntoVec.from(RustString(bytes: [97, 98], cap: 20))
    #expect(vector.elements == [97, 98])
    #expect(vector.capacity == 20)
    #expect(try BoxFromValue<UInt16>.from(9).value == 9)
    #expect(try OptionFromValue<UInt16>.from(9) == .some(9))
    #expect(try OptionFromValue<UInt16?>.from(nil) == .some(nil))
    #expect(try BoxOfText<ReadStr>.from(Str("box")).value == Str("box"))
    #expect(Array(try BoxOfElements<ReadArray<UInt8>>.from([3, 4]).value) == [3, 4])
    let valid = try StringTryFromVec.tryFrom(Vec(elements: [111, 107], growth: .bytes))
    #expect(valid.okValue.str == Str("ok"))
    let invalid = try StringTryFromVec.tryFrom(Vec(elements: [255], growth: .bytes))
    #expect(invalid.isErr)
}

@Test(.stdLocations) func aCowOfTextDerefsToItAndComparesWithTextOfAnotherType() throws {
    let owned = Cow<Str, RustString>.Owned(RustString(Str("text")))
    #expect(try owned.deref(Str.ToOwned.self) == Str("text"))
    #expect(try CowText.EqStr.eq(owned, Str("text"), at: testPanicLocation))
    #expect(try CowText.StrEq.eq(Str("lent"), .Borrowed(Str("lent")), at: testPanicLocation))
    #expect(try !CowText.StringEq.eq(RustString(Str("one")), owned, at: testPanicLocation))
}

@Test(.stdLocations) func textComparesWithAStringEitherSideFirst() throws {
    #expect(try RustString.StrEq.eq(Str("same"), RustString(Str("same")), at: testPanicLocation))
    #expect(try !RustString.StrEq.eq(Str("one"), RustString(Str("two")), at: testPanicLocation))
    #expect(try RustString.PartialEqStr.eq(RustString(Str("same")), Str("same"), at: testPanicLocation))
}
