// An owned string Rust allocates from text it borrows has a buffer of its own. `Array` of a slice
// that spans a whole array shares its storage, which no crate that places no text can tell from a
// copy; a crate that reads where text lies is handed these, which copy into storage of their own.

extension Str {
    /// The bytes copied into storage of their own, which nothing else shares; empty text has none,
    /// as Rust's empty buffer dangles.
    var ownedBytes: [UInt8] {
        var copied: [UInt8] = []
        if bytes.isEmpty { return copied }
        copied.reserveCapacity(bytes.count)
        copied.append(contentsOf: bytes)
        return copied
    }

    /// `ToOwned` of `str` where the crate reads where text lies: a string of a copy of its own.
    public enum PlacedToOwned: ToOwnedWitness {
        public typealias Value = Str
        public typealias Owned = RustString

        public static func toOwned(_ value: Str) throws(Panic) -> RustString {
            RustString(ownedCopyOf: value)
        }

        public static func toOwned(_ value: Str, _ dropping: ((RustString) throws(Panic) -> Void)?) throws(Panic)
            -> RustString
        {
            RustString(ownedCopyOf: value)
        }

        public static func borrow(_ owned: RustString) throws(Panic) -> Str { owned.str }

        public static func cloneInto(
            _ value: Str, _ target: MutRef<RustString>, _ dropping: ((RustString) throws(Panic) -> Void)?
        ) throws(Panic) {
            try Str.ToOwned.cloneInto(value, target, dropping)
        }
    }

    /// `Display` of `str` where the crate reads where text lies, whose `to_string` is a copy of
    /// its own.
    public enum PlacedDisplay: DisplayWitness {
        public typealias Value = Str

        public static func _toString(_ value: Str) throws(Panic) -> RustString {
            RustString(ownedCopyOf: value)
        }

        public static func fmt(_ value: Str, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Str.Display.fmt(value, formatter)
        }
    }
}

extension RustString {
    /// `String::from`, `to_string` and `to_owned` of borrowed text, in storage of its own.
    public convenience init(ownedCopyOf text: Str) {
        self.init(bytes: text.ownedBytes, cap: Swift.UInt(text.bytes.count))
    }

    /// `format!` where the crate reads where text lies: text with no arguments is copied.
    public static func placedFormat(_ arguments: Arguments) throws(Panic) -> RustString {
        if let text = arguments.asStr() { return RustString(ownedCopyOf: text) }
        return try format(arguments)
    }

    /// `FromStr` of `String` where the crate reads where text lies.
    public static func placedFromStr(_ text: Str) -> RustResult<RustString, Never> {
        .ok(RustString(ownedCopyOf: text))
    }

    /// `Clone` of a string where the crate reads where text lies: a copy of its own.
    public enum PlacedClone: CloneWitness {
        public typealias Value = RustString

        public static func clone(_ value: RustString, at location: Location) throws(Panic) -> RustString {
            RustString(ownedCopyOf: value.str)
        }

        public static func cloneFrom(_ value: inout RustString, _ source: RustString, at location: Location) throws(Panic) {
            try RustString.Clone.cloneFrom(&value, source, at: location)
        }
    }

    /// `Display` of a string where the crate reads where text lies, whose `to_string` is a copy
    /// of its own.
    public enum PlacedDisplay: DisplayWitness {
        public typealias Value = RustString

        public static func _toString(_ value: RustString) throws(Panic) -> RustString {
            RustString(ownedCopyOf: value.str)
        }

        public static func fmt(_ value: RustString, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Str.Display.fmt(value.str, formatter)
        }
    }

    /// `FromStr` of `String` where the crate reads where text lies.
    public enum PlacedFromStr: FromStrWitness {
        public typealias Value = RustString
        public typealias Err = Swift.Never

        /// Its error owns nothing with a destructor.
        public static func _dropErr(_ err: Swift.Never) throws(Panic) {}

        public static func fromStr(_ text: Str) throws(Panic) -> RustResult<RustString, Swift.Never> {
            .ok(RustString(ownedCopyOf: text))
        }
    }
}

extension Cow where Borrow == Str, Owner == RustString {
    /// `into_owned` of text where the crate reads where text lies: the string it owns, or a copy
    /// of its own of the text it borrows.
    public func placedIntoString() -> RustString {
        switch self {
        case .Borrowed(let borrowed): RustString(ownedCopyOf: borrowed)
        case .Owned(let owned): owned
        }
    }
}

extension StringOfText {
    /// `From<&str>`, `From<&mut str>` and `From<&String>` of `String` where the crate reads where
    /// text lies: a copy of its own.
    public enum Placed: FromWitness {
        public typealias Value = RustString
        public typealias Source = Read.Value

        public static func from(_ value: Read.Value) throws(Panic) -> RustString {
            RustString(ownedCopyOf: Read.text(value))
        }
    }
}

extension StringOfCow {
    /// `From<Cow<str>>` of `String` where the crate reads where text lies.
    public enum Placed: FromWitness {
        public typealias Value = RustString
        public typealias Source = Cow<Str, RustString>

        public static func from(_ value: Cow<Str, RustString>) throws(Panic) -> RustString {
            value.placedIntoString()
        }
    }
}

extension BoxOfCowText {
    /// `From<Cow<str>>` of `Box<str>` where the crate reads where text lies.
    public enum Placed: FromWitness {
        public typealias Value = Box<Str>
        public typealias Source = Cow<Str, RustString>

        public static func from(_ value: Cow<Str, RustString>) throws(Panic) -> Box<Str> {
            Box(value.placedIntoString().str)
        }
    }
}

/// `String`'s `FromIterator` of `Cow`s where the crate reads where text lies: the string the
/// first makes, of its own where it borrows, extended by the rest.
extension Iter where Item == Cow<Str, RustString> {
    public func collectPlacedString() throws(Panic) -> RustString {
        let first = try owning { () throws(Panic) -> Cow<Str, RustString>? in
            try next(at: StdLocations.current.iterators.stringFromCowsNext)
        }
        guard let first else {
            try drop()
            return RustString()
        }
        let text = first.placedIntoString()
        try text.extendCows(self)
        return text
    }
}

/// The same inside an option's or a result's `FromIterator`, through the shunt that stops at the
/// first `None` or `Err`.
extension Iter {
    public func collectOptionPlacedString() throws(Panic) -> RustString? where Item == Cow<Str, RustString>? {
        let shunt = Shunt(self, optionBranch, someOf)
        let text = try shunt.collectPlacedString()
        return shunt.residual == nil ? text : nil
    }

    public func collectResultPlacedString<Failure>() throws(Panic) -> RustResult<RustString, Failure>
    where Item == RustResult<Cow<Str, RustString>, Failure> {
        let shunt = Shunt(self, resultBranch, okOf)
        let text = try shunt.collectPlacedString()
        if let failure = shunt.residual { return .err(failure) }
        return .ok(text)
    }
}
