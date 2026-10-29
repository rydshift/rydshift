import Foundation
import RydshiftMirror

/// How a value crosses between its Rust representation and Swift's, as each conversion of an
/// Apple binding crosses it. Text and bytes are copied each way; a count is checked.
public enum Bridge {
    /// A `usize` handed to a framework, which counts in `Int`.
    public static func platformCount(_ count: UInt) throws(Panic) -> Int {
        guard let counted = Int(exactly: count) else {
            throw Panic("a count of \(count) is past what Swift's `Int` holds")
        }
        return counted
    }

    /// A count a framework gives, as a `usize`.
    public static func rustCount(_ count: Int) throws(Panic) -> UInt {
        guard let counted = UInt(exactly: count) else {
            throw Panic("the platform gave a negative count, \(count), for a `usize`")
        }
        return counted
    }

    /// `&str` as Swift's text: Rust's is UTF-8, which Swift reads exactly.
    public static func platformText(_ text: Str) -> String {
        String(decoding: text.bytes, as: UTF8.self)
    }

    /// `String` as Swift's text.
    public static func platformText(_ text: RustString) -> String {
        String(decoding: text.bytes, as: UTF8.self)
    }

    /// Swift's text as a `String`: its UTF-8.
    public static func rustText(_ text: String) -> RustString {
        RustString(bytes: Array(text.utf8))
    }

    /// `Vec<u8>` as Foundation's `Data`.
    public static func platformData(_ bytes: Vec<UInt8>) -> Data {
        Data(bytes.elements)
    }

    /// `&[u8]` as Foundation's `Data`.
    public static func platformData(_ bytes: ArraySlice<UInt8>) -> Data {
        Data(bytes)
    }

    /// Foundation's `Data` as a `Vec<u8>`.
    public static func rustData(_ data: Data) -> Vec<UInt8> {
        Vec(elements: Array(data))
    }

    /// A `Vec<T>` as an array of what `convert` makes of each element, in order.
    public static func platformArray<T, U>(
        _ values: Vec<T>, _ convert: (T) throws(Panic) -> U
    ) throws(Panic) -> [U] {
        try platformArray(values.elements[...], convert)
    }

    /// A `&[T]` as an array of what `convert` makes of each element, in order.
    public static func platformArray<T, U>(
        _ values: ArraySlice<T>, _ convert: (T) throws(Panic) -> U
    ) throws(Panic) -> [U] {
        var converted: [U] = []
        converted.reserveCapacity(values.count)
        for value in values {
            converted.append(try convert(value))
        }
        return converted
    }

    /// An array a framework gives, as a `Vec` of what `convert` makes of each element.
    public static func rustVec<T, U>(
        _ values: [T], _ convert: (T) throws(Panic) -> U
    ) throws(Panic) -> Vec<U> {
        var converted: [U] = []
        converted.reserveCapacity(values.count)
        for value in values {
            converted.append(try convert(value))
        }
        return Vec(elements: converted)
    }

    /// What a raw value of an enum makes, which a value it has no case of does not.
    public static func raw<T>(_ made: T?, of type: String) throws(Panic) -> T {
        guard let made else {
            throw Panic("no case of `\(type)` has this raw value")
        }
        return made
    }

    /// The Rust variant of a case of an enum of Swift's: `rust` holds each variant, in the order
    /// `platform` holds its case.
    public static func cased<Case: Equatable, Variant>(
        _ value: Case, _ platform: [Case], _ rust: [Variant], of type: String
    ) throws(Panic) -> Variant {
        guard let index = platform.firstIndex(of: value), index < rust.count else {
            throw Panic("the platform gave a case of `\(type)` that the Rust enum has no variant of")
        }
        return rust[index]
    }

    /// Where a token's proof does not hold, which no program reaches: a token is made only where
    /// the platform has what it proves.
    public static func unavailable() -> Never {
        fatalError("an availability token was made where what it proves is not")
    }

    /// What a call Swift awaits that throws gives, as `Result<T, Error>` of what `convert` makes
    /// of it, on the main actor its future's task runs on.
    @MainActor
    public static func result<T, U>(
        _ call: () async throws -> T, _ convert: (T) throws(Panic) -> U
    ) async throws(Panic) -> RustResult<U, any Error> {
        let given: T
        do {
            given = try await call()
        } catch {
            return .err(error)
        }
        return .ok(try convert(given))
    }

    /// What a call that throws gives, as `Result<T, Error>` of what `convert` makes of it.
    public static func result<T, U>(
        _ call: () throws -> T, _ convert: (T) throws(Panic) -> U
    ) throws(Panic) -> RustResult<U, any Error> {
        let given: T
        do {
            given = try call()
        } catch {
            return .err(error)
        }
        return .ok(try convert(given))
    }
}
