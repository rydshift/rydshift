/// An enum the runtime holds as its variant's name: a `Delimiter`, a `Spacing`, an `FpCategory`,
/// an `IntErrorKind`.
public enum NamedVariant {
    /// The derived `Debug` of a variant with no fields, which writes its name by `write_str`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: Swift.String, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str(bytes: Array(value.utf8)[...]))
        }
    }

    /// `IntErrorKind`'s derived `Hash`, which writes where Rust declares the variant as an `isize`.
    public enum IntErrorKindHash: HashWitness {
        public typealias Value = Swift.String

        static let declared = ["Empty", "InvalidDigit", "PosOverflow", "NegOverflow", "Zero", "NotAPowerOfTwo"]

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Swift.String, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            guard let discriminant = declared.firstIndex(of: value) else {
                fatalError("rydshift: an IntErrorKind Rust does not declare: \(value)")
            }
            try Hashing.writeIsize(state, discriminant)
        }
    }
}
