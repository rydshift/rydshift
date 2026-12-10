extension VecDeque {
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Held {
        public typealias Value = VecDeque<Held>

        public static func fmt(_ value: VecDeque<Held>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugList.entries(formatter, value.elements, Element.self)
        }
    }

    /// Equal where both are as long and each element equals the other's at its place, front to
    /// back.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Held {
        public typealias Value = VecDeque<Held>
        public typealias Other = VecDeque<Element.Other>

        public static func eq(_ value: VecDeque<Held>, _ other: VecDeque<Element.Other>, at location: Location) throws(Panic) -> Swift.Bool {
            try Slices<Held>.PartialEq<Element>.eq(
                value.elements[...], other.elements[...],
                at: StdLocations.current.collections.vecDequeEqSlice)
        }
    }

    /// Lexicographic order, front to back, followed by length when one deque is a prefix.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == Held {
        public typealias Value = VecDeque<Held>
        public typealias Other = VecDeque<Element.Other>

        public static func partialCmp(
            _ value: Value, _ other: Other, at location: Location
        ) throws(Panic) -> Ordering? {
            try SliceOrder.partialCompare(value.elements[...], other.elements[...], Element.self)
        }
    }

    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == Held {
        public typealias Value = VecDeque<Held>
        public typealias Comparing = PartialOrd<Element.Comparing>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try SliceOrder.compare(value.elements[...], other.elements[...], Element.self)
        }
    }

    /// Each element cloned, front to back, into a deque made with room for them alone.
    /// Each element cloned into a deque of the source's length, as `extend` of its cloned
    /// iterator: a clone that panics drops those made before it, in order, as the new deque's
    /// drop does.
    public enum Clone<Element: CloneWitness, Glue: DropGlue>: CloneWitness
    where Element.Value == Held, Glue.Value == Held {
        public typealias Value = VecDeque<Held>

        public static func clone(_ value: VecDeque<Held>, at location: Location) throws(Panic) -> VecDeque<Held> {
            let elements = try Vec.clonedElements(
                value.elements, Element.self, at: StdLocations.current.collections.clonedIteratorElement, Glue.drop)
            return VecDeque(
                elements: elements, head: 0, growth: value.growth, cap: try value.growth.checked(value.len))
        }

        /// The deque cleared, its elements dropped, room reserved for the source's elements at
        /// once, then each cloned.
        public static func cloneFrom(
            _ value: inout VecDeque<Held>, _ source: VecDeque<Held>, at location: Location
        ) throws(Panic) {
            try value.clear(Glue.drop)
            try value.reserve(source.len)
            for element in source.elements {
                try value.pushBack(try Element.clone(
                    element, at: StdLocations.current.collections.clonedIteratorElement))
            }
        }
    }

    /// Its length, then each element by itself: a deque's halves can split equal deques
    /// differently, so it hashes no slice at once.
    public enum Hash<Element: HashWitness>: HashWitness where Element.Value == Held {
        public typealias Value = VecDeque<Held>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: VecDeque<Held>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeLengthPrefix(state, value.len)
            for element in value.elements { try Element.hash(element, state, hashing) }
        }
    }

    /// An empty deque, which grows by the layout of its elements `Items` gives.
    public enum Default<Items: TableItemsKind>: DefaultWitness {
        public typealias Value = VecDeque<Held>

        public static func `default`() throws(Panic) -> VecDeque<Held> { VecDeque(growth: VecGrowth(Items.self)) }
    }
}
