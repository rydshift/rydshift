// Trait objects of the standard library's traits: each holds a closure for what its vtable
// calls of the value it was made of, and the glue that drops that value where it owns it, which
// its `drop` runs. A shared borrow of one is the object itself.

/// `dyn Display`.
public struct DynDisplay: DynamicLayout {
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

/// `dyn Error`: it writes the error by its `Display` and its `Debug`, and gives its source.
public struct DynError: DynamicLayout {
    let display: (Formatter) throws(Panic) -> FmtResult
    let debug: (Formatter) throws(Panic) -> FmtResult
    let cause: () throws(Panic) -> DynError?
    let glue: () throws(Panic) -> Void
    let layout: RustLayout
    /// Where an island keeps the error, which goes back to it as itself.
    let kept: IslandErrorKept?
    /// How the value it was made of crosses to an island that holds its type, as itself.
    let payload: IslandPayload?

    public init(
        _ display: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ debug: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ cause: @escaping () throws(Panic) -> DynError?,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout
    ) {
        self.display = display
        self.debug = debug
        self.cause = cause
        self.glue = glue
        self.layout = layout
        self.kept = nil
        self.payload = nil
    }

    private init(_ error: DynError, payload: IslandPayload) {
        display = error.display
        debug = error.debug
        cause = error.cause
        glue = error.glue
        layout = error.layout
        kept = error.kept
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
        cause = { () throws(Panic) -> DynError? in try kept.source() }
        glue = owned ? { () throws(Panic) -> Void in try kept.release() } : { () throws(Panic) -> Void in }
        self.layout = layout
        self.kept = kept
        self.payload = nil
    }

    /// The standard library's error of text, which the `From` of a `String` or a `&str` boxes as
    /// a `dyn Error`: it writes the text, its `Debug` the text's, and has no source.
    public static func text(_ text: RustString) -> DynError {
        DynError(
            { (formatter: Formatter) throws(Panic) -> FmtResult in try RustString.Display.fmt(text, formatter) },
            { (formatter: Formatter) throws(Panic) -> FmtResult in try RustString.Debug.fmt(text, formatter) },
            { () throws(Panic) -> DynError? in nil },
            { () throws(Panic) -> Void in },
            RustLayout.string
        )
    }

    /// `Error::source`.
    public func source() throws(Panic) -> DynError? {
        try cause()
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

/// An object of auto traits alone, such as `dyn Send + Sync`, or of a trait whose methods take
/// the value by value: nothing of the value it was made of is called through it, which it only
/// drops, where it owns it, and whose layout it keeps.
public struct DynAuto: DynamicLayout {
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
