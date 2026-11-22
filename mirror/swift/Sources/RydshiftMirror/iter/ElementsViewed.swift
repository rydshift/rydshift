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
public enum PlacesAsSlice<T>: AsRefWitness {
    public typealias Value = Elements<MutRef<T>>
    public typealias Target = ArraySlice<T>

    public static func asRef(_ value: Elements<MutRef<T>>) throws(Panic) -> ArraySlice<T> {
        ArraySlice(value.elements[value.front..<value.back].map { (place: MutRef<T>) in place.value })
    }
}

/// `AsRef<[T]>` of a vector's `Drain`, which Swift holds as any iterator of the elements it takes.
public enum HeldAsSlice<T>: AsRefWitness {
    public typealias Value = Iter<T>
    public typealias Target = ArraySlice<T>

    public static func asRef(_ value: Iter<T>) throws(Panic) -> ArraySlice<T> {
        guard let elements = value as? Elements<T> else {
            fatalError("rydshift: an iterator viewed as a slice that holds no elements")
        }
        return elements.elements[elements.front..<elements.back]
    }
}
