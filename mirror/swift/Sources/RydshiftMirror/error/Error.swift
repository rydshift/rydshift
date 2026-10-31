// `Error` as a witness, and the standard library's impls of it: a `dyn Error`'s, and an error's
// of the standard library's whose `source` is none.

/// `Error` of `Value`, beside `Bound0` and `Bound1`, its impls of `Debug` and `Display`. `source`
/// is the impl's where it writes one, and Rust's default, none, otherwise.
public protocol ErrorWitness {
    associatedtype Value
    associatedtype Bound0: DebugWitness where Bound0.Value == Value
    associatedtype Bound1: DisplayWitness where Bound1.Value == Value
    static func source(_ value: Value) throws(Panic) -> DynError?
}

extension ErrorWitness {
    public static func source(_ value: Value) throws(Panic) -> DynError? { nil }
}

extension DynError {
    /// `Error` of a `dyn Error`: the source of the value it was made of.
    public enum Error: ErrorWitness {
        public typealias Value = DynError
        public typealias Bound0 = DynError.Debug
        public typealias Bound1 = DynError.Display

        public static func source(_ value: DynError) throws(Panic) -> DynError? { try value.source() }
    }
}

/// `Error` of an error of the standard library's whose `source` is none, by its `Debug` and its
/// `Display`.
public enum Sourceless<Shown: DebugWitness, Written: DisplayWitness>: ErrorWitness
where Written.Value == Shown.Value {
    public typealias Value = Shown.Value
    public typealias Bound0 = Shown
    public typealias Bound1 = Written
}
