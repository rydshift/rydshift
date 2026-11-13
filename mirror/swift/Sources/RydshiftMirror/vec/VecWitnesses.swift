// A vector's witnesses of `Debug`, `Default`, `Clone` and `PartialEq`.

extension Vec {
    /// `Debug` of a vector, a list of its elements' `Debug`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = Vec<T>

        public static func fmt(_ value: Vec<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.elements, Element.self)
        }
    }

    /// `Default` of a vector: an empty one.
    public enum Default<Items: TableItemsKind>: DefaultWitness {
        public typealias Value = Vec<T>

        public static func `default`() throws(Panic) -> Vec<T> { Vec(growth: VecGrowth(Items.self)) }
    }

    /// `Clone` of a vector of elements without glue: a vector of their clones. One of elements
    /// with glue is `cloned`, handed it.
    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == T {
        public typealias Value = Vec<T>

        public static func clone(_ value: Vec<T>, at location: Location) throws(Panic) -> Vec<T> {
            try Vec.cloned(value.elements, Element.self, value.growth)
        }
    }

    /// `Clone` handed through generic code where elements have glue. A clone that panics drops
    /// every element it made before the panic.
    public enum CloneDropping<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where Element.Value == T, Glue.Value == T {
        public typealias Value = Vec<T>

        public static func clone(_ value: Vec<T>, at location: Location) throws(Panic) -> Vec<T> {
            try Vec.cloned(value.elements, Element.self, value.growth) {
                (element: T) throws(Panic) in
                try Glue.drop(element)
            }
        }
    }

    /// `PartialEq` of vectors: as long, and no element unequal to the other's at its position,
    /// as Rust's slices compare by each element's `ne`.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other.elements, Element.self)
        }
    }

    /// A vector against an array.
    public enum PartialEqArray<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }

    /// A vector against a slice.
    public enum PartialEqSlice<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = Vec<T>
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }
}
