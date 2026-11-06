// `Any` as a witness, `TypeId`, the identity of a type, and `dyn Any`, a value told apart by it.

/// `any::TypeId`: the identity of a type, rustc's 128-bit hash of it, held as the two words
/// Rust's holds on a little-endian target: the low half, then the high half.
public struct TypeId: Equatable, Comparable, Sendable {
    let low: Swift.UInt64
    let high: Swift.UInt64

    public init(low: Swift.UInt64, high: Swift.UInt64) {
        self.low = low
        self.high = high
    }

    /// As Rust's derive orders the two words: the low half first.
    public static func < (left: TypeId, right: TypeId) -> Swift.Bool {
        (left.low, left.high) < (right.low, right.high)
    }

    public typealias Clone = Copied<TypeId>
    public typealias Copy = Copied<TypeId>
    public typealias PartialEq = Primitive<TypeId>
    public typealias PartialOrd = Ordered<TypeId>
    public typealias Ord = Ordered<TypeId>

    /// Rust's hashes the second word alone, the high half.
    public enum Hash: HashWitness {
        public typealias Value = TypeId

        public static func hash<State, Hashing: HasherWitness>(
            _ value: TypeId, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeU64(state, value.high)
        }
    }

    /// `TypeId({:#034x})` of the hash, written whatever the formatter's flags.
    public enum Debug: DebugWitness {
        public typealias Value = TypeId

        public static func fmt(_ value: TypeId, _ formatter: Formatter) throws(Panic) -> FmtResult {
            var text = Array("TypeId(0x".utf8)
            text.append(contentsOf: hexDigits(value.high))
            text.append(contentsOf: hexDigits(value.low))
            text.append(UInt8(ascii: ")"))
            return try formatter.writeStr(Str(bytes: text[...]))
        }

        static func hexDigits(_ word: Swift.UInt64) -> [UInt8] {
            let digits = Array(Swift.String(word, radix: 16).utf8)
            return [UInt8](repeating: UInt8(ascii: "0"), count: 16 - digits.count) + digits
        }
    }
}

/// The identity of a type the program names: generated code declares a caseless enum of each.
public protocol TypeIdentity {
    static func id() -> TypeId
}

/// `Any` of `Value`: the identity of its type.
public protocol AnyWitness {
    associatedtype Value
    static func typeId() -> TypeId
}

/// `impl<T: 'static + ?Sized> Any for T` of a type the program names, whose identity `Identity`
/// gives.
public enum Identified<Held, Identity: TypeIdentity>: AnyWitness {
    public typealias Value = Held

    public static func typeId() -> TypeId { Identity.id() }
}

/// `dyn Any`: the value it was made of, read as Swift's `Any` and told apart by the identity of
/// its type, with the glue that drops it where the object owns it.
public struct DynAny {
    let identity: TypeId
    let read: () -> Any
    /// What writes the value, where the object was made of a place that changes through it.
    let write: ((Any) -> Void)?
    let glue: () throws(Panic) -> Void
    let panicLocation: Location?

    /// Made of a place, which `downcast_mut` lends.
    public init<Held>(_ identity: TypeId, place: MutRef<Held>, _ glue: @escaping () throws(Panic) -> Void) {
        self.identity = identity
        self.read = { place.value }
        self.write = { (written: Any) in place.value = DynAny.held(written, Held.self) }
        self.glue = glue
        self.panicLocation = nil
    }

    /// Made of a shared borrow, or of an object that changes in place, which is its own borrow.
    public init<Held>(_ identity: TypeId, shared value: Held, _ glue: @escaping () throws(Panic) -> Void) {
        self.identity = identity
        self.read = { value }
        self.write = nil
        self.glue = glue
        self.panicLocation = nil
    }

    private init(
        identity: TypeId, read: @escaping () -> Any, write: ((Any) -> Void)?,
        glue: @escaping () throws(Panic) -> Void, panicLocation: Location?
    ) {
        self.identity = identity
        self.read = read
        self.write = write
        self.glue = glue
        self.panicLocation = panicLocation
    }

    /// The same erased payload, remembering where the panic that carried it began.
    func located(at location: Location) -> DynAny {
        DynAny(identity: identity, read: read, write: write, glue: glue, panicLocation: location)
    }

    /// `Any::type_id` of the value.
    public func typeId() -> TypeId {
        identity
    }

    /// `is::<T>`, of the `T` whose identity is `identity`.
    public func holds(_ identity: TypeId) -> Swift.Bool {
        self.identity == identity
    }

    /// `downcast_ref::<T>`, and `downcast_mut` of a `T` that changes in place: a borrow of the
    /// value is the value.
    public func downcastRef<T>(_ identity: TypeId, _ held: T.Type) -> T? {
        holds(identity) ? DynAny.held(read(), held) : nil
    }

    /// `downcast_mut::<T>`: the place the object was made of.
    public func downcastMut<T>(_ identity: TypeId, _ held: T.Type) -> MutRef<T>? {
        guard holds(identity) else { return nil }
        guard let write else {
            fatalError("rydshift: a `dyn Any` lent mutably that was made of no place")
        }
        let read = self.read
        return MutRef(get: { DynAny.held(read(), held) }, set: { (written: T) in write(written) })
    }

    /// Drops the value it was made of, where it owns it.
    public func drop() throws(Panic) {
        try glue()
    }

    /// `value` as the type its identity names, which it is.
    static func held<T>(_ value: Any, _ held: T.Type) -> T {
        guard let typed = value as? T else {
            fatalError("rydshift: a `dyn Any` whose value is not of the type its identity names")
        }
        return typed
    }
}

extension DynAny {
    /// `impl Debug for dyn Any`, which writes nothing of the value.
    public enum Debug: DebugWitness {
        public typealias Value = DynAny

        public static func fmt(_ value: DynAny, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.debugStruct(Str("Any")).finishNonExhaustive()
        }
    }
}

extension Box where T == DynAny {
    /// `Box::<dyn Any>::downcast::<Held>`: a box of the value where it is a `Held`, which the
    /// object no longer drops, or the box itself.
    public func downcast<Held>(_ identity: TypeId, _ held: Held.Type) -> RustResult<Box<Held>, Box<DynAny>> {
        guard value.holds(identity) else { return .err(self) }
        return .ok(Box<Held>(DynAny.held(value.read(), held)))
    }
}
