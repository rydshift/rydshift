/// A trait object of a formatting trait other than `Debug` or `Display`.
private protocol DynFormat {
    var render: (Formatter) throws(Panic) -> FmtResult { get }
    var glue: () throws(Panic) -> Void { get }
}

extension DynFormat {
    public func drop() throws(Panic) { try glue() }
}

public struct DynOctal: DynFormat {
    let render: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void) {
        self.render = render
        self.glue = glue
    }
    public enum Octal: OctalWitness {
        public typealias Value = DynOctal
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }
}

public struct DynLowerHex: DynFormat {
    let render: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void) {
        self.render = render
        self.glue = glue
    }
    public enum LowerHex: LowerHexWitness {
        public typealias Value = DynLowerHex
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }
}

public struct DynUpperHex: DynFormat {
    let render: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void) {
        self.render = render
        self.glue = glue
    }
    public enum UpperHex: UpperHexWitness {
        public typealias Value = DynUpperHex
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }
}

public struct DynBinary: DynFormat {
    let render: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void) {
        self.render = render
        self.glue = glue
    }
    public enum Binary: BinaryWitness {
        public typealias Value = DynBinary
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }
}

public struct DynLowerExp: DynFormat {
    let render: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void) {
        self.render = render
        self.glue = glue
    }
    public enum LowerExp: LowerExpWitness {
        public typealias Value = DynLowerExp
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }
}

public struct DynUpperExp: DynFormat {
    let render: (Formatter) throws(Panic) -> FmtResult
    let glue: () throws(Panic) -> Void
    public init(_ render: @escaping (Formatter) throws(Panic) -> FmtResult, _ glue: @escaping () throws(Panic) -> Void) {
        self.render = render
        self.glue = glue
    }
    public enum UpperExp: UpperExpWitness {
        public typealias Value = DynUpperExp
        public static func fmt(_ value: Value, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.render(formatter)
        }
    }
}
