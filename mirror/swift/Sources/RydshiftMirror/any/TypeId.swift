// `Any` as a witness, `TypeId`, the identity of a type, and `dyn Any`, a value told apart by it.

/// `any::TypeId`: the identity of a type, rustc's 128-bit hash of it, held as the two words
/// Rust's holds on a little-endian target: the low half, then the high half.
public struct TypeId: Hashable, Comparable, Sendable {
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

extension TypeId {
    /// rustc's identity of an instance of a composed type generic code reads the identity of:
    /// the program's table's, of the type as its item writes it and its atoms' identities.
    public static func composed(_ template: TypeId, _ atoms: [TypeId]) -> TypeId {
        let key = ComposedIdentities.Key(template: template, atoms: atoms)
        guard let identity = StdLocations.current.identities.table[key] else {
            fatalError("rydshift: an instance of a composed type the program's build did not tabulate")
        }
        return identity
    }
}

/// rustc's identity of each instance of a composed type the program reads the identity of,
/// which its build tabulates from rustc's monomorphization: a function of rustc's hash of the
/// type as its item writes it and of its atoms' identities, as no hash of parts is rustc's.
public struct ComposedIdentities: Sendable {
    struct Key: Hashable, Sendable {
        let template: TypeId
        let atoms: [TypeId]
    }

    let table: [Key: TypeId]

    public static let none = ComposedIdentities(table: [:])

    init(table: [Key: TypeId]) {
        self.table = table
    }

    /// The table of its entries written as words, each the template's two words, the number of
    /// atoms, each atom's two words, and the identity's two, every identity low half first.
    public init(_ words: [Swift.UInt64]) {
        var table: [Key: TypeId] = [:]
        var position = 0
        func identity() -> TypeId {
            defer { position += 2 }
            return TypeId(low: words[position], high: words[position + 1])
        }
        while position < words.count {
            let template = identity()
            let count = Swift.Int(words[position])
            position += 1
            let atoms = (0..<count).map { _ in identity() }
            table[Key(template: template, atoms: atoms)] = identity()
        }
        self.table = table
    }
}

/// The identity of a type the program names: generated code declares a caseless enum of each.
public protocol TypeIdentity {
    static func id() -> TypeId
}

/// `Any` of `Value`: the identity of its type, and `type_id` of a value of it, which is the same
/// but where `Value` is a trait object, whose vtable gives the identity of the value it was made
/// of.
public protocol AnyWitness {
    associatedtype Value
    static func typeId() -> TypeId
    static func typeId(of value: Value) -> TypeId
}

extension AnyWitness {
    public static func typeId(of value: Value) -> TypeId { typeId() }
}

/// `impl<T: 'static + ?Sized> Any for T` of a type the program names, whose identity `Identity`
/// gives.
public enum Identified<Held, Identity: TypeIdentity>: AnyWitness {
    public typealias Value = Held

    public static func typeId() -> TypeId { Identity.id() }
}

/// `dyn Any`: the value it was made of, read as Swift's `Any` and told apart by the identity of
/// its type, with the glue that drops it where the object owns it.
public struct DynAny: DynamicLayout {
    let identity: TypeId
    let read: () -> Any
    /// What writes the value, where the object was made of a place that changes through it.
    let write: ((Any) -> Void)?
    let glue: () throws(Panic) -> Void
    /// The layout of the value it was made of, where what made it was handed that.
    let layout: RustLayout?
    let panicLocation: Location?

    /// Made of a place, which `downcast_mut` lends.
    public init<Held>(_ identity: TypeId, place: MutRef<Held>, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout?) {
        self.identity = identity
        self.read = { place.value }
        self.write = { (written: Any) in place.value = DynAny.held(written, Held.self) }
        self.glue = glue
        self.layout = layout
        self.panicLocation = nil
    }

    /// Made of a shared borrow, or of an object that changes in place, which is its own borrow.
    public init<Held>(_ identity: TypeId, shared value: Held, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout?) {
        self.identity = identity
        self.read = { value }
        self.write = nil
        self.glue = glue
        self.layout = layout
        self.panicLocation = nil
    }

    private init(
        identity: TypeId, read: @escaping () -> Any, write: ((Any) -> Void)?,
        glue: @escaping () throws(Panic) -> Void, layout: RustLayout?, panicLocation: Location?
    ) {
        self.identity = identity
        self.read = read
        self.write = write
        self.glue = glue
        self.layout = layout
        self.panicLocation = panicLocation
    }

    /// The same erased payload, remembering where the panic that carried it began.
    func located(at location: Location) -> DynAny {
        DynAny(identity: identity, read: read, write: write, glue: glue, layout: layout, panicLocation: location)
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

    public func rustLayout() -> RustLayout {
        guard let layout else {
            Swift.fatalError("rydshift: the layout of a value boxed as `dyn Any` where none was handed")
        }
        return layout
    }
}

extension DynAny {
    /// `Any` of `dyn Any`, whose own identity `Identity` gives: `type_id` of one is that of the
    /// value it was made of.
    public enum Vtable<Identity: AnyWitness>: AnyWitness {
        public typealias Value = DynAny

        public static func typeId() -> TypeId { Identity.typeId() }

        public static func typeId(of value: DynAny) -> TypeId { value.typeId() }
    }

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

/// rustc's layout of one instance of a type generic code is handed from the program's table,
/// built of parameters no one site knows all of: what its layout's enum gives.
public struct TabledLayout: Sendable {
    public let rust: RustLayout
    public let copy: Swift.Bool
    public let freeze: Swift.Bool
    let nameBytes: ArraySlice<UInt8>
    public let id: TypeId
    public let discriminant: DiscriminantLayout

    /// The type's name, as rustc writes it.
    public var name: Str { Str(bytes: nameBytes) }

    /// What the layout's enum `kind` gives.
    public init<Kind: TypeLayoutKind>(of kind: Kind.Type) {
        self.rust = Kind.rust
        self.copy = Kind.layout.copy
        self.freeze = Kind.layout.freeze
        self.nameBytes = Kind.name().bytes
        self.id = Kind.id()
        self.discriminant = Kind.discriminant
    }
}

/// rustc's layout of each instance of a type generic code is handed from the table, which the
/// program's build tabulates from rustc's monomorphization, keyed as `ComposedIdentities` is.
public struct TabledLayouts: Sendable {
    let table: [ComposedIdentities.Key: TabledLayout]

    public static let none = TabledLayouts(table: [:])

    init(table: [ComposedIdentities.Key: TabledLayout]) {
        self.table = table
    }

    /// The table of its entries: each the template, its atoms' identities, and the layout.
    public init(_ entries: [(TypeId, [TypeId], TabledLayout)]) {
        var table: [ComposedIdentities.Key: TabledLayout] = [:]
        for (template, atoms, layout) in entries {
            table[ComposedIdentities.Key(template: template, atoms: atoms)] = layout
        }
        self.table = table
    }

    /// The layout of the instance of `template` its atoms' identities, `atoms`, key.
    public static func entry(_ template: TypeId, _ atoms: [TypeId]) -> TabledLayout {
        let key = ComposedIdentities.Key(template: template, atoms: atoms)
        guard let layout = StdLocations.current.layouts.table[key] else {
            fatalError("rydshift: an instance of a type whose layout the program's build did not tabulate")
        }
        return layout
    }
}
