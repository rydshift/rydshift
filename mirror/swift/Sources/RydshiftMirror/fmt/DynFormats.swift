/// A trait object of a formatting trait other than `Debug` or `Display`.
public protocol DynFormat {
    var render: (Formatter) throws(Panic) -> FmtResult { get }
    var glue: () throws(Panic) -> Void { get }
}

extension DynFormat {
    public func drop() throws(Panic) { try glue() }
}

public struct DynOctal: DynFormat, PlacedObject {
    public var placeAddress: PlaceAddress?
    public let render: (Formatter) throws(Panic) -> FmtResult
    public let glue: () throws(Panic) -> Void
    let layout: RustLayout
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }
    public enum Octal: OctalWitness {
        public typealias Value = DynOctal
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynLowerHex: DynFormat, PlacedObject {
    public var placeAddress: PlaceAddress?
    public let render: (Formatter) throws(Panic) -> FmtResult
    public let glue: () throws(Panic) -> Void
    let layout: RustLayout
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }
    public enum LowerHex: LowerHexWitness {
        public typealias Value = DynLowerHex
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynUpperHex: DynFormat, PlacedObject {
    public var placeAddress: PlaceAddress?
    public let render: (Formatter) throws(Panic) -> FmtResult
    public let glue: () throws(Panic) -> Void
    let layout: RustLayout
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }
    public enum UpperHex: UpperHexWitness {
        public typealias Value = DynUpperHex
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynBinary: DynFormat, PlacedObject {
    public var placeAddress: PlaceAddress?
    public let render: (Formatter) throws(Panic) -> FmtResult
    public let glue: () throws(Panic) -> Void
    let layout: RustLayout
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }
    public enum Binary: BinaryWitness {
        public typealias Value = DynBinary
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynLowerExp: DynFormat, PlacedObject {
    public var placeAddress: PlaceAddress?
    public let render: (Formatter) throws(Panic) -> FmtResult
    public let glue: () throws(Panic) -> Void
    let layout: RustLayout
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }
    public enum LowerExp: LowerExpWitness {
        public typealias Value = DynLowerExp
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynUpperExp: DynFormat, PlacedObject {
    public var placeAddress: PlaceAddress?
    public let render: (Formatter) throws(Panic) -> FmtResult
    public let glue: () throws(Panic) -> Void
    let layout: RustLayout
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }
    public enum UpperExp: UpperExpWitness {
        public typealias Value = DynUpperExp
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}

public struct DynPointer: DynFormat, PlacedObject {
    public var placeAddress: PlaceAddress?
    public let render: (Formatter) throws(Panic) -> FmtResult
    public let glue: () throws(Panic) -> Void
    let layout: RustLayout
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void, _ layout: RustLayout) {
        self.render = render
        self.glue = glue
        self.layout = layout
    }
    public enum Pointer: PointerWitness {
        public typealias Value = DynPointer
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }

    public func rustLayout() -> RustLayout {
        layout
    }
}
