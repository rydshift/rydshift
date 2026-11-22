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
    /// The layout of the error it was made of, where what boxed it was handed that.
    let layout: RustLayout?

    public init(
        _ display: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ debug: @escaping (Formatter) throws(Panic) -> FmtResult,
        _ cause: @escaping () throws(Panic) -> DynError?,
        _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout?
    ) {
        self.display = display
        self.debug = debug
        self.cause = cause
        self.glue = glue
        self.layout = layout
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
        guard let layout else {
            Swift.fatalError("rydshift: the layout of an error boxed by a conversion handed none")
        }
        return layout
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
