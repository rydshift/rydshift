extension Vec {
    /// `splice` by replacements nothing runs to give, an array's or a vector's elements: the
    /// elements the range names given up at once, as a drain gives them, and the replacements
    /// put in their place, where the splice's drop puts them.
    public func splice<Bounds: SliceBounds>(_ range: Bounds, _ replacements: [T]) throws(Panic)
        -> Elements<T>
    {
        let positions = try range.positions(elements.count)
        let taken = Array(elements[positions])
        elements.replaceSubrange(positions, with: replacements)
        return Elements(taken, .sequential)
    }
}
