#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// What `f32` and `f64` are on this platform beside their arithmetic: their bits, and the C
/// library's math, which Rust's float methods call through LLVM's intrinsics as these do.
public protocol RustFloat: BinaryFloatingPoint & LosslessStringConvertible {
    associatedtype Bits: FixedWidthInteger & UnsignedInteger
    associatedtype SignedBits: FixedWidthInteger & SignedInteger

    var bits: Bits { get }
    init(bits: Bits)
    var signedBits: SignedBits { get }

    /// `180 / π` and `π / 180`, rounded as Rust's constants of this type are.
    static var degreesPerRadian: Self { get }
    static var radiansPerDegree: Self { get }

    static func cPow(_ base: Self, _ exponent: Self) -> Self
    static func cExp(_ value: Self) -> Self
    static func cExp2(_ value: Self) -> Self
    static func cExpm1(_ value: Self) -> Self
    static func cLog(_ value: Self) -> Self
    static func cLog1p(_ value: Self) -> Self
    static func cLog2(_ value: Self) -> Self
    static func cLog10(_ value: Self) -> Self
    static func cCbrt(_ value: Self) -> Self
    static func cHypot(_ value: Self, _ other: Self) -> Self
    static func cSin(_ value: Self) -> Self
    static func cCos(_ value: Self) -> Self
    static func cTan(_ value: Self) -> Self
    static func cAsin(_ value: Self) -> Self
    static func cAcos(_ value: Self) -> Self
    static func cAtan(_ value: Self) -> Self
    static func cAtan2(_ value: Self, _ other: Self) -> Self
    static func cSinh(_ value: Self) -> Self
    static func cCosh(_ value: Self) -> Self
    static func cTanh(_ value: Self) -> Self
    static func cAsinh(_ value: Self) -> Self
    static func cAcosh(_ value: Self) -> Self
}

extension Double: RustFloat {
    public var bits: UInt64 { bitPattern }
    public init(bits: UInt64) { self.init(bitPattern: bits) }
    public var signedBits: Int64 { Int64(bitPattern: bitPattern) }

    public static var degreesPerRadian: Double { 180.0 / Double.pi }
    public static var radiansPerDegree: Double { Double.pi / 180.0 }

    public static func cPow(_ base: Double, _ exponent: Double) -> Double { pow(base, exponent) }
    public static func cExp(_ value: Double) -> Double { exp(value) }
    public static func cExp2(_ value: Double) -> Double { exp2(value) }
    public static func cExpm1(_ value: Double) -> Double { expm1(value) }
    public static func cLog(_ value: Double) -> Double { log(value) }
    public static func cLog1p(_ value: Double) -> Double { log1p(value) }
    public static func cLog2(_ value: Double) -> Double { log2(value) }
    public static func cLog10(_ value: Double) -> Double { log10(value) }
    public static func cCbrt(_ value: Double) -> Double { cbrt(value) }
    public static func cHypot(_ value: Double, _ other: Double) -> Double { hypot(value, other) }
    public static func cSin(_ value: Double) -> Double { sin(value) }
    public static func cCos(_ value: Double) -> Double { cos(value) }
    public static func cTan(_ value: Double) -> Double { tan(value) }
    public static func cAsin(_ value: Double) -> Double { asin(value) }
    public static func cAcos(_ value: Double) -> Double { acos(value) }
    public static func cAtan(_ value: Double) -> Double { atan(value) }
    public static func cAtan2(_ value: Double, _ other: Double) -> Double { atan2(value, other) }
    public static func cSinh(_ value: Double) -> Double { sinh(value) }
    public static func cCosh(_ value: Double) -> Double { cosh(value) }
    public static func cTanh(_ value: Double) -> Double { tanh(value) }
    public static func cAsinh(_ value: Double) -> Double { asinh(value) }
    public static func cAcosh(_ value: Double) -> Double { acosh(value) }
}

extension Float: RustFloat {
    public var bits: UInt32 { bitPattern }
    public init(bits: UInt32) { self.init(bitPattern: bits) }
    public var signedBits: Int32 { Int32(bitPattern: bitPattern) }

    /// Rust's `f32` writes `180 / π` out, since the quotient of the rounded `π` is not the
    /// nearest `f32` to it.
    public static var degreesPerRadian: Float { 57.2957795130823208767981548141051703 }
    public static var radiansPerDegree: Float { Float.pi / 180.0 }

    public static func cPow(_ base: Float, _ exponent: Float) -> Float { pow(base, exponent) }
    public static func cExp(_ value: Float) -> Float { exp(value) }
    public static func cExp2(_ value: Float) -> Float { exp2(value) }
    public static func cExpm1(_ value: Float) -> Float { expm1(value) }
    public static func cLog(_ value: Float) -> Float { log(value) }
    public static func cLog1p(_ value: Float) -> Float { log1p(value) }
    public static func cLog2(_ value: Float) -> Float { log2(value) }
    public static func cLog10(_ value: Float) -> Float { log10(value) }
    public static func cCbrt(_ value: Float) -> Float { cbrt(value) }
    public static func cHypot(_ value: Float, _ other: Float) -> Float { hypot(value, other) }
    public static func cSin(_ value: Float) -> Float { sin(value) }
    public static func cCos(_ value: Float) -> Float { cos(value) }
    public static func cTan(_ value: Float) -> Float { tan(value) }
    public static func cAsin(_ value: Float) -> Float { asin(value) }
    public static func cAcos(_ value: Float) -> Float { acos(value) }
    public static func cAtan(_ value: Float) -> Float { atan(value) }
    public static func cAtan2(_ value: Float, _ other: Float) -> Float { atan2(value, other) }
    public static func cSinh(_ value: Float) -> Float { sinh(value) }
    public static func cCosh(_ value: Float) -> Float { cosh(value) }
    public static func cTanh(_ value: Float) -> Float { tanh(value) }
    public static func cAsinh(_ value: Float) -> Float { asinh(value) }
    public static func cAcosh(_ value: Float) -> Float { acosh(value) }
}
