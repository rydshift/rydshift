// `proc_macro` as a translated program reaches it: never from inside a procedural macro, so never
// with the compiler's bridge connected. A stream is only ever the empty one, and every constructor
// of a span or a token asks the bridge and panics as its absence makes it.

/// `proc_macro::TokenStream`: the empty stream, the only one a program with no bridge has.
public struct TokenStream: Sendable, Equatable {
    public init() {}
}

/// `proc_macro::ExpandError`, what `expand_expr` of an empty stream gives.
public struct ExpandError: Sendable, Equatable {
    public init() {}
}

/// The functions of `proc_macro` a translated program reaches.
public enum ProcMacro {
    /// The bridge's own tree and stream handle, which a stream's `FromIterator` and `Extend` make
    /// room for as many of as the iterator's hint says before taking any.
    static let tree = VecGrowth(size: 20, align: 4)
    static let streamHandle = VecGrowth(size: 4, align: 4)

    static let punctuation: Set<Unicode.Scalar> = [
        "=", "<", ">", "!", "~", "+", "-", "*", "/", "%", "^", "&", "|", "@", ".", ",", ";", ":", "#",
        "$", "?", "'",
    ]

    /// `is_available`: whether the program runs inside a procedural macro, which it never does.
    public static func isAvailable() -> Swift.Bool { false }

    /// A function that asks the bridge, its operands evaluated: `Bridge::with`'s `expect` of none.
    public static func bridge<each Operand>(_ operands: repeat each Operand) throws(Panic) -> Never {
        try Panics.raise(
            displayed: Str("procedural macro API is used outside of a procedural macro"),
            at: StdLocations.current.library.procMacroBridge)
    }

    /// `Punct::new`: a character no punctuation is refused, then the bridge asked.
    public static func punctNew(_ character: Unicode.Scalar, _ spacing: Swift.String) throws(Panic) -> Never {
        if !punctuation.contains(character) {
            let written = Array("unsupported character `'".utf8) + Char.escapedDebug(character, quote: "'")
                + Array("'`".utf8)
            try Panics.raise(
                displayed: Str(bytes: written[...]), at: StdLocations.current.library.procMacroPunctNew)
        }
        try bridge()
    }

    /// A float literal's constructor: a value that is not finite refused, as `Display` writes it,
    /// then the bridge asked.
    static func floatLiteral<Value: BinaryFloatingPoint>(_ value: Value, at site: Location) throws(Panic) -> Never {
        if !value.isFinite {
            let written = value.isNaN ? "NaN" : value > 0 ? "inf" : "-inf"
            try Panics.raise(displayed: Str(bytes: Array("Invalid float literal \(written)".utf8)[...]), at: site)
        }
        try bridge()
    }

    public static func f32Unsuffixed(_ value: Swift.Float) throws(Panic) -> Never {
        try floatLiteral(value, at: StdLocations.current.library.procMacroLiteralF32Unsuffixed)
    }

    public static func f32Suffixed(_ value: Swift.Float) throws(Panic) -> Never {
        try floatLiteral(value, at: StdLocations.current.library.procMacroLiteralF32Suffixed)
    }

    public static func f64Unsuffixed(_ value: Swift.Double) throws(Panic) -> Never {
        try floatLiteral(value, at: StdLocations.current.library.procMacroLiteralF64Unsuffixed)
    }

    public static func f64Suffixed(_ value: Swift.Double) throws(Panic) -> Never {
        try floatLiteral(value, at: StdLocations.current.library.procMacroLiteralF64Suffixed)
    }

    /// `TokenStream::new`.
    public static func newStream() -> TokenStream { TokenStream() }

    /// `is_empty`: always, as no stream holds a tree.
    public static func isEmpty(_ stream: TokenStream) -> Swift.Bool { true }

    /// `expand_expr`: an empty stream has nothing to expand.
    public static func expandExpr(_ stream: TokenStream) -> RustResult<TokenStream, ExpandError> {
        .err(ExpandError())
    }

    /// `into_iter`: the trees of the stream, of which there are none.
    public static func intoIter(_ stream: TokenStream) -> Iter<Never> { Elements<Never>.empty() }
}

extension Iter {
    /// What the helpers behind a stream's `FromIterator` and `Extend` do with an iterator: make
    /// room for its hint's lower bound of `held`, then take each item, of which no tree and no
    /// stream holds anything.
    func takenByStream(_ held: VecGrowth, hinted: Location, visited: Location) throws(Panic) {
        _ = try held.checked(try sizeHint(at: hinted).0)
        try forEach({ (_: Item) throws(Panic) in }, at: visited)
    }
}

extension Iter where Item == Never {
    /// `FromIterator<TokenTree>` of a stream.
    public func collectTokenTrees() throws(Panic) -> TokenStream {
        try takenByStream(
            ProcMacro.tree, hinted: StdLocations.current.library.procMacroFromTreesSizeHint,
            visited: StdLocations.current.library.procMacroFromTreesForEach)
        return TokenStream()
    }

    /// `Extend<TokenTree>` of a stream.
    public func extendTrees(into stream: MutRef<TokenStream>) throws(Panic) {
        try takenByStream(
            ProcMacro.tree, hinted: StdLocations.current.library.procMacroExtendTreesSizeHint,
            visited: StdLocations.current.library.procMacroExtendTreesForEach)
    }

    /// `Extend` of a group, a literal, a punctuation or an identifier: the items mapped to trees,
    /// which none of them is, so the mapping forwards the hint and the steps unchanged.
    public func extendItems(into stream: MutRef<TokenStream>) throws(Panic) {
        try extendTrees(into: stream)
    }
}

extension Iter where Item == TokenStream {
    /// `FromIterator<TokenStream>` of a stream.
    public func collectTokenStreams() throws(Panic) -> TokenStream {
        try takenByStream(
            ProcMacro.streamHandle, hinted: StdLocations.current.library.procMacroFromStreamsSizeHint,
            visited: StdLocations.current.library.procMacroFromStreamsForEach)
        return TokenStream()
    }

    /// `Extend<TokenStream>` of a stream.
    public func extendStreams(into stream: MutRef<TokenStream>) throws(Panic) {
        try takenByStream(
            ProcMacro.streamHandle, hinted: StdLocations.current.library.procMacroExtendStreamsSizeHint,
            visited: StdLocations.current.library.procMacroExtendStreamsForEach)
    }
}
