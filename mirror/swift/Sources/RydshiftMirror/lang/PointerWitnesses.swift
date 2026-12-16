extension RawPointers {
    /// The standard library's impls for a pointer of `Kind`, which compare, order, hash and write
    /// it by the address it holds, and the metadata of a wide one, as Rust's do.
    public enum Thin<Kind: AddressedPointer>: PartialEqWitness, PartialOrdWitness, OrdWitness, HashWitness,
        PointerWitness, DebugWitness
    {
        public typealias Value = Kind.Pointer?
        public typealias Other = Kind.Pointer?
        public typealias Comparing = Thin<Kind>

        public static var isEq: Swift.Bool { true }

        @inlinable
        public static func eq(_ value: Value, _ other: Value, at location: Location) throws(Panic) -> Swift.Bool {
            Kind.same(value, other)
        }

        public static func partialCmp(_ value: Value, _ other: Value, at location: Location) throws(Panic) -> Ordering? {
            Ordering.of(Kind.key(value), Kind.key(other))
        }

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            Ordering.of(Kind.key(value), Kind.key(other))
        }

        public static func chainingLess(_ value: Value, _ other: Value) throws(Panic) -> Swift.Bool? {
            let (left, right) = (Kind.key(value), Kind.key(other))
            return left == right ? nil : left < right
        }

        public static func chainingGreater(_ value: Value, _ other: Value) throws(Panic) -> Swift.Bool? {
            let (left, right) = (Kind.key(value), Kind.key(other))
            return left == right ? nil : left > right
        }

        /// `Hash for *const T`: the address, as a `usize`, then the metadata of a wide pointer.
        public static func hash<State, Hashing: HasherWitness>(
            _ value: Value, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeUsize(state, Kind.address(value))
            if let extent = Kind.extent(value) { try Hashing.writeUsize(state, extent) }
        }

        /// `fmt::Pointer`, which is a pointer's `Debug` too: the address, beside the metadata of a
        /// wide pointer.
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Kind.fmt(value, formatter)
        }
    }

    /// `fmt::Pointer` of a reference to an object: the address of the object.
    public enum Referenced<Element: AnyObject>: PointerWitness {
        public typealias Value = Element

        public static func fmt(_ value: Element, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pointer(objectAddress(value))
        }
    }

    /// `fmt::Pointer` of a reference to a trait object of the crate's: where the value it was
    /// made of lies.
    public enum DynamicReferenced<Object>: PointerWitness {
        public typealias Value = Object

        public static func fmt(_ value: Object, _ formatter: Formatter) throws(Panic) -> FmtResult {
            guard let placed = placeAddress(ofObject: value) else { unaddressed() }
            return try formatter.objectPointer(placed.address, vtable(ofObject: value))
        }
    }

    /// `fmt::Pointer` of a shared reference to a value Swift holds by value that keeps the
    /// place it was made of: where that place lies.
    public enum ValuedReferenced<Element>: PointerWitness {
        public typealias Value = MutRef<Element>

        public static func fmt(_ value: MutRef<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            guard let placed = value.placeAddress else { unaddressed() }
            return try formatter.pointer(placed.address)
        }
    }

    /// `fmt::Pointer` of a reference to a value an island keeps: the island's address of it.
    public enum KeptReferenced<Element: IslandPlaced>: PointerWitness {
        public typealias Value = Element

        public static func fmt(_ value: Element, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pointer(value._handle.placedAddress)
        }
    }
}
