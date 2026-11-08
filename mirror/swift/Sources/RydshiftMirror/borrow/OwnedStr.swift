extension Str {
    /// `ToOwned` of `str`: a `String` of a copy of the text, which a borrow of is its text.
    public enum ToOwned: ToOwnedWitness {
        public typealias Value = Str
        public typealias Owned = RustString

        public static func toOwned(_ value: Str) throws(Panic) -> RustString { RustString(value) }

        public static func toOwned(_ value: Str, _ dropping: ((RustString) throws(Panic) -> Void)?) throws(Panic)
            -> RustString
        {
            RustString(value)
        }

        public static func borrow(_ owned: RustString) throws(Panic) -> Str { owned.str }
    }
}
