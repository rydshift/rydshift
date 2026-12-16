// A vector's witnesses of `Debug`, `Default`, `Clone` and `PartialEq`.

extension Vec {
    /// `Debug` of a vector, a list of its elements' `Debug`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = Vec<Held>

        public static func fmt(_ value: Vec<Held>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.elements, Element.self)
        }
    }

    /// `Default` of a vector: an empty one.
    public enum Default<Items: TableItemsKind>: DefaultWitness {
        public typealias Value = Vec<Held>

        public static func `default`() throws(Panic) -> Vec<Held> { Vec(growth: VecGrowth(Items.self)) }
    }

    /// `Clone` of a vector of elements without glue: a vector of their clones. One of elements
    /// with glue is `cloned`, handed it.
    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == Held {
        public typealias Value = Vec<Held>

        public static func clone(_ value: Vec<Held>, at location: Location) throws(Panic) -> Vec<Held> {
            try Vec.cloned(value.elements, Element.self, value.growth)
        }

        /// Rust's, `clone_into` of the source's elements.
        public static func cloneFrom(_ value: inout Vec<Held>, _ source: Vec<Held>, at location: Location) throws(Panic) {
            try value.clonedInto(source.elements[...], Element.self)
        }
    }

    /// `Clone` of a vector of elements that are `Copy`: its `clone_from` the library's
    /// specialization, which copies rather than clones.
    public enum CloneCopies<Element: CloneWitness>: CloneWitness where Element.Value == Held {
        public typealias Value = Vec<Held>

        public static func clone(_ value: Vec<Held>, at location: Location) throws(Panic) -> Vec<Held> {
            try Vec.cloned(value.elements, Element.self, value.growth)
        }

        public static func cloneFrom(_ value: inout Vec<Held>, _ source: Vec<Held>, at location: Location) throws(Panic) {
            try value.copiedInto(source.elements[...])
        }
    }

    /// `Clone` handed through generic code where elements have glue. A clone that panics drops
    /// every element it made before the panic.
    public enum CloneDropping<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where Element.Value == Held, Glue.Value == Held {
        public typealias Value = Vec<Held>

        public static func clone(_ value: Vec<Held>, at location: Location) throws(Panic) -> Vec<Held> {
            try Vec.cloned(value.elements, Element.self, value.growth) {
                (element: Held) throws(Panic) in
                try Glue.drop(element)
            }
        }

        /// Rust's, `clone_into` of the source's elements, the cut ones dropped.
        public static func cloneFrom(_ value: inout Vec<Held>, _ source: Vec<Held>, at location: Location) throws(Panic) {
            try value.clonedInto(source.elements[...], Element.self) { (element: Held) throws(Panic) in
                try Glue.drop(element)
            }
        }
    }

    /// `PartialEq` of vectors: as long, and no element unequal to the other's at its position,
    /// as Rust's slices compare by each element's `ne`.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = Vec<Held>
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other.elements, Element.self)
        }
    }

    /// A vector against an array.
    public enum PartialEqArray<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = Vec<Held>
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }

    /// A vector against a slice.
    public enum PartialEqSlice<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = Vec<Held>
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value.elements, other, Element.self)
        }
    }
}
