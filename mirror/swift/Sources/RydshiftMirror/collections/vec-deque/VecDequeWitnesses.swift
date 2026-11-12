extension VecDeque {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = VecDeque<T>

        public static func fmt(_ value: VecDeque<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.elements, Element.self)
        }
    }

    /// Equal where both are as long and each element equals the other's at its place, front to
    /// back.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = VecDeque<T>
        public typealias Other = VecDeque<Element.Other>

        public static func eq(_ value: VecDeque<T>, _ other: VecDeque<Element.Other>, at location: Location) throws(Panic) -> Swift.Bool {
            try Slices<T>.PartialEq<Element>.eq(
                value.elements[...], other.elements[...],
                at: StdLocations.current.collections.vecDequeEqSlice)
        }
    }

    /// Lexicographic order, front to back, followed by length when one deque is a prefix.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == T {
        public typealias Value = VecDeque<T>
        public typealias Other = VecDeque<Element.Other>

        public static func partialCmp(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Ordering? {
            try SliceOrder.partialCompare(value.elements[...], other.elements[...], Element.self)
        }
    }

    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == T {
        public typealias Value = VecDeque<T>
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try SliceOrder.compare(value.elements[...], other.elements[...], Element.self)
        }
    }

    /// Each element cloned, front to back, into a deque made with room for them alone.
    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == T {
        public typealias Value = VecDeque<T>

        public static func clone(_ value: VecDeque<T>, at location: Location) throws(Panic) -> VecDeque<T> {
            var elements: [T] = []
            elements.reserveCapacity(value.count)
            for element in value.elements {
                elements.append(try Element.clone(
                    element, at: StdLocations.current.collections.clonedIteratorElement))
            }
            return VecDeque(
                elements: elements, head: 0, growth: value.growth, cap: try value.growth.checked(value.len))
        }

        /// The deque cleared, room reserved for the source's elements at once, then each cloned.
        public static func cloneFrom(
            _ value: inout VecDeque<T>, _ source: VecDeque<T>, at location: Location
        ) throws(Panic) {
            try value.clear()
            try value.reserve(source.len)
            for element in source.elements {
                try value.pushBack(try Element.clone(
                    element, at: StdLocations.current.collections.clonedIteratorElement))
            }
        }
    }

    /// Its length, then each element by itself: a deque's halves can split equal deques
    /// differently, so it hashes no slice at once.
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == T {
        public typealias Value = VecDeque<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: VecDeque<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, value.len)
            for element in value.elements { try Element.hash(element, state, hashing) }
        }
    }

    /// An empty deque, which grows by the layout of its elements `Items` gives.
    public enum Default<Items: TableItemsKind>: DefaultWitness {
        public typealias Value = VecDeque<T>

        public static func `default`() throws(Panic) -> VecDeque<T> { VecDeque(growth: VecGrowth(Items.self)) }
    }
}
