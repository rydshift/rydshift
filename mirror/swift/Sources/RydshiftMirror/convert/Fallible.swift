// The fallible conversion traits as witnesses: an impl of `TryFrom<T>` for `Value` is a type
// whose `tryFrom` is the impl's, and so is `TryInto`. Each names Rust's parameter of its trait
// as what it converts from or to, and `Error` as what a value that does not convert gives.

/// `TryFrom<Source>` of `Value`, whose `Error` generic code drops through `_dropError`.
public protocol TryFromWitness {
    associatedtype Value
    associatedtype Source
    associatedtype Error
    static func tryFrom(_ value: Source) throws(Panic) -> RustResult<Value, Error>
    /// The same through a bound, which hands its location to an impl that tracks its caller.
    static func tryFrom(_ value: Source, at location: Location) throws(Panic) -> RustResult<Value, Error>
    static func _dropError(_ error: Error) throws(Panic)
}

extension TryFromWitness {
    @inlinable
    public static func tryFrom(
        _ value: Source, at location: Location
    ) throws(Panic) -> RustResult<Value, Error> {
        try tryFrom(value)
    }
}

/// `TryInto<Target>` of `Value`, whose `Error` generic code drops through `_dropError`.
public protocol TryIntoWitness {
    associatedtype Value
    associatedtype Target
    associatedtype Error
    static func tryInto(_ value: Value) throws(Panic) -> RustResult<Target, Error>
    /// The same through a bound, which hands its location to an impl that tracks its caller.
    static func tryInto(_ value: Value, at location: Location) throws(Panic) -> RustResult<Target, Error>
    static func _dropError(_ error: Error) throws(Panic)
}

extension TryIntoWitness {
    @inlinable
    public static func tryInto(
        _ value: Value, at location: Location
    ) throws(Panic) -> RustResult<Target, Error> {
        try tryInto(value)
    }
}

/// `impl<T, U: Into<T>> TryFrom<U> for T`: what `U`'s `Into` makes, which never fails.
public enum TryFromByInto<Converting: IntoWitness>: TryFromWitness {
    public typealias Value = Converting.Target
    public typealias Source = Converting.Value
    public typealias Error = Swift.Never

    /// Its `into` tracks its caller, so the `from` it calls reports the library's line.
    public static func tryFrom(_ value: Converting.Value) throws(Panic) -> RustResult<Converting.Target, Swift.Never> {
        let made = try Converting.into(value, at: StdLocations.current.library.tryFromInto)
        return .ok(made)
    }

    /// It never fails, so it has no error to drop.
    public static func _dropError(_ error: Swift.Never) throws(Panic) {}
}

/// `impl<T, U: TryFrom<T>> TryInto<U> for T`: what `U`'s `TryFrom` makes of the value.
public enum TryIntoByTryFrom<Made: TryFromWitness>: TryIntoWitness {
    public typealias Value = Made.Source
    public typealias Target = Made.Value
    public typealias Error = Made.Error

    /// Rust's `try_into` tracks no caller: the `try_from` it calls reports the library's line.
    public static func tryInto(_ value: Made.Source) throws(Panic) -> RustResult<Made.Value, Made.Error> {
        try Made.tryFrom(value, at: StdLocations.current.library.tryIntoTryFrom)
    }

    /// Its error is the `TryFrom`'s, which drops it.
    public static func _dropError(_ error: Made.Error) throws(Panic) {
        try Made._dropError(error)
    }
}

/// `TryFrom` of an integer for another: the value where it fits, as `Integer.tryFrom` reads it.
public enum IntegerTryFrom<Source: BinaryInteger, Target: FixedWidthInteger>: TryFromWitness {
    public typealias Value = Target
    public typealias Error = TryFromIntError

    public static func tryFrom(_ value: Source) throws(Panic) -> RustResult<Target, TryFromIntError> {
        Integer<Target>.tryFrom(value)
    }

    /// Its error owns nothing with a destructor.
    public static func _dropError(_ error: TryFromIntError) throws(Panic) {}
}

/// `TryFrom<u32> for char`: the character of that scalar value, where it is one.
public enum CharTryFrom: TryFromWitness {
    public typealias Value = Unicode.Scalar
    public typealias Source = Swift.UInt32
    public typealias Error = CharTryFromError

    public static func tryFrom(_ value: Swift.UInt32) throws(Panic) -> RustResult<Unicode.Scalar, CharTryFromError> {
        Char.tryFrom(value)
    }

    /// Its error owns nothing with a destructor.
    public static func _dropError(_ error: CharTryFromError) throws(Panic) {}
}

/// `TryFrom<char>` of an integer: its scalar where the target can represent it.
public enum IntegerTryFromChar<Target: FixedWidthInteger>: TryFromWitness {
    public typealias Value = Target
    public typealias Source = Unicode.Scalar
    public typealias Error = TryFromCharError

    public static func tryFrom(_ value: Unicode.Scalar) throws(Panic)
        -> RustResult<Target, TryFromCharError>
    {
        Integer<Target>.tryFrom(value)
    }

    public static func _dropError(_ error: TryFromCharError) throws(Panic) {}
}
