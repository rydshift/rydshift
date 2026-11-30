import Testing

@testable import RydshiftMirror

/// A `&mut` of an object written back with the object it read, as `clone_from`'s default does
/// after an override changed the object in place: the place keeps what it holds.
@Test(.stdLocations) func anObjectWrittenBackIntoItsOwnPlaceKeepsItsContents() throws {
    let heap = try BinaryHeap<Int32>.from(
        Elements([3, 1, 4], .sequential), Ordered<Int32>.self, VecGrowth(size: 4, align: 4))
    let place = MutRef(get: { heap }, set: { (written: BinaryHeap<Int32>) in _ = heap.replace(with: written) })
    place.value = place.value
    #expect(heap.values.sorted() == [1, 3, 4])
}

/// Swapping an object with itself changes nothing, as `mem::swap` of one place would not.
@Test func anObjectSwappedWithItselfKeepsItsContents() throws {
    let vector = Vec<Int32>(elements: [1, 2], growth: VecGrowth(size: 4, align: 4), cap: 2)
    vector.swap(with: vector)
    #expect(vector.elements == [1, 2])
}
