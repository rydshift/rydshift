// What a vector's `IntoIter` and `Drain` and a slice's `Iter` and `IterMut` view as a slice: the
// elements they have not given yet, from either end.

extension Elements {
    /// `AsRef<[T]>` of a vector's `IntoIter` and a slice's `Iter`.
    public enum AsSlice: AsRefWitness {
        public typealias Value = Elements<Item>
        public typealias Target = ArraySlice<Item>

        public static func asRef(_ value: Elements<Item>) throws(Panic) -> ArraySlice<Item> {
            value.elements[value.front..<value.back]
        }
    }
}

/// `AsRef<[T]>` of a slice's `IterMut` of values the runtime lends by their places.
public enum PlacesAsSlice<Element>: AsRefWitness {
    public typealias Value = Elements<MutRef<Element>>
    public typealias Target = ArraySlice<Element>

    public static func asRef(_ value: Elements<MutRef<Element>>) throws(Panic) -> ArraySlice<Element> {
        ArraySlice(value.elements[value.front..<value.back].map { (place: MutRef<Element>) in place.value })
    }
}

/// `AsRef<[T]>` of a vector's `Drain`, which Swift holds as any iterator of the elements it takes.
public enum HeldAsSlice<Element>: AsRefWitness {
    public typealias Value = Iter<Element>
    public typealias Target = ArraySlice<Element>

    public static func asRef(_ value: Iter<Element>) throws(Panic) -> ArraySlice<Element> {
        guard let elements = value as? Elements<Element> else {
            fatalError("rydshift: an iterator viewed as a slice that holds no elements")
        }
        return elements.elements[elements.front..<elements.back]
    }
}
