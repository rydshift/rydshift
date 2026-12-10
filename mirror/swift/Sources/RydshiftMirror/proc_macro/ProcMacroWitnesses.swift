// The witnesses of `proc_macro`'s impls: the empty stream's, the error of expanding it, and the
// `FromStr` that asks the bridge to lex.

extension ProcMacro {
    /// `FromStr` of a stream and of a literal, which asks the bridge to lex.
    public enum FromStr<Value>: FromStrWitness {
        public typealias Err = Never

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<Value, Never> {
            try bridge(text)
        }

        public static func _dropErr(_ err: Never) throws(Panic) {}
    }
}

extension TokenStream {
    public enum Clone: CloneWitness {
        public static func clone(_ value: TokenStream, at location: Location) throws(Panic) -> TokenStream {
            value
        }
    }

    public enum Default: DefaultWitness {
        public static func `default`() throws(Panic) -> TokenStream { TokenStream() }
    }

    /// `TokenStream ` and the list of its trees, which is empty.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: TokenStream, _ formatter: Formatter) throws(Panic) -> FmtResult {
            if case .err(let error) = try formatter.writeStr(Str("TokenStream ")) { return .err(error) }
            return try formatter.debugList().finish()
        }
    }

    /// The text of no tokens, which writes nothing, padded or not.
    public enum Display: DisplayWitness {
        public static func fmt(_ value: TokenStream, _ formatter: Formatter) throws(Panic) -> FmtResult {
            .ok(())
        }
    }

    public typealias FromStr = ProcMacro.FromStr<TokenStream>

    /// `IntoIterator`: the trees of the stream, of which there are none.
    public enum IntoIterator: IntoIteratorWitness {
        public typealias Value = TokenStream
        public typealias Item = Never
        public typealias IntoIter = Iter<Never>
        public typealias IntoIterBound0 = IteratingAs<Never, Iter<Never>>

        public static func intoIter(_ value: TokenStream) throws(Panic) -> Iter<Never> {
            ProcMacro.intoIter(value)
        }

        public static func _dropIntoIter(_ iterator: Iter<Never>) throws(Panic) {}
        public static func _dropValue(_ iterable: TokenStream) throws(Panic) {}
    }

    /// `FromIterator<TokenTree>`.
    public enum FromTrees: FromIteratorWitness {
        public typealias Value = TokenStream
        public typealias Item = Never

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(
            _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> TokenStream where Witness0.Value == Iterable, Witness0.Item == Never {
            try madeIterator(iterable, witness0).collectTokenTrees()
        }
    }

    /// `FromIterator<TokenStream>`.
    public enum FromStreams: FromIteratorWitness {
        public typealias Value = TokenStream
        public typealias Item = TokenStream

        public static func fromIter<Iterable, Witness0: IntoIteratorWitness>(
            _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) -> TokenStream where Witness0.Value == Iterable, Witness0.Item == TokenStream {
            try madeIterator(iterable, witness0).collectTokenStreams()
        }
    }

    /// `Extend<TokenTree>`.
    public enum ExtendTrees: ExtendWitness {
        public typealias Value = TokenStream
        public typealias Item = Never

        public static func extend<Iterable, Witness0: IntoIteratorWitness>(
            _ value: MutRef<TokenStream>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Never {
            try madeIterator(iterable, witness0).extendTrees(into: value)
        }
    }

    /// `Extend` of a group, a literal, a punctuation or an identifier: the items mapped to trees.
    public enum ExtendItems: ExtendWitness {
        public typealias Value = TokenStream
        public typealias Item = Never

        public static func extend<Iterable, Witness0: IntoIteratorWitness>(
            _ value: MutRef<TokenStream>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == Never {
            try madeIterator(iterable, witness0).extendItems(into: value)
        }
    }

    /// `Extend<TokenStream>`.
    public enum ExtendStreams: ExtendWitness {
        public typealias Value = TokenStream
        public typealias Item = TokenStream

        public static func extend<Iterable, Witness0: IntoIteratorWitness>(
            _ value: MutRef<TokenStream>, _ iterable: Iterable, _ witness0: Witness0.Type, at location: Location
        ) throws(Panic) where Witness0.Value == Iterable, Witness0.Item == TokenStream {
            try madeIterator(iterable, witness0).extendStreams(into: value)
        }
    }
}

extension ExpandError {
    public enum Debug: DebugWitness {
        public static func fmt(_ value: ExpandError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("ExpandError"))
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: ExpandError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("macro expansion failed"))
        }
    }

    public enum Error: ErrorWitness {
        public typealias Bound0 = Debug
        public typealias Bound1 = Display
    }
}
