import Testing

@testable import RydshiftMirror

// `mem::replace` through a `&mut` of a `vec::IntoIter`: the object stays the place, and the old
// contents come back as an iterator of its class, which reads its own state.
@Test(.stdLocations) func anIteratorReplacedInPlaceKeepsItsClass() throws {
    let current = Elements<Int32>([1, 2], .positional)
    let place = current
    let previous: Elements<Int32> = current.replace(with: Elements([7, 8, 9], .positional))
    #expect(place === current)
    #expect(previous.left == 2)
    #expect(current.left == 3)
    #expect(try previous.next() == 1)
    #expect(try current.next() == 7)
    previous.swap(with: current)
    #expect(try taken(previous) == [8, 9])
    #expect(try taken(current) == [2])
}

// A swap of two `Peekable`s moves what each had peeked at with it.
@Test(.stdLocations) func peekablesSwapWhatTheyPeekedAt() throws {
    let first = Elements<Int32>([1, 2], .positional).peekable()
    let second = Elements<Int32>([5, 6], .positional).peekable()
    #expect(try first.peek() == 1)
    first.swap(with: second)
    #expect(try second.next() == 1)
    #expect(try first.peek() == 5)
    #expect(try taken(first) == [5, 6])
    #expect(try taken(second) == [2])
}

// A swap of an iterator with itself changes nothing, as Rust never makes one.
@Test(.stdLocations) func anIteratorSwappedWithItselfIsUnchanged() throws {
    let iterator = Elements<Int32>([3, 4], .positional)
    iterator.swap(with: iterator)
    #expect(try taken(iterator) == [3, 4])
}
