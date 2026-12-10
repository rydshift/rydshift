import Testing

@testable import RydshiftMirror

/// A view `crossedItems` makes steps the iterator it crosses, so what the other side steps of it
/// the original has stepped, and the original is what the view is given back as.
@Test(.stdLocations) func aCrossedViewStepsTheOriginalAndIsGivenBackAsIt() throws {
    let original = Elements<Int32>([1, 2, 3], .sequential)
    let view = original.crossedItems(
        { (item: Int32) -> Swift.String in "item \(item)" },
        { (item: Swift.String) -> Int32 in Int32(item.dropFirst(5)) ?? 0 })
    #expect(try view.next() == "item 1")
    let back = view.uncrossed(Elements<Int32>.self)
    #expect(back === original)
    #expect(try back.next() == 2)
    #expect(try view.next() == "item 3")
    #expect(try original.next() == nil)
}

/// A view of a view is given back as the view it crosses, as the side that made it holds it.
@Test(.stdLocations) func aViewOfAViewIsGivenBackAsTheInnerView() throws {
    let original = Elements<Int32>([4, 5], .sequential)
    let inner = original.crossedItems(
        { (item: Int32) -> Int64 in Int64(item) }, { (item: Int64) -> Int32 in Int32(item) })
    let outer = inner.crossedItems(
        { (item: Int64) -> Swift.UInt8 in Swift.UInt8(item) }, { (item: Swift.UInt8) -> Int64 in Int64(item) })
    #expect(try outer.next() == 4)
    let back = outer.uncrossed(Iter<Int64>.self)
    #expect(back === inner)
    #expect(try original.next() == 5)
}

/// A new iterator of the caller's is viewed as the code that handed the view registered, so the
/// `Default` of a view is the view of the caller's own default.
@Test(.stdLocations) func aViewsDefaultIsTheRegisteredViewOfTheCallersDefault() throws {
    CrossedViews.register(Elements<Int32>.self, Iter<Int64>.self) { (source: Elements<Int32>) -> Iter<Int64> in
        source.crossedItems({ (item: Int32) -> Int64 in Int64(item) }, { (item: Int64) -> Int32 in Int32(item) })
    }
    let made = try CrossedDefault<Elements<Int32>.Default, Elements<Int32>, Int64>.default()
    #expect(try made.next() == nil)
    #expect(try made.uncrossed(Elements<Int32>.self).next() == nil)
}

/// What the caller's impl takes of a view is the iterator it crosses, and what it gives back is
/// viewed as the view it was handed, stepping that iterator.
@Test(.stdLocations) func anImplTakesTheCrossedIteratorAndGivesItBackViewed() throws {
    let original = Elements<Int32>([7, 8, 9], .sequential)
    let view = original.crossedItems(
        { (item: Int32) -> Int64 in Int64(item) }, { (item: Int64) -> Int32 in Int32(item) })
    let taken = CrossedViews.taken(view, Elements<Int32>.self, as: Elements<Int32>.self)
    #expect(taken === original)
    #expect(try taken.next() == 7)
    let given = CrossedViews.given(taken, Elements<Int32>.self, from: view)
    #expect(try given.next() == 8)
    #expect(given.uncrossed(Elements<Int32>.self) === original)
}

/// A place of a view lent to the caller's impl is a place of the iterator it crosses, and a
/// view of what the impl writes there is what the place holds after.
@Test(.stdLocations) func aLentViewTakesBackWhatTheImplWrites() throws {
    var view: Iter<Int64> = Elements<Int32>([1], .sequential).crossedItems(
        { (item: Int32) -> Int64 in Int64(item) }, { (item: Int64) -> Int32 in Int32(item) })
    let place = MutRef<Iter<Int64>>(get: { view }, set: { value in view = value })
    let (lent, restore) = CrossedViews.lent(place, Elements<Int32>.self, as: Elements<Int32>.self)
    let replacement = Elements<Int32>([5, 6], .sequential)
    lent.value = replacement
    restore()
    #expect(try view.next() == 5)
    #expect(view.uncrossed(Elements<Int32>.self) === replacement)
}
