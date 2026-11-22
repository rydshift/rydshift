// What a vector's `IntoIter` and a slice's `Iter` view as a slice: the elements they have not
// given yet, from either end.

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
