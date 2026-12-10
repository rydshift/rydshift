import Foundation
import RydshiftMirror

/// Returns a platform character for the binding parity fixture.
public func bridgedCharacter(_ value: Character) -> Character {
    value
}

/// 128-bit integers handed through Swift's own and given back.
public func bridgedWide(_ signed: Int128, _ unsigned: UInt128) -> (Int128, UInt128) {
    (signed, unsigned)
}

/// What a binding of a tuple of one part is handed: the part.
public func bridgedSingle(_ value: UInt32) -> UInt32 {
    value
}

/// How a value crosses between its Rust representation and Swift's, as each conversion of an
/// Apple binding crosses it. Text and bytes are copied each way; a count is checked.
public enum Bridge {
    /// A Rust `char` as Swift's character.
    public static func platformChar(_ value: Unicode.Scalar) -> Character {
        Character(value)
    }

    /// A Swift character as Rust's `char`, where it consists of one Unicode scalar.
    public static func rustChar(_ value: Character) -> Unicode.Scalar {
        let scalars = value.unicodeScalars
        guard scalars.count == 1, let scalar = scalars.first else {
            fatalError("rydshift: the platform gave a character made of \(scalars.count) Unicode scalars for a Rust `char`")
        }
        return scalar
    }

    /// A `usize` the program hands a framework, which counts in `Int`: one past it panics where
    /// the binding is called.
    public static func platformCount(_ count: UInt, at location: Location) throws(Panic) -> Int {
        guard let counted = Int(exactly: count) else {
            try Panics.raise("a count of \(count) is past what Swift's `Int` holds", at: location)
        }
        return counted
    }

    /// A `usize` Rust gives back to the platform calling into it, where no Rust frame is left to
    /// panic in: one past `Int` ends the process.
    public static func platformCount(entering count: UInt) -> Int {
        guard let counted = Int(exactly: count) else {
            fatalError("rydshift: Rust gave the platform a count of \(count), past what Swift's `Int` holds")
        }
        return counted
    }

    /// A count a framework gives, as a `usize`. A negative one breaks what the binding promises,
    /// which Rust has no panic for: it ends the process.
    public static func rustCount(_ count: Int) -> UInt {
        guard let counted = UInt(exactly: count) else {
            fatalError("rydshift: the platform gave a negative count, \(count), for a `usize`")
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
        Vec(elements: Array(data), growth: .bytes)
    }

    /// A `Vec<T>` as an array of what `convert` makes of each element, in order.
    public static func platformArray<Element, Output>(
        _ values: Vec<Element>, _ convert: (Element) throws(Panic) -> Output
    ) throws(Panic) -> [Output] {
        try platformArray(values.elements[...], convert)
    }

    /// A `&[T]` as an array of what `convert` makes of each element, in order.
    public static func platformArray<Element, Output>(
        _ values: ArraySlice<Element>, _ convert: (Element) throws(Panic) -> Output
    ) throws(Panic) -> [Output] {
        var converted: [Output] = []
        converted.reserveCapacity(values.count)
        for value in values {
            converted.append(try convert(value))
        }
        return converted
    }

    /// An array a framework gives, as a `Vec` of what `convert` makes of each element.
    public static func rustVec<Element, Output>(
        _ values: [Element], _ growth: VecGrowth, _ convert: (Element) throws(Panic) -> Output
    ) throws(Panic) -> Vec<Output> {
        var converted: [Output] = []
        converted.reserveCapacity(values.count)
        for value in values {
            converted.append(try convert(value))
        }
        return Vec(elements: converted, growth: growth)
    }

    /// What a raw value the program hands a framework makes of its enum, which a value it has no
    /// case of does not: that panics where the binding is called.
    public static func raw<Element>(_ made: Element?, of type: String, at location: Location) throws(Panic) -> Element {
        guard let made else {
            try Panics.raise("no case of `\(type)` has this raw value", at: location)
        }
        return made
    }

    /// The same of a raw value Rust gives back to the platform calling into it, where no Rust
    /// frame is left to panic in: one of no case ends the process.
    public static func raw<Element>(entering made: Element?, of type: String) -> Element {
        guard let made else {
            fatalError("rydshift: Rust gave the platform a raw value no case of `\(type)` has")
        }
        return made
    }

    /// The Rust variant of a case of an enum of Swift's: `rust` holds each variant, in the order
    /// `platform` holds its case.
    public static func cased<Case: Equatable, Variant>(
        _ value: Case, _ platform: [Case], _ rust: [Variant], of type: String
    ) -> Variant {
        guard let index = platform.firstIndex(of: value), index < rust.count else {
            fatalError("rydshift: the platform gave a case of `\(type)` that the Rust enum has no variant of")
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
    public static func result<Element, Output>(
        _ call: () async throws -> Element, _ convert: (Element) throws(Panic) -> Output
    ) async throws(Panic) -> RustResult<Output, any Error> {
        let given: Element
        do {
            given = try await call()
        } catch {
            return .err(error)
        }
        return .ok(try convert(given))
    }

    /// What a call that throws gives, as `Result<T, Error>` of what `convert` makes of it.
    public static func result<Element, Output>(
        _ call: () throws -> Element, _ convert: (Element) throws(Panic) -> Output
    ) throws(Panic) -> RustResult<Output, any Error> {
        let given: Element
        do {
            given = try call()
        } catch {
            return .err(error)
        }
        return .ok(try convert(given))
    }
}
