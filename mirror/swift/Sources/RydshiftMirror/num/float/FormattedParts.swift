// A number as `flt2dec` renders it: its sign and its parts (`core::num::fmt`), which
// `Formatter::pad_formatted_parts` writes one `write_str` each, so a writer of the crate's sees
// the pieces Rust's does.

/// A part: text written as it is (`Copy`, or `Num`'s digits), or a run of zeros (`Zero`).
enum FormattedPart: Equatable {
    case text([UInt8])
    case zeros(Int)

    /// What it writes, in bytes, all of them ASCII.
    var count: Int {
        switch self {
        case .text(let bytes): bytes.count
        case .zeros(let count): count
        }
    }
}

/// `numfmt::Formatted`: the sign, then the parts.
struct FormattedParts {
    let sign: [UInt8]
    let parts: [FormattedPart]

    /// What it writes, in bytes.
    var count: Int { parts.reduce(sign.count) { (length, part) in length + part.count } }

    /// The ASCII digits of `digits`, each a digit's value.
    static func ascii(_ digits: [UInt8]) -> [UInt8] {
        digits.map { (digit: UInt8) in digit + 0x30 }
    }

    /// `digits_to_dec_str`: the value 0.`digits` × 10^`exp`, `digits` in ASCII, with at least
    /// `fraction` digits after the point, zeros where `digits` has none.
    static func decimal(_ digits: [UInt8], _ exp: Int, _ fraction: Int) -> [FormattedPart] {
        if exp <= 0 {
            var parts: [FormattedPart] = [.text(Array("0.".utf8)), .zeros(-exp), .text(digits)]
            if fraction > digits.count && fraction - digits.count > -exp {
                parts.append(.zeros(fraction - digits.count + exp))
            }
            return parts
        }
        if exp < digits.count {
            var parts: [FormattedPart] = [
                .text(Array(digits[..<exp])), .text([0x2E]), .text(Array(digits[exp...])),
            ]
            if fraction > digits.count - exp { parts.append(.zeros(fraction - (digits.count - exp))) }
            return parts
        }
        var parts: [FormattedPart] = [.text(digits), .zeros(exp - digits.count)]
        if fraction > 0 { parts += [.text([0x2E]), .zeros(fraction)] }
        return parts
    }

    /// `digits_to_exp_str`: the value 0.`digits` × 10^`exp`, `digits` in ASCII, as `d.ddd` and
    /// an exponent after `letter`, with at least `least` digits, zeros where `digits` has none.
    static func exponent(_ digits: [UInt8], _ exp: Int, _ least: Int, _ letter: UInt8) -> [FormattedPart] {
        var parts: [FormattedPart] = [.text(Array(digits.prefix(1)))]
        if digits.count > 1 || least > 1 {
            parts += [.text([0x2E]), .text(Array(digits.dropFirst()))]
            if least > digits.count { parts.append(.zeros(least - digits.count)) }
        }
        let shown = exp - 1
        parts.append(.text(shown < 0 ? [letter, 0x2D] : [letter]))
        parts.append(.text(Array(Swift.String(shown.magnitude).utf8)))
        return parts
    }

    /// A zero's parts with `fraction` digits after the point.
    static func zeroDecimal(_ fraction: Int) -> [FormattedPart] {
        fraction > 0 ? [.text(Array("0.".utf8)), .zeros(fraction)] : [.text([0x30])]
    }

    /// A zero's parts in exponent notation with `digits` digits, as `to_exact_exp_str` writes it.
    static func zeroExponent(_ digits: Int, _ letter: UInt8) -> [FormattedPart] {
        digits > 1 ? [.text(Array("0.".utf8)), .zeros(digits - 1), .text([letter, 0x30])] : [.text([0x30, letter, 0x30])]
    }

    /// `estimate_max_buf_len`: the most significant digits an exact rendering of a float of the
    /// binary exponent `exp`, as `flt2dec::decode` gives it, has.
    static func maxDigits(_ exp: Int) -> Int {
        21 + (((exp < 0 ? -12 : 5) * exp) >> 4)
    }
}

extension Formatter {
    /// `Formatter::write_formatted_parts`: the sign, then each part by its own `write_str`, a run
    /// of zeros 64 at a time.
    func writeFormatted(_ formatted: FormattedParts) throws(Panic) -> FmtResult {
        if !formatted.sign.isEmpty, case .err(let error) = try written(formatted.sign) { return .err(error) }
        let zeroes = [UInt8](repeating: 0x30, count: 64)
        for part in formatted.parts {
            switch part {
            case .text(let bytes):
                if case .err(let error) = try written(bytes) { return .err(error) }
            case .zeros(var count):
                while count > zeroes.count {
                    if case .err(let error) = try written(zeroes) { return .err(error) }
                    count -= zeroes.count
                }
                if count > 0, case .err(let error) = try written(zeroes[..<count]) { return .err(error) }
            }
        }
        return .ok(())
    }

    /// `Formatter::pad_formatted_parts`: `formatted` padded to the width. With `0`, the sign goes
    /// first and the rest is padded with zeros, as though it had none.
    func padFormatted(_ formatted: FormattedParts) throws(Panic) -> FmtResult {
        guard let width, width != 0 else { return try writeFormatted(formatted) }
        var shown = formatted
        var remaining = width
        let options = (fill, align)
        defer { (fill, align) = options }
        if zeroPad {
            if case .err(let error) = try written(formatted.sign) { return .err(error) }
            shown = FormattedParts(sign: [], parts: formatted.parts)
            remaining = Swift.max(width - formatted.sign.count, 0)
            fill = "0"
            align = .right
        }
        let length = shown.count
        if remaining <= length { return try writeFormatted(shown) }
        let after: Int
        switch try padding(remaining - length, .right) {
        case .ok(let count): after = count
        case .err(let error): return .err(error)
        }
        if case .err(let error) = try writeFormatted(shown) { return .err(error) }
        return try fills(after)
    }
}
