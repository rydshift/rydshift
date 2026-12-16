/// The standard library's impls of `Cow`, each handed the `ToOwned` of what it borrows: all but
/// `Clone`, `Debug`, `Display` and `Default` are those of what it dereferences to.
extension Cow {
    /// What it borrows, or by `Owning` a borrow of what it owns.
    public enum Deref<Owning: ToOwnedWitness>: DerefWitness where Owning.Value == Borrow, Owning.Owned == Owner {
        public typealias Value = Cow<Borrow, Owner>
        public typealias Target = Borrow

        public static func deref(_ value: Cow<Borrow, Owner>) throws(Panic) -> Borrow { try value.deref(Owning.self) }
    }

    /// `AsRef<B>` and `Borrow<B>`: what it dereferences to.
    public enum Viewed<Owning: ToOwnedWitness>: AsRefWitness, BorrowWitness
    where Owning.Value == Borrow, Owning.Owned == Owner {
        public typealias Value = Cow<Borrow, Owner>
        public typealias Target = Borrow
        public typealias Borrowed = Borrow

        public static func asRef(_ value: Cow<Borrow, Owner>) throws(Panic) -> Borrow { try value.deref(Owning.self) }

        public static func borrow(_ value: Cow<Borrow, Owner>) throws(Panic) -> Borrow { try value.deref(Owning.self) }
    }

    /// A borrow stays the borrow; what it owns is `to_owned` of its borrow.
    /// Its `clone_from` Rust's: what one owns cloned into what the other owns, or the clone
    /// written over the place and what it held dropped.
    public enum Clone<Owning: ToOwnedWitness>: ClonesFromDropping where Owning.Value == Borrow, Owning.Owned == Owner {
        public typealias Value = Cow<Borrow, Owner>

        public static func clone(_ value: Cow<Borrow, Owner>, at location: Location) throws(Panic) -> Cow<Borrow, Owner> {
            switch value {
            case .Borrowed(let borrowed): return .Borrowed(borrowed)
            case .Owned(let owned): return .Owned(try Owning.toOwned(Owning.borrow(owned), nil))
            }
        }

        public static func cloneFrom(_ value: inout Value, _ source: Value, at location: Location) throws(Panic) {
            try cloneFrom(&value, source, dropping: nil, at: location)
        }

        public static func cloneFrom(
            _ value: inout Value, _ source: Value, dropping: ((Value) throws(Panic) -> Void)?,
            at location: Location
        ) throws(Panic) {
            if case .Owned(let owned) = value, case .Owned(let from) = source {
                var held = owned
                defer { value = .Owned(held) }
                let place = MutRef(get: { held }, set: { (written: Owner) in held = written })
                // A function, whose throwing is declared, where a closure's is inferred from its `try`.
                let droppingOwned: ((Owner) throws(Panic) -> Void)? = dropping.map { drop in
                    func dropOwned(_ replaced: Owner) throws(Panic) { try drop(.Owned(replaced)) }
                    return dropOwned
                }
                try Owning.cloneInto(try Owning.borrow(from), place, droppingOwned)
                return
            }
            let made = try clone(source, at: location)
            let replaced = value
            value = made
            try dropping?(replaced)
        }
    }

    public enum PartialEq<Inner: PartialEqWitness, Owning: ToOwnedWitness, OtherOwning: ToOwnedWitness>:
        PartialEqWitness
    where Inner.Value == Borrow, Owning.Value == Borrow, Owning.Owned == Owner, OtherOwning.Value == Inner.Other {
        public typealias Value = Cow<Borrow, Owner>
        public typealias Other = Cow<Inner.Other, OtherOwning.Owned>

        public static func eq(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Inner.eq(
                try value.deref(Owning.self), try other.deref(OtherOwning.self),
                at: StdLocations.current.library.cowEqValue)
        }
    }

    /// Only `partial_cmp`; the other comparisons are Rust's defaults.
    public enum PartialOrd<Inner: PartialOrdWitness, Owning: ToOwnedWitness>: PartialOrdWitness
    where Inner.Value == Borrow, Inner.Other == Borrow, Owning.Value == Borrow, Owning.Owned == Owner {
        public typealias Value = Cow<Borrow, Owner>
        public typealias Other = Cow<Borrow, Owner>

        public static func partialCmp(_ value: Value, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Inner.partialCmp(
                try value.deref(Owning.self), try other.deref(Owning.self),
                at: StdLocations.current.library.cowPartialCmpValue)
        }
    }

    public enum Ord<Inner: OrdWitness, Owning: ToOwnedWitness>: OrdWitness
    where Inner.Value == Borrow, Owning.Value == Borrow, Owning.Owned == Owner {
        public typealias Value = Cow<Borrow, Owner>
        public typealias Comparing = Cow<Borrow, Owner>.PartialOrd<Inner.Comparing, Owning>

        public static func cmp(_ value: Value, _ other: Value) throws(Panic) -> Ordering {
            try Inner.cmp(try value.deref(Owning.self), try other.deref(Owning.self))
        }
    }

    public enum Hash<Inner: HashWitness, Owning: ToOwnedWitness>: HashWitness
    where Inner.Value == Borrow, Owning.Value == Borrow, Owning.Owned == Owner {
        public typealias Value = Cow<Borrow, Owner>

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Cow<Borrow, Owner>, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Inner.hash(try value.deref(Owning.self), state, hashing)
        }
    }

    /// What it borrows by the borrowed type's, what it owns by the owned type's.
    public enum Debug<BorrowedDebug: DebugWitness, Owning: ToOwnedWitness, OwnedDebug: DebugWitness>: DebugWitness
    where BorrowedDebug.Value == Borrow, Owning.Value == Borrow, Owning.Owned == Owner, OwnedDebug.Value == Owner {
        public typealias Value = Cow<Borrow, Owner>

        public static func fmt(_ value: Cow<Borrow, Owner>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Borrowed(let borrowed): return try BorrowedDebug.fmt(borrowed, formatter)
            case .Owned(let owned): return try OwnedDebug.fmt(owned, formatter)
            }
        }
    }

    public enum Display<BorrowedDisplay: DisplayWitness, Owning: ToOwnedWitness, OwnedDisplay: DisplayWitness>:
        DisplayWitness
    where BorrowedDisplay.Value == Borrow, Owning.Value == Borrow, Owning.Owned == Owner, OwnedDisplay.Value == Owner {
        public typealias Value = Cow<Borrow, Owner>

        public static func fmt(_ value: Cow<Borrow, Owner>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Borrowed(let borrowed): return try BorrowedDisplay.fmt(borrowed, formatter)
            case .Owned(let owned): return try OwnedDisplay.fmt(owned, formatter)
            }
        }

        /// Rust's specializes a `Cow<str>`'s, as the text made a string, and no other.
        public static func _toString(_ value: Cow<Borrow, Owner>) throws(Panic) -> RustString {
            guard Borrow.self == Str.self else { return try unspecializedToString(value, Self.self) }
            switch value {
            case .Borrowed(let borrowed): return try BorrowedDisplay._toString(borrowed)
            case .Owned(let owned): return try OwnedDisplay._toString(owned)
            }
        }
    }

    /// The owned type's default, owned.
    public enum Default<Owning: ToOwnedWitness, Made: DefaultWitness>: DefaultWitness
    where Owning.Value == Borrow, Owning.Owned == Owner, Made.Value == Owner {
        public typealias Value = Cow<Borrow, Owner>

        public static func `default`() throws(Panic) -> Cow<Borrow, Owner> { .Owned(try Made.default()) }
    }
}
