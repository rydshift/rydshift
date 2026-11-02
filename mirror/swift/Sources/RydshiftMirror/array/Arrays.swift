/// The standard library's impls for `[T; N]`, which Swift holds as an `Array` of `N` elements.
public enum Arrays<T> {
    /// A list of its elements' `Debug`.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = [T]

        public static func fmt(_ value: [T], _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value, Element.self)
        }
    }

    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == T {
        public typealias Value = [T]

        public static func clone(_ value: [T], at location: Location) throws(Panic) -> [T] {
            var elements: [T] = []
            elements.reserveCapacity(value.count)
            for element in value {
                elements.append(try Element.clone(
                    element, at: StdLocations.current.slices.arrayCloneElement))
            }
            return elements
        }
    }

    public enum Copy<Element: CopyWitness>: CopyWitness where Element.Value == T {
        public typealias Value = [T]
    }

    /// No element unequal to the other's at its position, as Rust's slices compare by each
    /// element's `ne`.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = [T]
        public typealias Other = [Element.Other]

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// An array against a slice: unequal to one of another length.
    public enum PartialEqSlice<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = [T]
        public typealias Other = ArraySlice<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other, Element.self)
        }
    }

    /// An array against a vector.
    public enum PartialEqVec<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = [T]
        public typealias Other = Vec<Element.Other>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try equal(value, other.elements, Element.self)
        }
    }
}

extension Arrays {
    /// `PartialOrd` of arrays, each comparison the slices' own.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness
    where Element.Value == T, Element.Other == T {
        public typealias Value = [T]
        public typealias Other = [T]
        typealias Sliced = Slices<T>.PartialOrd<Element>

        public static func partialCmp(_ value: [T], _ other: [T], at location: Location) throws(Panic) -> Ordering? {
            try Sliced.partialCmp(value[...], other[...], at: location)
        }

        public static func chainingLess(_ value: [T], _ other: [T]) throws(Panic) -> Swift.Bool? {
            try Sliced.chainingLess(value[...], other[...])
        }

        public static func chainingGreater(_ value: [T], _ other: [T]) throws(Panic) -> Swift.Bool? {
            try Sliced.chainingGreater(value[...], other[...])
        }

        public static func lt(_ value: [T], _ other: [T], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.lt(value[...], other[...], at: location)
        }

        public static func le(_ value: [T], _ other: [T], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.le(value[...], other[...], at: location)
        }

        public static func gt(_ value: [T], _ other: [T], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.gt(value[...], other[...], at: location)
        }

        public static func ge(_ value: [T], _ other: [T], at location: Location) throws(Panic) -> Swift.Bool {
            try Sliced.ge(value[...], other[...], at: location)
        }
    }

    /// `Ord` of arrays: the slices' `cmp`, and every other method Rust's default of it.
    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == T {
        public typealias Value = [T]
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: [T], _ other: [T]) throws(Panic) -> Ordering {
            try Slices<T>.Ord<Element>.cmp(value[...], other[...])
        }
    }
}
