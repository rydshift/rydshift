/// `join` of a slice of vectors or of slices into a vector, as `Join<&T>` and `Join<&[T]>` for
/// `[V]` join it: the first part's elements cloned in order, then before each part after it the
/// separator's clone. Each is cloned by its `Clone`: Rust's `extend_from_slice` copies an element
/// only where it is `TrivialClone`, whose clone is a copy.
extension Slices {
    /// `[Vec<T>]::join(&T)`.
    public static func join<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<Vec<Element>>, _ separator: Element, _ witness: Cloned.Type
    ) throws(Panic) -> Vec<Element> where T == Vec<Element>, Cloned.Value == Element {
        try joined(parts.map { (part: Vec<Element>) in part.elements[...] }, [separator], witness)
    }

    /// `[&[T]]::join(&T)`.
    public static func join<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<ArraySlice<Element>>, _ separator: Element, _ witness: Cloned.Type
    ) throws(Panic) -> Vec<Element> where T == ArraySlice<Element>, Cloned.Value == Element {
        try joined(Array(parts), [separator], witness)
    }

    /// `[Vec<T>]::join(&[T])`.
    public static func joinSlice<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<Vec<Element>>, _ separator: ArraySlice<Element>, _ witness: Cloned.Type
    ) throws(Panic) -> Vec<Element> where T == Vec<Element>, Cloned.Value == Element {
        try joined(parts.map { (part: Vec<Element>) in part.elements[...] }, separator, witness)
    }

    /// `[&[T]]::join(&[T])`.
    public static func joinSlice<Element, Cloned: CloneWitness>(
        _ parts: ArraySlice<ArraySlice<Element>>, _ separator: ArraySlice<Element>,
        _ witness: Cloned.Type
    ) throws(Panic) -> Vec<Element> where T == ArraySlice<Element>, Cloned.Value == Element {
        try joined(Array(parts), separator, witness)
    }

    /// The elements of `parts`, `separator`'s between each two, each cloned in order: a
    /// separator of one element is `Join<&T>`'s, cloned as its `push(sep.clone())` clones it.
    static func joined<Separator: Collection, Element, Cloned: CloneWitness>(
        _ parts: [ArraySlice<Element>], _ separator: Separator, _ witness: Cloned.Type
    ) throws(Panic) -> Vec<Element> where Separator.Element == Element, Cloned.Value == Element {
        guard let first = parts.first else { return Vec() }
        var elements: [Element] = []
        for element in first { elements.append(try Cloned.clone(element)) }
        for part in parts.dropFirst() {
            for element in separator { elements.append(try Cloned.clone(element)) }
            for element in part { elements.append(try Cloned.clone(element)) }
        }
        return Vec(elements: elements)
    }
}
