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

        public static func clone(_ value: [T]) throws(Panic) -> [T] {
            var elements: [T] = []
            elements.reserveCapacity(value.count)
            for element in value { elements.append(try Element.clone(element)) }
            return elements
        }
    }

    public enum Copy<Element: CopyWitness>: CopyWitness where Element.Value == T {
        public typealias Value = [T]
    }

    /// No element unequal to the other's at its position, as Rust's slices compare by each
    /// element's `ne`; the two are of one length.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = [T]
        public typealias Other = [Element.Other]

        public static func eq(_ value: [T], _ other: [Element.Other]) throws(Panic) -> Swift.Bool {
            for (element, compared) in zip(value, other) {
                if try Element.ne(element, compared) { return false }
            }
            return true
        }
    }
}
