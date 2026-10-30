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

    override public func next() throws(Panic) -> T? {
        let after = try T.forward(start, 1, checks)
        defer { start = after }
        return start
    }

    override public func nth(_ index: Swift.UInt) throws(Panic) -> T? {
        let reached = try T.forward(start, index, checks)
        start = try T.forward(reached, 1, checks)
        return reached
    }

    override public func sizeHint() throws(Panic) -> SizeHint { (Swift.UInt.max, nil) }

    override public var trustedLen: Swift.Bool { true }

    /// `RangeFrom` derives `Clone`: where it is, stepped on as the program checks overflow.
    public enum Clone: CloneWitness {
        public typealias Value = RustRangeFrom<T>

        public static func clone(_ value: RustRangeFrom<T>) throws(Panic) -> RustRangeFrom<T> {
            RustRangeFrom(value.start, value.checks)
        }
    }
}
