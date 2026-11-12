/// `array::TryFromSliceError`: a slice whose length is not the array's.
public struct TryFromSliceError: Equatable {
    public init() {}

    /// As its derive writes it: a tuple struct of a unit.
    public enum Debug: DebugWitness {
        public typealias Value = TryFromSliceError

        public static func fmt(_ value: TryFromSliceError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try Formatter.debugTuple(
                formatter, Str("TryFromSliceError"),
                [DynDebug { (inner: Formatter) throws(Panic) in try inner.pad(Array("()".utf8)) }])
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryFromSliceError

        public static func fmt(_ value: TryFromSliceError, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array("could not convert slice to array".utf8))
        }
    }

    public typealias Clone = Copied<TryFromSliceError>
    public typealias Copy = Copied<TryFromSliceError>
}
