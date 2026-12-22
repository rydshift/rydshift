// Trait objects of the standard library's traits: each holds a closure for what its vtable
// calls of the value it was made of, and the glue that drops that value where it owns it, which
// its `drop` runs. A shared borrow of one is the object itself.

/// `dyn Display`.
public struct DynDisplay: PlacedObject {
    public var placeAddress: PlaceAddress?
    let format: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init(
        _ format: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.format = format
        self.glue = glue
        self.layout = layout
    }

    /// Drops the value it was made of, where it owns it.
    public func drop() throws(Panic) {
        try glue()
    }

    public enum Display: DisplayWitness {
        public typealias Value = DynDisplay

        public static func fmt(_ value: DynDisplay, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.format(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

/// `dyn Error`: it writes the error by its `Display` and its `Debug`, and gives its source and its
/// deprecated description and cause.
public struct DynError: PlacedObject {
    public var placeAddress: PlaceAddress?
    let display: (Formatter) throws(Panic) -> FmtResult
    let debug: (Formatter) throws(Panic) -> FmtResult
    let sourced: () throws(Panic) -> DynError?
    let described: () throws(Panic) -> Str
    let caused: () throws(Panic) -> DynError?
    let glue: () throws(Panic) -> Void
    let layout: RustLayout
    /// Where an island keeps the error, which goes back to it as itself.
    let kept: IslandErrorKept?
    /// How the value it was made of crosses to an island that holds its type, as itself.
    let payload: IslandPayload?
    /// What a downcast reads of the value it was made of.
    let identity: Identity

    /// What a downcast of the error reads of the value it was made of: its identity, which the
    /// error's vtable keeps as its hidden `type_id`, and the value.
    public enum Identity {
        case held(Held)
        /// The standard library's error of text, a type no program names.
        case unnamed
        /// An error whose type only what made it knows, as an island's, which no downcast reads.
        case unknown(Swift.String)
    }

    /// The value an error was made of, told apart by the identity of its type.
    public struct Held {
        let identity: TypeId
        let read: () -> Any
        /// What writes the value, where the error was made of a place that changes through it.
        let write: ((Any) -> Void)?

        /// Made of a shared borrow, or of a value that changes in place, which is its own borrow.
        public init<Value>(_ identity: TypeId, shared value: Value) {
            self.identity = identity
            self.read = { value }
            self.write = nil
        }

        /// Made of a place, which `downcast_mut` lends.
        public init<Value>(_ identity: TypeId, place: MutRef<Value>) {
            self.identity = identity
            self.read = { place.value }
            self.write = { (written: Any) in place.value = DynAny.held(written, Value.self) }
        }
    }

    /// What `Error::description` gives where an impl does not write its own, as no error of the
    /// standard library's does.
    public static var deprecatedDescription: Str { Str("description() is deprecated; use Display") }

    public init(
        _ display: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ debug: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ sourced: @escaping () throws(Panic) -> DynError?,
        _ described: @escaping () throws(Panic) -> Str,
        _ caused: @escaping () throws(Panic) -> DynError?,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout, _ held: Held
    ) {
        self.init(display, debug, sourced, described, caused, glue, layout, identity: .held(held))
    }

    init(
        _ display: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ debug: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ sourced: @escaping () throws(Panic) -> DynError?,
        _ described: @escaping () throws(Panic) -> Str,
        _ caused: @escaping () throws(Panic) -> DynError?,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout, identity: Identity
    ) {
        self.display = display
        self.debug = debug
        self.sourced = sourced
        self.described = described
        self.caused = caused
        self.glue = glue
        self.layout = layout
        self.kept = nil
        self.payload = nil
        self.identity = identity
    }

    private init(_ error: DynError, payload: IslandPayload) {
        display = error.display
        debug = error.debug
        sourced = error.sourced
        described = error.described
        caused = error.caused
        glue = error.glue
        layout = error.layout
        kept = error.kept
        identity = error.identity
        self.payload = payload
    }

    /// The same error, whose value crosses to an island that holds its type as `payload` writes it.
    func carrying(_ payload: IslandPayload) -> DynError {
        DynError(self, payload: payload)
    }

    /// An error an island keeps at `kept`, of the size and alignment `layout` gives, which it
    /// formats, finds the source of and, where the program owns it, drops.
    init(kept: IslandErrorKept, owned: Swift.Bool, layout: RustLayout) {
        display = { (formatter: Formatter) throws(Panic) -> FmtResult in try kept.format(debug: false, formatter) }
        debug = { (formatter: Formatter) throws(Panic) -> FmtResult in try kept.format(debug: true, formatter) }
        sourced = { () throws(Panic) -> DynError? in try kept.source() }
        described = { () throws(Panic) -> Str in try kept.description() }
        caused = { () throws(Panic) -> DynError? in try kept.cause() }
        glue = owned ? { () throws(Panic) -> Void in try kept.release() } : { () throws(Panic) -> Void in }
        self.layout = layout
        self.kept = kept
        self.payload = nil
        self.identity = .unknown("an error an island keeps, whose type only the island knows")
    }

    /// An error of the standard library's that writes itself by `display` and `debug`, has no
    /// source and keeps the trait's description and cause, whose value is laid out by `layout`
    /// and told apart by `identity`.
    static func sourceless(
        _ display: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ debug: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ layout: RustLayout, _ identity: Identity
    ) -> DynError {
        DynError(
            display, debug,
            { () throws(Panic) -> DynError? in nil },
            { () throws(Panic) -> Str in DynError.deprecatedDescription },
            { () throws(Panic) -> DynError? in nil },
            { () throws(Panic) -> Void in },
            layout, identity: identity
        )
    }

    /// The standard library's error of text, which the `From` of a `String` or a `&str` boxes as
    /// a `dyn Error`: it writes the text, its `Debug` the text's, and has no source.
    public static func text(_ text: RustString) -> DynError {
        sourceless(
            { (formatter: Formatter) throws(Panic) -> FmtResult in try RustString.Display.fmt(text, formatter) },
            { (formatter: Formatter) throws(Panic) -> FmtResult in try RustString.Debug.fmt(text, formatter) },
            RustLayout.string, .unnamed
        )
    }

    /// `is::<T>`, of the `T` whose identity is `identity`.
    public func holds(_ identity: TypeId) -> Swift.Bool {
        switch self.identity {
        case .held(let held): return held.identity == identity
        case .unnamed: return false
        case .unknown(let what): fatalError("rydshift: a downcast of \(what)")
        }
    }

    /// `downcast_ref::<T>`, and `downcast_mut` of a `T` that changes in place: a borrow of the
    /// value is the value.
    public func downcastRef<Element>(_ identity: TypeId, _ held: Element.Type) -> Element? {
        guard holds(identity), case .held(let value) = self.identity else { return nil }
        return DynAny.held(value.read(), held)
    }

    /// `downcast_mut::<T>`: the place the error was made of.
    public func downcastMut<Element>(_ identity: TypeId, _ held: Element.Type) -> MutRef<Element>? {
        guard holds(identity), case .held(let value) = self.identity else { return nil }
        guard let write = value.write else {
            fatalError("rydshift: a `dyn Error` lent mutably that was made of no place")
        }
        let read = value.read
        return MutRef(get: { DynAny.held(read(), held) }, set: { (written: Element) in write(written) })
    }

    /// `Error::source`.
    public func source() throws(Panic) -> DynError? {
        try sourced()
    }

    /// `Error::description`.
    public func description() throws(Panic) -> Str {
        try described()
    }

    /// `Error::cause`.
    public func cause() throws(Panic) -> DynError? {
        try caused()
    }

    /// Drops the error it was made of, where it owns it.
    public func drop() throws(Panic) {
        try glue()
    }

    public enum Display: DisplayWitness {
        public typealias Value = DynError

        public static func fmt(_ value: DynError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.display(formatter)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = DynError

        public static func fmt(_ value: DynError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.debug(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

extension Box where Subject == DynError {
    /// `<dyn Error>::downcast::<Held>` of a box: a box of the value where it is a `Held`, which
    /// the error no longer drops, or the box itself.
    public func downcast<Held>(_ identity: TypeId, _ held: Held.Type) -> RustResult<Box<Held>, Box<DynError>> {
        guard let moved = value.downcastRef(identity, held) else { return .err(self) }
        return .ok(Box<Held>(moved))
    }
}

/// An object of auto traits alone, such as `dyn Send + Sync`, or of a trait whose methods take
/// the value by value: nothing of the value it was made of is called through it, which it only
/// drops, where it owns it, and whose layout it keeps.
public struct DynAuto: PlacedObject {
    public var placeAddress: PlaceAddress?
    let glue: () throws(Panic) -> Void
    let layout: RustLayout

    public init(_ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.glue = glue
        self.layout = layout
    }

    public func drop() throws(Panic) {
        try glue()
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}
