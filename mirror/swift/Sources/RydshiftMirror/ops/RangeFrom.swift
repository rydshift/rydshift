/// `start..`, its own iterator: each item the start, which then steps on by `Step::forward`, so
/// the step past the type's last value panics, or for an integer wraps where the program does
/// not check overflow.
public final class RustRangeFrom<T: RustStep>: Iter<T> {
    public var start: T
    let checks: OverflowChecks

    public init(_ start: T, _ checks: OverflowChecks) {
        self.start = start
        self.checks = checks
    }

    override func nextImpl() throws(Panic) -> T? {
        let after = try T.forward(start, 1, checks)
        defer { start = after }
        return start
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> T? {
        let reached = try T.forward(start, index, checks)
        start = try T.forward(reached, 1, checks)
        return reached
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (Swift.UInt.max, nil) }

    override var trustedLenImpl: Swift.Bool { true }

    public func contains(_ value: T) -> Swift.Bool {
        start <= value
    }

    /// `RangeFrom` derives `Clone`: where it is, stepped on as the program checks overflow.
    public enum Clone: CloneWitness {
        public typealias Value = RustRangeFrom<T>

        public static func clone(_ value: RustRangeFrom<T>, at location: Location) throws(Panic) -> RustRangeFrom<T> {
            RustRangeFrom(value.start, value.checks)
        }
    }

    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = RustRangeFrom<T>

        public static func fmt(_ value: RustRangeFrom<T>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try Element.fmt(value.start, formatter) { return .err(error) }
            return try formatter.written(Array("..".utf8))
        }
    }

    /// The derived `PartialEq`: the starts.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRangeFrom<T>
        public typealias Other = RustRangeFrom<T>

        public static func eq(_ value: RustRangeFrom<T>, _ other: RustRangeFrom<T>, at location: Location) throws(Panic) -> Swift.Bool {
            value.start == other.start
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == T {
        public typealias Value = RustRangeFrom<T>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeFrom<T>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
        }
    }
}
