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
