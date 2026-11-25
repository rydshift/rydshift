/// `alloc::borrow::Cow`: a borrow, `B`, which is what a borrow of the type
/// it borrows is, or the value that owns one, `O`.
public enum Cow<B, O> {
    case Borrowed(B)
    case Owned(O)

    public var isBorrowed: Swift.Bool {
        if case .Borrowed = self { return true }
        return false
    }

    public var isOwned: Swift.Bool { !isBorrowed }

    /// What a `Borrowed` holds, which a pattern reads once it matched one.
    public var borrowedValue: B {
        get {
            guard case .Borrowed(let value) = self else {
                fatalError("rydshift: the borrow of a `Borrowed` read from an `Owned`")
            }
            return value
        }
        set { self = .Borrowed(newValue) }
    }

    /// What an `Owned` holds, which a pattern reads once it matched one.
    public var ownedValue: O {
        get {
            guard case .Owned(let value) = self else {
                fatalError("rydshift: the value of an `Owned` read from a `Borrowed`")
            }
            return value
        }
        set { self = .Owned(newValue) }
    }

    /// `Deref`: what it borrows, or the borrow of what it owns.
    public func deref<Owning: ToOwnedWitness>(_ owning: Owning.Type) throws(Panic) -> B
    where Owning.Value == B, Owning.Owned == O {
        switch self {
        case .Borrowed(let borrowed): return borrowed
        case .Owned(let owned): return try Owning.borrow(owned)
        }
    }

    /// `into_owned`: what it owns, or `to_owned` of what it borrows.
    public func intoOwned<Owning: ToOwnedWitness>(
        _ owning: Owning.Type, _ dropping: ((O) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> O where Owning.Value == B, Owning.Owned == O {
        switch self {
        case .Borrowed(let borrowed): return try Owning.toOwned(borrowed, dropping)
        case .Owned(let owned): return owned
        }
    }

    /// `to_mut` of the `Cow` in `cow`: what it owns, made by `to_owned` of what it borrows first
    /// where it borrows, the place of which is given.
    public static func toMut<Owning: ToOwnedWitness>(
        _ cow: MutRef<Cow<B, O>>, _ owning: Owning.Type, _ dropping: ((O) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> MutRef<O> where Owning.Value == B, Owning.Owned == O {
        _ = try owned(cow, owning, dropping)
        return MutRef(get: { cow.value.ownedValue }, set: { (written: O) in cow.value = .Owned(written) })
    }

    /// `to_mut` where what it owns is an object of the runtime's, which a `&mut` of is itself.
    public static func toMutObject<Owning: ToOwnedWitness>(
        _ cow: MutRef<Cow<B, O>>, _ owning: Owning.Type, _ dropping: ((O) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> O where Owning.Value == B, Owning.Owned == O {
        try owned(cow, owning, dropping)
    }

    /// What the `Cow` in `cow` owns, which it holds owned from then on.
    static func owned<Owning: ToOwnedWitness>(
        _ cow: MutRef<Cow<B, O>>, _ owning: Owning.Type, _ dropping: ((O) throws(Panic) -> Void)?
    ) throws(Panic) -> O where Owning.Value == B, Owning.Owned == O {
        switch cow.value {
        case .Owned(let owned): return owned
        case .Borrowed(let borrowed):
            cow.value = .Owned(try Owning.toOwned(borrowed, dropping))
            // What the place holds now, which a view of a place made a view of what it put in.
            return cow.value.ownedValue
        }
    }
}

extension Cow {
    /// The vector a `Cow` of a slice converts to: the one it owns, or `to_vec` of what it borrows.
    public func intoVec<T, Cloned: CloneWitness>(
        _ witness: Cloned.Type, _ growth: VecGrowth, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> Vec<T> where B == ArraySlice<T>, O == Vec<T>, Cloned.Value == T {
        switch self {
        case .Owned(let owned): return owned
        case .Borrowed(let borrowed): return try Vec.cloned(borrowed, witness, growth, dropping)
        }
    }

    /// The elements a boxed or shared slice made of a `Cow` of a slice holds: those of the vector
    /// it owns, or a clone of each it borrows, called `at` the standard library's call of it.
    public func intoElements<T, Cloned: CloneWitness>(
        _ witness: Cloned.Type, at location: Location, _ dropping: ((T) throws(Panic) -> Void)? = nil
    ) throws(Panic) -> ArraySlice<T> where B == ArraySlice<T>, O == Vec<T>, Cloned.Value == T {
        switch self {
        case .Owned(let owned): return owned.elements[...]
        case .Borrowed(let borrowed):
            return try Vec<T>.clonedElements(borrowed, witness, at: location, dropping)[...]
        }
    }
}

/// `PartialEq` of a `Cow` of `str` and text of another type, `str` or a `String`, either side
/// first: Rust's impls compare what each dereferences to.
public enum CowText {
    static func text(_ cow: Cow<Str, RustString>) -> Str {
        switch cow {
        case .Borrowed(let borrowed): borrowed
        case .Owned(let owned): owned.str
        }
    }

    public enum EqStr: PartialEqWitness {
        public typealias Value = Cow<Str, RustString>
        public typealias Other = Str

        public static func eq(_ value: Value, _ other: Str, at location: Location) throws(Panic) -> Swift.Bool {
            text(value) == other
        }
    }

    public enum EqString: PartialEqWitness {
        public typealias Value = Cow<Str, RustString>
        public typealias Other = RustString

        public static func eq(_ value: Value, _ other: RustString, at location: Location) throws(Panic) -> Swift.Bool {
            text(value) == other.str
        }
    }

    public enum StrEq: PartialEqWitness {
        public typealias Value = Str
        public typealias Other = Cow<Str, RustString>

        public static func eq(_ value: Str, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            value == text(other)
        }
    }

    public enum StringEq: PartialEqWitness {
        public typealias Value = RustString
        public typealias Other = Cow<Str, RustString>

        public static func eq(_ value: RustString, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            value.str == text(other)
        }
    }
}

extension Cow where B == Str, O == RustString {
    /// Consumes text, retaining owned storage and copying a borrow.
    public func intoString() -> RustString {
        switch self {
        case .Borrowed(let borrowed): RustString(borrowed)
        case .Owned(let owned): owned
        }
    }
}
