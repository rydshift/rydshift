/// `core::marker::PhantomData`: a value of no size, which marks a type only Rust's checks read,
/// so one value of it stands for every type it marks.
public struct PhantomData {
    public init() {}
}

/// The name of a type as rustc writes it, which `PhantomData`'s `Debug` writes: generated code
/// declares a caseless enum of each name it formats.
public protocol TypeName {
    static func name() -> Str
}

/// The standard library's impls of `PhantomData`, which read nothing of it.
extension PhantomData {
    /// `write!(f, "PhantomData<{}>", type_name::<T>())`: three writes of the text as it is,
    /// whatever the formatter's options, the first that fails ending it.
    public enum Debug<Marked: TypeName>: DebugWitness {
        public typealias Value = PhantomData

        public static func fmt(_ value: PhantomData, _ formatter: Formatter) throws(Panic) -> FmtResult {
            for text in [Str("PhantomData<"), Marked.name(), Str(">")] {
                if case .err(let error) = try formatter.writeStr(text) { return .err(error) }
            }
            return .ok(())
        }
    }

    public enum Clone: CloneWitness {
        public typealias Value = PhantomData

        public static func clone(_ value: PhantomData, at location: Location) throws(Panic) -> PhantomData { value }
    }

    public enum Copy: CopyWitness {
        public typealias Value = PhantomData
    }

    public enum PartialEq: PartialEqWitness {
        public typealias Value = PhantomData
        public typealias Other = PhantomData

        public static func eq(_ value: PhantomData, _ other: PhantomData, at location: Location) throws(Panic) -> Swift.Bool { true }
    }

    /// Only `partial_cmp`, which is `Some(Equal)`; the other comparisons are Rust's defaults.
    public enum PartialOrd: PartialOrdWitness {
        public typealias Value = PhantomData
        public typealias Other = PhantomData

        public static func partialCmp(_ value: PhantomData, _ other: PhantomData, at location: Location) throws(Panic) -> Ordering? {
            .Equal
        }
    }

    public enum Ord: OrdWitness {
        public typealias Value = PhantomData
        public typealias Comparing = PhantomData.PartialOrd

        public static func cmp(_ value: PhantomData, _ other: PhantomData) throws(Panic) -> Ordering { .Equal }
    }

    /// Hashes nothing.
    public enum Hash: HashWitness {
        public typealias Value = PhantomData

        public static func hash<State, Hashing: HasherWitness>(
            _ value: PhantomData, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {}
    }

    public enum Default: DefaultWitness {
        public typealias Value = PhantomData

        public static func `default`() throws(Panic) -> PhantomData { PhantomData() }
    }
}
