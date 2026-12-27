extension Elements {
    /// The empty state shared by the standard iterator types that implement `Default`.
    public enum Default: DefaultWitness {
        public typealias Value = Elements<Item>

        public static func `default`() throws(Panic) -> Elements<Item> {
            Elements([], .sequential)
        }
    }
}

extension Elements {
    func clonedEach<Element: CloneWitness>(
        _: Element.Type, at location: Location
    ) throws(Panic) -> Elements<Item> where Element.Value == Item {
        var cloned: [Item] = []
        cloned.reserveCapacity(back - front)
        for held in elements[front..<back] {
            do {
                cloned.append(try Element.clone(held, at: location))
            } catch let panic {
                if let dropItem {
                    Panics.unwinding(panic) { () throws(Panic) in
                        try Panics.dropAll(cloned, dropItem)
                    }
                }
                throw panic
            }
        }
        let made = Elements(cloned, reading).dropsAs(self)
        made.buffer = buffer
        made.direct = false
        return made
    }

    /// `SpecFromIter` of a vector's own `IntoIter`: the vector it was, kept where it has not
    /// advanced or holds at least half its cap, and otherwise its elements moved into a new one,
    /// which reserves for them.
    func collectedBack(_ growth: VecGrowth, _ buffer: VecBuffer) throws(Panic) -> Vec<Item> {
        let advanced = front != elements.startIndex
        let kept = Swift.Array(elements[front..<back])
        front = back
        guard let cap = buffer.cap, advanced, Swift.UInt(kept.count) < cap / 2 else {
            return Vec(elements: kept, growth: growth, cap: buffer.cap).lying(in: buffer.lying)
        }
        let vector = Vec<Item>(growth: growth)
        try vector.reserve(Swift.UInt(kept.count))
        vector.elements = kept
        return vector
    }
}
