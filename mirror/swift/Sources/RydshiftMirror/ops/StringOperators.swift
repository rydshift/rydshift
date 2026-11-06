// The standard library's impls of the operator traits for `String`, as witnesses.

extension RustString {
    /// `Add<&str>`: the text pushed onto the string it takes, which it gives back.
    public enum Add: AddWitness {
        public typealias Value = RustString
        public typealias Rhs = Str
        public typealias Output = RustString

        public static func add(_ value: RustString, _ rhs: Str, at location: Location) throws(Panic) -> RustString {
            try value.pushStr(rhs)
            return value
        }
    }

    public typealias AddAssign = AddAssigning<Add>
}
