// The elements of a heap, of a linked list and of a slice a pattern matches where the program reads
// the addresses of references to them: a heap's lie in a row, as its vector's do, and a list's each in its node.

extension BinaryHeap {
    /// Where the greatest element lies, first in the vector's row.
    func greatestPlace(_ row: ElementRow) -> PlaceAddress { data.elementPlace(0, row) }

    /// `peek`, of the place where the greatest lies.
    public func peekPlaced(_ row: ElementRow) -> MutRef<Held>? {
        peek().map { (greatest: Held) in RawPointers.fixed(greatest, at: greatestPlace(row)) }
    }

    /// `peek_mut`, whose guard lends the greatest where it lies.
    public func peekMutPlaced(_ row: ElementRow) -> PeekMut<Held>? {
        guard let guarded = peekMut() else { return nil }
        guarded.lying = greatestPlace(row)
        return guarded
    }

    /// `iter`, of the place of each element where it lies.
    public func iterPlaced(_ row: ElementRow) -> Elements<MutRef<Held>> {
        Elements(
            values.indices.map { (index: Swift.Int) in
                RawPointers.fixed(values[index], at: data.elementPlace(index, row))
            }, .coercible)
    }
}

extension LinkedList {
    /// The place of `node`'s element, `offset` bytes into the node.
    private func placed(_ node: Node, _ offset: Swift.UInt) -> MutRef<Held> {
        place(node).placed(at: PlaceAddress(node, offset: offset))
    }

    /// `front` and `front_mut`, of the place where the element lies.
    public func frontPlaced(_ offset: Swift.UInt) -> MutRef<Held>? {
        head.map { (node: Node) in placed(node, offset) }
    }

    /// `back` and `back_mut`, of the place where the element lies.
    public func backPlaced(_ offset: Swift.UInt) -> MutRef<Held>? {
        tail.map { (node: Node) in placed(node, offset) }
    }

    /// Where the element at `index` lies, `offset` bytes into its node.
    func elementPlace(_ index: Swift.Int, _ offset: Swift.UInt) -> PlaceAddress? {
        var node = head
        for _ in 0..<index { node = node?.next }
        return node.map { (held: Node) in PlaceAddress(held, offset: offset) }
    }

    /// `iter` and `iter_mut`, of the place of each element where it lies.
    public func iterPlaced(_ offset: Swift.UInt) -> Elements<MutRef<Held>> {
        var gathered: [MutRef<Held>] = []
        var node = head
        while let held = node {
            gathered.append(placed(held, offset))
            node = held.next
        }
        return Elements(gathered, .sequential)
    }
}

extension RawPointers {
    /// Where the element of `row` at `index`, or `index` past the last back from the end, lies,
    /// where there is one and the row was made where its elements lie.
    public static func elementAddress<Element>(_ row: MutSlice<Element>, _ index: Swift.UInt, _ fromEnd: Swift.Bool) -> PlaceAddress? {
        guard index < Swift.UInt(row.count) else { return nil }
        let position = fromEnd ? row.count - 1 - Swift.Int(index) : Swift.Int(index)
        return row.place(position).placeAddress
    }

    /// Where the greatest a heap's guard lends lies.
    public static func placeAddress<Element>(ofGuard guarded: PeekMut<Element>) -> PlaceAddress? { guarded.lying }
}
