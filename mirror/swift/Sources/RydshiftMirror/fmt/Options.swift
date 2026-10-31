/// `Formatter`'s methods a program calls of its options and its padding, taking text as Rust's do.
extension Formatter {
    /// `Formatter::width`.
    public var widthCount: Swift.UInt? {
        width.map { (count: Int) in Swift.UInt(count) }
    }

    /// `Formatter::precision`.
    public var precisionCount: Swift.UInt? {
        precision.map { (count: Int) in Swift.UInt(count) }
    }

    /// `Formatter::pad` of text.
    public func pad(_ text: Str) throws(Panic) -> FmtResult {
        try pad(Array(text.bytes))
    }

    /// `Formatter::pad_integral` of text.
    public func padIntegral(_ nonNegative: Swift.Bool, _ prefix: Str, _ digits: Str) throws(Panic) -> FmtResult {
        try padIntegral(nonNegative, Array(prefix.bytes), Array(digits.bytes))
    }
}

extension Arguments {
    /// `Arguments::as_str`: the text of arguments made of nothing but it, as `format_args!` makes
    /// them of a template with no placeholders.
    public func asStr() -> Str? {
        guard arguments.isEmpty, template.count == 1, case .text(let text)? = template.first else {
            return nil
        }
        return text
    }
}
