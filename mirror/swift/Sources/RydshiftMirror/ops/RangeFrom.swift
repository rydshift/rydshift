/// `start..`, its own iterator: each item the start, which then steps on by `Step::forward`, so
/// the step past the type's last value panics, or for an integer wraps where the program does
/// not check overflow.
public final class RustRangeFrom<Subject: RustStep>: Iter<Subject> {
    public var start: Subject
    let checks: OverflowChecks

    public init(_ start: Subject, _ checks: OverflowChecks) {
        self.start = start
        self.checks = checks
    }

    override func nextImpl() throws(Panic) -> Subject? {
        let after = try Subject.forward(start, 1, checks)
        defer { start = after }
        return start
    }

    override func nthImpl(_ index: Swift.UInt) throws(Panic) -> Subject? {
        let reached = try Subject.forward(start, index, checks)
        start = try Subject.forward(reached, 1, checks)
        return reached
    }

    override func sizeHintImpl() throws(Panic) -> SizeHint { (Swift.UInt.max, nil) }

    override var trustedLenImpl: Swift.Bool { true }

    public func contains(_ value: Subject) -> Swift.Bool {
        start <= value
    }

    /// `RangeFrom` derives `Clone`: where it is, stepped on as the program checks overflow.
    public enum Clone: CloneWitness {
        public typealias Value = RustRangeFrom<Subject>

        public static func clone(_ value: RustRangeFrom<Subject>, at location: Location) throws(Panic) -> RustRangeFrom<Subject> {
            RustRangeFrom(value.start, value.checks)
        }
    }

    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Subject {
        public typealias Value = RustRangeFrom<Subject>

        public static func fmt(_ value: RustRangeFrom<Subject>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try Element.fmt(value.start, formatter) { return .err(error) }
            return try formatter.written(Array("..".utf8))
        }
    }

    /// The derived `PartialEq`: the starts.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = RustRangeFrom<Subject>
        public typealias Other = RustRangeFrom<Subject>

        public static func eq(_ value: RustRangeFrom<Subject>, _ other: RustRangeFrom<Subject>, at location: Location) throws(Panic) -> Swift.Bool {
            value.start == other.start
        }
    }

    public enum Hash<Held: HashWitness>: HashWitness where Held.Value == Subject {
        public typealias Value = RustRangeFrom<Subject>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: RustRangeFrom<Subject>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Held.hash(value.start, state, hashing)
        }
    }
}
