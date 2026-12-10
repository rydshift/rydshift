// The conversion traits as witnesses: an impl of `From<T>` for `Value` is a type whose `from` is
// the impl's, and so are `Into` and `FromStr`. Each names Rust's parameter of its trait as what it
// converts from or to.

/// `From<Source>` of `Value`. A call through a bound hands its location, which an impl that
/// tracks its caller reports, and one that does not drops.
public protocol FromWitness {
    associatedtype Value
    associatedtype Source
    static func from(_ value: Source) throws(Panic) -> Value
    static func from(_ value: Source, at location: Location) throws(Panic) -> Value
}

extension FromWitness {
    @inlinable
    public static func from(_ value: Source, at location: Location) throws(Panic) -> Value {
        try from(value)
    }
}

/// `Into<Target>` of `Value`, handed the location as `From` is.
public protocol IntoWitness {
    associatedtype Value
    associatedtype Target
    static func into(_ value: Value) throws(Panic) -> Target
    static func into(_ value: Value, at location: Location) throws(Panic) -> Target
}

extension IntoWitness {
    @inlinable
    public static func into(_ value: Value, at location: Location) throws(Panic) -> Target {
        try into(value)
    }
}

/// `FromStr` of `Value`, whose `Err` is what text that does not parse gives, which generic code
/// drops through `_dropErr`.
public protocol FromStrWitness {
    associatedtype Value
    associatedtype Err
    static func fromStr(_ text: Str) throws(Panic) -> RustResult<Value, Err>
    static func _dropErr(_ err: Err) throws(Panic)
}

/// `impl<T> From<T> for T`: the value itself.
public enum Reflexive<Held>: FromWitness {
    public typealias Value = Held
    public typealias Source = Held

    @inlinable
    public static func from(_ value: Held) throws(Panic) -> Held { value }
}

/// `impl<T, U: From<T>> Into<U> for T`: what `U`'s `From` makes of the value.
public enum IntoByFrom<Made: FromWitness>: IntoWitness {
    public typealias Value = Made.Source
    public typealias Target = Made.Value

    @inlinable
    public static func into(_ value: Made.Source) throws(Panic) -> Made.Value {
        try Made.from(value)
    }

    /// Rust's `into` tracks its caller and hands its location to the `from` it calls.
    @inlinable
    public static func into(_ value: Made.Source, at location: Location) throws(Panic) -> Made.Value {
        try Made.from(value, at: location)
    }
}

/// `From` of an integer for one that holds each of its values: Rust has no other.
public enum IntegerFrom<Source: BinaryInteger, Target: FixedWidthInteger>: FromWitness {
    public typealias Value = Target

    @inlinable
    public static func from(_ value: Source) throws(Panic) -> Target { Target(value) }
}

/// `From<bool>` of an integer: one for `true`, zero for `false`.
public enum IntegerFromBool<Target: FixedWidthInteger>: FromWitness {
    public typealias Value = Target
    public typealias Source = Swift.Bool

    @inlinable
    public static func from(_ value: Swift.Bool) throws(Panic) -> Target { value ? 1 : 0 }
}

/// `From<bool>` of a float: one for `true`, zero for `false`.
public enum FloatFromBool<Target: BinaryFloatingPoint>: FromWitness {
    public typealias Value = Target
    public typealias Source = Swift.Bool

    @inlinable
    public static func from(_ value: Swift.Bool) throws(Panic) -> Target { value ? 1 : 0 }
}

/// `From<char>` of an integer: the character's scalar value.
public enum IntegerFromChar<Target: FixedWidthInteger>: FromWitness {
    public typealias Value = Target
    public typealias Source = Unicode.Scalar

    @inlinable
    public static func from(_ value: Unicode.Scalar) throws(Panic) -> Target { Target(value.value) }
}

/// `From<u8> for char`: the character of that scalar value.
public enum CharFromByte: FromWitness {
    public typealias Value = Unicode.Scalar
    public typealias Source = Swift.UInt8

    @inlinable
    public static func from(_ value: Swift.UInt8) throws(Panic) -> Unicode.Scalar { Unicode.Scalar(value) }
}

/// `From` of an integer for a float that holds each of its values exactly: Rust has no other.
public enum FloatFromInteger<Source: BinaryInteger, Target: BinaryFloatingPoint>: FromWitness {
    public typealias Value = Target

    @inlinable
    public static func from(_ value: Source) throws(Panic) -> Target { Target(value) }
}

/// `From<f32> for f64`, and the like: the same value, exactly.
public enum FloatFromFloat<Source: BinaryFloatingPoint, Target: BinaryFloatingPoint>: FromWitness {
    public typealias Value = Target

    @inlinable
    public static func from(_ value: Source) throws(Panic) -> Target { Target(value) }
}

extension Integer {
    /// `FromStr` of an integer: decimal digits.
    public enum FromStr: FromStrWitness {
        public typealias Value = Number
        public typealias Err = ParseIntError

        /// Its error owns nothing with a destructor.
        public static func _dropErr(_ err: ParseIntError) throws(Panic) {}

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Number, ParseIntError> {
            Integer<Number>.fromStr(text)
        }
    }
}

extension Floating where Number: RustFloat {
    /// `FromStr` of a float, as `str::parse` reads one.
    public enum FromStr: FromStrWitness {
        public typealias Value = Number
        public typealias Err = ParseFloatError

        /// Its error owns nothing with a destructor.
        public static func _dropErr(_ err: ParseFloatError) throws(Panic) {}

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Number, ParseFloatError> {
            Floating<Number>.fromStr(text)
        }
    }
}

extension Boolean {
    /// `FromStr` of `bool`: exactly `true` or `false`.
    public enum FromStr: FromStrWitness {
        public typealias Value = Swift.Bool
        public typealias Err = ParseBoolError

        /// Its error owns nothing with a destructor.
        public static func _dropErr(_ err: ParseBoolError) throws(Panic) {}

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Swift.Bool, ParseBoolError> {
            Boolean.fromStr(text)
        }
    }
}

extension Char {
    /// `FromStr` of `char`: text that is exactly one character.
    public enum FromStr: FromStrWitness {
        public typealias Value = Unicode.Scalar
        public typealias Err = ParseCharError

        /// Its error owns nothing with a destructor.
        public static func _dropErr(_ err: ParseCharError) throws(Panic) {}

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Unicode.Scalar, ParseCharError> {
            Char.fromStr(text)
        }
    }
}

extension RustString {
    /// `FromStr` of `String`: a copy of the text, which never fails.
    public enum FromStr: FromStrWitness {
        public typealias Value = RustString
        public typealias Err = Swift.Never

        /// Its error owns nothing with a destructor.
        public static func _dropErr(_ err: Swift.Never) throws(Panic) {}

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<RustString, Swift.Never> {
            .ok(RustString(text))
        }
    }
}
