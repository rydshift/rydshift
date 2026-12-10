/// `join` of a slice of vectors, arrays or slices into a vector, as `Join<&T>` and `Join<&[T]>` for
/// `[V]` join it: the first part's elements cloned in order, then before each part after it the
/// separator's clone. Each is cloned by its `Clone`: Rust's `extend_from_slice` copies an element
/// only where it is `TrivialClone`, whose clone is a copy.
extension Slices {
    /// `[V]::join(&T)` where `V: Borrow<[T]>`.
    public static func joinBorrowed<Element, Borrowing: BorrowWitness, Cloned: CloneWitness>(
        _ parts: ArraySlice<Held>, _ separator: Element, _ borrowing: Borrowing.Type,
        _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Borrowing.Value == Held,
        Borrowing.Borrowed == ArraySlice<Element>, Cloned.Value == Element
    {
        var borrowed: [ArraySlice<Element>] = []
        for part in parts { borrowed.append(try Borrowing.borrow(part)) }
        return try joined(
            borrowed, [separator], witness, growth, dropping,
            at: StdLocations.current.slices.sliceJoinSeparatorClone)
    }

    /// `[V]::join(&[T])` where `V: Borrow<[T]>`.
    public static func joinBorrowedSlice<
        Element, Borrowing: BorrowWitness, Cloned: CloneWitness
    >(
        _ parts: ArraySlice<Held>, _ separator: ArraySlice<Element>, _ borrowing: Borrowing.Type,
        _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Borrowing.Value == Held,
        Borrowing.Borrowed == ArraySlice<Element>, Cloned.Value == Element
    {
        var borrowed: [ArraySlice<Element>] = []
        for part in parts { borrowed.append(try Borrowing.borrow(part)) }
        return try joined(
            borrowed, separator, witness, growth, dropping,
            at: StdLocations.current.slices.sliceExtendFromSliceClone)
    }

    /// `[Vec<T>]::join(&T)`.
    public static func join<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<Vec<Element>>, _ separator: Element, _ witness: Cloned.Type,
        _ growth: VecGrowth, _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == Vec<Element>, Cloned.Value == Element {
        try joined(
            parts.map { (part: Vec<Element>) in part.elements[...] }, [separator], witness, growth,
            dropping, at: StdLocations.current.slices.sliceJoinSeparatorClone)
    }

    /// `[&[T]]::join(&T)`.
    public static func join<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<ArraySlice<Element>>, _ separator: Element, _ witness: Cloned.Type,
        _ growth: VecGrowth, _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == ArraySlice<Element>, Cloned.Value == Element {
        try joined(
            Array(parts), [separator], witness, growth,
            dropping, at: StdLocations.current.slices.sliceJoinSeparatorClone)
    }

    /// `[[T; N]]::join(&T)`.
    public static func join<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<[Element]>, _ separator: Element, _ witness: Cloned.Type,
        _ growth: VecGrowth, _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == [Element], Cloned.Value == Element {
        try joined(
            parts.map { (part: [Element]) in part[...] }, [separator], witness, growth,
            dropping, at: StdLocations.current.slices.sliceJoinSeparatorClone)
    }

    /// `[Vec<T>]::join(&[T])`.
    public static func joinSlice<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<Vec<Element>>, _ separator: ArraySlice<Element>, _ witness: Cloned.Type,
        _ growth: VecGrowth, _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == Vec<Element>, Cloned.Value == Element {
        try joined(
            parts.map { (part: Vec<Element>) in part.elements[...] }, separator, witness, growth,
            dropping, at: StdLocations.current.slices.sliceExtendFromSliceClone)
    }

    /// `[[T; N]]::join(&[T])`.
    public static func joinSlice<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<[Element]>, _ separator: ArraySlice<Element>,
        _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == [Element], Cloned.Value == Element {
        try joined(
            parts.map { (part: [Element]) in part[...] }, separator, witness, growth,
            dropping, at: StdLocations.current.slices.sliceExtendFromSliceClone)
    }

    /// `[&[T]]::join(&[T])`.
    public static func joinSlice<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<ArraySlice<Element>>, _ separator: ArraySlice<Element>,
        _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == ArraySlice<Element>, Cloned.Value == Element {
        try joined(
            Array(parts), separator, witness, growth,
            dropping, at: StdLocations.current.slices.sliceExtendFromSliceClone)
    }

    /// The elements of `parts`, `separator`'s between each two, each cloned in order: a
    /// separator of one element is `Join<&T>`'s, cloned as its `push(sep.clone())` clones it.
    static func joined<Separator: Collection, Element, Cloned: CloneWitness>(
        _ parts: [ArraySlice<Element>], _ separator: Separator, _ witness: Cloned.Type,
        _ growth: VecGrowth, _ dropping: ((Element) throws(Panic) -> Void)?,
        at separatorLocation: Location
    ) throws(Panic) -> Vec<Element> where Separator.Element == Element, Cloned.Value == Element {
        guard let first = parts.first else { return Vec(growth: growth) }
        let total = parts.reduce(0) { (sum: Swift.Int, part: ArraySlice<Element>) in sum + part.count }
            + separator.count * (parts.count - 1)
        var elements: [Element] = []
        elements.reserveCapacity(total)
        do {
            for element in first {
                elements.append(try Cloned.clone(
                    element, at: StdLocations.current.slices.sliceExtendFromSliceClone))
            }
            for part in parts.dropFirst() {
                for element in separator {
                    elements.append(try Cloned.clone(element, at: separatorLocation))
                }
                for element in part {
                    elements.append(try Cloned.clone(
                        element, at: StdLocations.current.slices.sliceExtendFromSliceClone))
                }
            }
        } catch let panic {
            if let dropping {
                let left = elements
                Panics.unwinding(panic) {
                    () throws(Panic) in try Panics.dropAll(left, dropping)
                }
            }
            throw panic
        }
        return Vec(elements: elements, growth: growth, cap: Swift.UInt(total))
    }
}

/// `concat` of a slice of vectors, arrays or slices into a vector, as `Concat<T>` for `[V]` makes
/// it: each part's elements cloned in order by their `Clone`, as `extend_from_slice` clones
/// them. `dropping` is the elements' glue, where they have any: a clone that panics drops those
/// made before it, in order, with the vector they were pushed onto.
extension Slices {
    /// `[V]::concat` where `V: Borrow<[T]>`.
    public static func concatBorrowed<
        Element, Borrowing: BorrowWitness, Cloned: CloneWitness
    >(
        _ parts: ArraySlice<Held>, _ borrowing: Borrowing.Type, _ witness: Cloned.Type,
        _ growth: VecGrowth, _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Borrowing.Value == Held,
        Borrowing.Borrowed == ArraySlice<Element>, Cloned.Value == Element
    {
        var elements: [Element] = []
        for part in parts { elements.append(contentsOf: try Borrowing.borrow(part)) }
        return try cloned(elements, witness, growth, dropping)
    }

    /// `[Vec<T>]::concat`.
    public static func concat<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<Vec<Element>>, _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == Vec<Element>, Cloned.Value == Element {
        try cloned(
            parts.flatMap { (part: Vec<Element>) in part.elements }, witness, growth, dropping)
    }

    /// `[[T; N]]::concat`.
    public static func concat<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<[Element]>, _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == [Element], Cloned.Value == Element {
        try cloned(parts.flatMap { (part: [Element]) in part }, witness, growth, dropping)
    }

    /// `[&[T]]::concat`.
    public static func concat<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<ArraySlice<Element>>, _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<Element> where Held == ArraySlice<Element>, Cloned.Value == Element {
        try cloned(
            parts.flatMap { (part: ArraySlice<Element>) in part }, witness, growth, dropping)
    }

    /// The clones made by `Vec::extend_from_slice`, dropping those already made if one panics.
    static func cloned<Element, Cloned: CloneWitness>(
        _ elements: [Element], _ witness: Cloned.Type, _ growth: VecGrowth,
        _ dropping: ((Element) throws(Panic) -> Void)?
    ) throws(Panic) -> Vec<Element> where Cloned.Value == Element {
        var made: [Element] = []
        made.reserveCapacity(elements.count)
        for element in elements {
            do {
                made.append(try Cloned.clone(
                    element, at: StdLocations.current.slices.sliceExtendFromSliceClone))
            } catch let panic {
                if let dropping {
                    let left = made
                    Panics.unwinding(panic) {
                        () throws(Panic) in try Panics.dropAll(left, dropping)
                    }
                }
                throw panic
            }
        }
        return Vec(elements: made, growth: growth)
    }
}
