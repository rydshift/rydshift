// The standard library's impls of the operator traits for `Cow<str>`, as witnesses: `+` takes the
// left side and gives it back with the right side appended, as its `+=` appends it.

extension Cow where Borrow == Str, Owner == RustString {
    /// `AddAssign` of text, as Rust's: an empty left side becomes the right side; otherwise a
    /// borrow is first made a string with room for both, and the right side pushed onto what it
    /// owns.
    static func appended(_ target: MutRef<Cow<Str, RustString>>, _ rhs: Cow<Str, RustString>) throws(Panic) {
        let left = try target.value.deref(Str.ToOwned.self)
        if left.isEmpty {
            target.value = rhs
            return
        }
        let right = try rhs.deref(Str.ToOwned.self)
        guard !right.isEmpty else { return }
        let owned: RustString
        switch target.value {
        case .Borrowed(let borrowed):
            owned = try RustString.withCapacity(borrowed.len + right.len)
            try owned.pushStr(borrowed)
            target.value = .Owned(owned)
        case .Owned(let string):
            owned = string
        }
        try owned.pushStr(right)
    }

    /// `Add<&str>`.
    public enum AddStr: AddWitness {
        public typealias Value = Cow<Str, RustString>
        public typealias Rhs = Str
        public typealias Output = Cow<Str, RustString>

        public static func add(_ value: Value, _ rhs: Str, at location: Location) throws(Panic) -> Value {
            var held = value
            try Cow<Str, RustString>.appended(MutRef(get: { held }, set: { (written: Value) in held = written }), .Borrowed(rhs))
            return held
        }
    }

    /// `Add<Cow<str>>`.
    public enum AddCow: AddWitness {
        public typealias Value = Cow<Str, RustString>
        public typealias Rhs = Cow<Str, RustString>
        public typealias Output = Cow<Str, RustString>

        public static func add(_ value: Value, _ rhs: Value, at location: Location) throws(Panic) -> Value {
            var held = value
            try Cow<Str, RustString>.appended(MutRef(get: { held }, set: { (written: Value) in held = written }), rhs)
            return held
        }
    }

    /// `AddAssign<&str>`.
    public enum AddAssignStr: AddAssignWitness {
        public typealias Value = Cow<Str, RustString>
        public typealias Rhs = Str

        public static func addAssign(_ target: MutRef<Value>, _ rhs: Str, at location: Location) throws(Panic) {
            try Cow<Str, RustString>.appended(target, .Borrowed(rhs))
        }
    }

    /// `AddAssign<Cow<str>>`.
    public enum AddAssignCow: AddAssignWitness {
        public typealias Value = Cow<Str, RustString>
        public typealias Rhs = Cow<Str, RustString>

        public static func addAssign(_ target: MutRef<Value>, _ rhs: Value, at location: Location) throws(Panic) {
            try Cow<Str, RustString>.appended(target, rhs)
        }
    }
}
