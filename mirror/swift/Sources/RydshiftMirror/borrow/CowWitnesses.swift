/// The standard library's impls of `Cow`, each handed the `ToOwned` of what it borrows: all but
/// `Clone`, `Debug`, `Display` and `Default` are those of what it dereferences to.
extension Cow {
    /// What it borrows, or by `Owning` a borrow of what it owns.
    public enum Deref<Owning: ToOwnedWitness>: DerefWitness where Owning.Value == B, Owning.Owned == O {
        public typealias Value = Cow<B, O>
        public typealias Target = B

        public static func deref(_ value: Cow<B, O>) throws(Panic) -> B { try value.deref(Owning.self) }
    }

    /// `AsRef<B>` and `Borrow<B>`: what it dereferences to.
    public enum Viewed<Owning: ToOwnedWitness>: AsRefWitness, BorrowWitness
    where Owning.Value == B, Owning.Owned == O {
        public typealias Value = Cow<B, O>
        public typealias Target = B
        public typealias Borrowed = B

        public static func asRef(_ value: Cow<B, O>) throws(Panic) -> B { try value.deref(Owning.self) }

        public static func borrow(_ value: Cow<B, O>) throws(Panic) -> B { try value.deref(Owning.self) }
    }

    /// A borrow stays the borrow; what it owns is `to_owned` of its borrow.
    public enum Clone<Owning: ToOwnedWitness>: CloneWitness where Owning.Value == B, Owning.Owned == O {
        public typealias Value = Cow<B, O>

        public static func clone(_ value: Cow<B, O>, at location: Location) throws(Panic) -> Cow<B, O> {
            switch value {
            case .Borrowed(let borrowed): return .Borrowed(borrowed)
            case .Owned(let owned): return .Owned(try Owning.toOwned(Owning.borrow(owned), nil))
            }
        }
    }

    public enum PartialEq<Inner: PartialEqWitness, Owning: ToOwnedWitness, OtherOwning: ToOwnedWitness>:
        PartialEqWitness
    where Inner.Value == B, Owning.Value == B, Owning.Owned == O, OtherOwning.Value == Inner.Other {
        public typealias Value = Cow<B, O>
        public typealias Other = Cow<Inner.Other, OtherOwning.Owned>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Inner.eq(
                try value.deref(Owning.self), try other.deref(OtherOwning.self),
                at: StdLocations.current.library.cowEqValue)
        }
    }

    /// Only `partial_cmp`; the other comparisons are Rust's defaults.
    public enum PartialOrd<Inner: PartialOrdWitness, Owning: ToOwnedWitness>: PartialOrdWitness
    where Inner.Value == B, Inner.Other == B, Owning.Value == B, Owning.Owned == O {
        public typealias Value = Cow<B, O>
        public typealias Other = Cow<B, O>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Inner.partialCmp(
                try value.deref(Owning.self), try other.deref(Owning.self),
                at: StdLocations.current.library.cowPartialCmpValue)
        }
    }

    public enum Ord<Inner: OrdWitness, Owning: ToOwnedWitness>: OrdWitness
    where Inner.Value == B, Owning.Value == B, Owning.Owned == O {
        public typealias Value = Cow<B, O>
        public typealias Comparing = Cow<B, O>.PartialOrd<Inner.Comparing, Owning>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Inner.cmp(try value.deref(Owning.self), try other.deref(Owning.self))
        }
    }

    public enum Hash<Inner: HashWitness, Owning: ToOwnedWitness>: HashWitness
    where Inner.Value == B, Owning.Value == B, Owning.Owned == O {
        public typealias Value = Cow<B, O>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Cow<B, O>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Inner.hash(try value.deref(Owning.self), state, hashing)
        }
    }

    /// What it borrows by the borrowed type's, what it owns by the owned type's.
    public enum Debug<BorrowedDebug: DebugWitness, Owning: ToOwnedWitness, OwnedDebug: DebugWitness>: DebugWitness
    where BorrowedDebug.Value == B, Owning.Value == B, Owning.Owned == O, OwnedDebug.Value == O {
        public typealias Value = Cow<B, O>

        public static func fmt(_ value: Cow<B, O>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Borrowed(let borrowed): return try BorrowedDebug.fmt(borrowed, formatter)
            case .Owned(let owned): return try OwnedDebug.fmt(owned, formatter)
            }
        }
    }

    public enum Display<BorrowedDisplay: DisplayWitness, Owning: ToOwnedWitness, OwnedDisplay: DisplayWitness>:
        DisplayWitness
    where BorrowedDisplay.Value == B, Owning.Value == B, Owning.Owned == O, OwnedDisplay.Value == O {
        public typealias Value = Cow<B, O>

        public static func fmt(_ value: Cow<B, O>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Borrowed(let borrowed): return try BorrowedDisplay.fmt(borrowed, formatter)
            case .Owned(let owned): return try OwnedDisplay.fmt(owned, formatter)
            }
        }

        /// Rust's specializes a `Cow<str>`'s, as the text made a string, and no other.
        public static func _toString(_ value: Cow<B, O>) throws(Panic) -> RustString {
            guard B.self == Str.self else { return try unspecializedToString(value, Self.self) }
            switch value {
            case .Borrowed(let borrowed): return try BorrowedDisplay._toString(borrowed)
            case .Owned(let owned): return try OwnedDisplay._toString(owned)
            }
        }
    }

    /// The owned type's default, owned.
    public enum Default<Owning: ToOwnedWitness, Made: DefaultWitness>: DefaultWitness
    where Owning.Value == B, Owning.Owned == O, Made.Value == O {
        public typealias Value = Cow<B, O>

        public static func `default`() throws(Panic) -> Cow<B, O> { .Owned(try Made.default()) }
    }
}
