/// The errors of making a C string, each with the witnesses its derives and its impls give.

/// Writes `pieces` in turn, as `write!` writes its pieces and arguments, with none of the
/// formatter's options.
private func pieces(_ formatter: Formatter, _ pieces: [Swift.String]) throws(Panic) -> FmtResult {
    for piece in pieces {
        let result = try formatter.written(piece)
        guard case .ok = result else { return result }
    }
    return .ok(())
}

/// The `Debug` of a `usize` field.
private func positionField(_ value: Swift.UInt) -> DynDebug {
    DynDebug { (inner: Formatter) throws(Panic) in try Integer<Swift.UInt>.Debug.fmt(value, inner) }
}

/// The `Debug` of a `Vec<u8>` field.
private func bytesField(_ bytes: Vec<UInt8>) -> DynDebug {
    DynDebug { (inner: Formatter) throws(Panic) in try Vec<UInt8>.Debug<Integer<UInt8>.Debug>.fmt(bytes, inner) }
}

/// `ffi::NulError`: where `CString::new` found a nul, and the vector it made of what it was given.
public struct NulError {
    let position: Swift.UInt
    let bytes: Vec<UInt8>

    /// Its derive's: `NulError(position, [bytes])`.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: NulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(formatter, Str("NulError"), [positionField(value.position), bytesField(value.bytes)])
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: NulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try pieces(formatter, ["nul byte found in provided data at position: ", "\(value.position)"])
        }
    }

    /// A copy of the bytes, of exactly their room, beside the same position.
    public enum Clone: CloneWitness {
        public static func clone(_ value: NulError, at location: Location) throws(Panic) -> NulError {
            NulError(position: value.position, bytes: Vec(elements: value.bytes.elements, growth: .bytes))
        }
    }

    public enum PartialEq: PartialEqWitness {
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: NulError, _ other: NulError, at location: Location) throws(Panic) -> Swift.Bool {
            value.position == other.position && value.bytes.elements == other.bytes.elements
        }
    }

    public enum Error: ErrorWitness {
        public typealias Value = NulError
        public typealias Bound0 = Debug
        public typealias Bound1 = Display
    }
}

/// `ffi::FromVecWithNulError`: an interior nul, at its position, or none at the end, and the
/// vector given back.
public struct FromVecWithNulError {
    let interior: Swift.UInt?
    let bytes: Vec<UInt8>

    /// Its derive's, of its private kind and its bytes.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FromVecWithNulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let kind = DynDebug { (inner: Formatter) throws(Panic) -> FmtResult in
                guard let interior = value.interior else { return try inner.writeStr(Str("NotNulTerminated")) }
                return try Formatter.debugTuple(inner, Str("InteriorNul"), [positionField(interior)])
            }
            return try Formatter.debugStruct(
                formatter, Str("FromVecWithNulError"), [(Str("error_kind"), kind), (Str("bytes"), bytesField(value.bytes))])
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: FromVecWithNulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            guard let interior = value.interior else {
                return try pieces(formatter, ["data provided is not nul terminated"])
            }
            return try pieces(formatter, ["data provided contains an interior nul byte at pos ", "\(interior)"])
        }
    }

    public enum Clone: CloneWitness {
        public static func clone(_ value: FromVecWithNulError, at location: Location) throws(Panic) -> FromVecWithNulError {
            FromVecWithNulError(interior: value.interior, bytes: Vec(elements: value.bytes.elements, growth: .bytes))
        }
    }

    public enum PartialEq: PartialEqWitness {
        public static var isEq: Swift.Bool { true }

        public static func eq(
            _ value: FromVecWithNulError, _ other: FromVecWithNulError, at location: Location
        ) throws(Panic) -> Swift.Bool {
            value.interior == other.interior && value.bytes.elements == other.bytes.elements
        }
    }

    public enum Error: ErrorWitness {
        public typealias Value = FromVecWithNulError
        public typealias Bound0 = Debug
        public typealias Bound1 = Display
    }
}

/// `ffi::IntoStringError`: the C string that is not UTF-8, and where it stops being.
public struct IntoStringError {
    let inner: Vec<UInt8>
    let error: Utf8Error

    public enum Debug: DebugWitness {
        public static func fmt(_ value: IntoStringError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("IntoStringError"),
                [
                    (Str("inner"), DynDebug { (inner: Formatter) throws(Panic) in
                        try CStrs.debug(CStrs.content(value.inner), inner)
                    }),
                    (Str("error"), DynDebug { (inner: Formatter) throws(Panic) in
                        try Utf8Error.Debug.fmt(value.error, inner)
                    }),
                ])
        }
    }

    /// The message, padded as a `str` is.
    public enum Display: DisplayWitness {
        public static func fmt(_ value: IntoStringError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array("C string contained non-utf8 bytes".utf8))
        }
    }

    public enum Clone: CloneWitness {
        public static func clone(_ value: IntoStringError, at location: Location) throws(Panic) -> IntoStringError {
            IntoStringError(inner: CStrs.toOwned(value.inner), error: value.error)
        }
    }

    public enum PartialEq: PartialEqWitness {
        public static var isEq: Swift.Bool { true }

        public static func eq(_ value: IntoStringError, _ other: IntoStringError, at location: Location) throws(Panic)
            -> Swift.Bool
        {
            value.inner.elements == other.inner.elements && value.error == other.error
        }
    }

    /// Its source is the `Utf8Error` it holds.
    public enum Error: ErrorWitness {
        public typealias Value = IntoStringError
        public typealias Bound0 = Debug
        public typealias Bound1 = Display

        public static func source(_ value: IntoStringError) throws(Panic) -> DynError? {
            let error = value.error
            return DynError(
                { (formatter: Formatter) throws(Panic) -> FmtResult in try Utf8Error.Display.fmt(error, formatter) },
                { (formatter: Formatter) throws(Panic) -> FmtResult in try Utf8Error.Debug.fmt(error, formatter) },
                { () throws(Panic) -> DynError? in nil },
                { () throws(Panic) -> Void in },
                RustLayout.utf8Error
            )
        }
    }
}

/// `ffi::FromBytesWithNulError`: an interior nul, at its position, or none at the end.
public enum FromBytesWithNulError: Equatable {
    case InteriorNul(Swift.UInt)
    case NotNulTerminated

    /// The variant's place in Rust's declaration, which a pattern compares.
    public var variant: Swift.Int {
        switch self {
        case .InteriorNul: 0
        case .NotNulTerminated: 1
        }
    }

    /// What a pattern of `InteriorNul` binds, read, and written through a `ref mut` binding.
    public var interiorNulValue: Swift.UInt {
        get {
            guard case .InteriorNul(let position) = self else {
                fatalError("rydshift: the position of a `FromBytesWithNulError` of none")
            }
            return position
        }
        set {
            guard case .InteriorNul = self else {
                fatalError("rydshift: the position of a `FromBytesWithNulError` of none")
            }
            self = .InteriorNul(newValue)
        }
    }

    public enum Debug: DebugWitness {
        public static func fmt(_ value: FromBytesWithNulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .InteriorNul(let at):
                return try Formatter.debugStruct(formatter, Str("InteriorNul"), [(Str("position"), positionField(at))])
            case .NotNulTerminated:
                return try formatter.writeStr(Str("NotNulTerminated"))
            }
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: FromBytesWithNulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .InteriorNul(let at):
                return try pieces(formatter, ["data provided contains an interior nul byte at byte position ", "\(at)"])
            case .NotNulTerminated:
                return try pieces(formatter, ["data provided is not nul terminated"])
            }
        }
    }

    public typealias Clone = Copied<FromBytesWithNulError>
    public typealias Copy = Copied<FromBytesWithNulError>
    public typealias PartialEq = Primitive<FromBytesWithNulError>

    public enum Error: ErrorWitness {
        public typealias Value = FromBytesWithNulError
        public typealias Bound0 = Debug
        public typealias Bound1 = Display
    }
}

/// `ffi::FromBytesUntilNulError`: bytes that hold no nul.
public struct FromBytesUntilNulError: Equatable {
    public init() {}

    /// Its derive's, of the unit it holds.
    public enum Debug: DebugWitness {
        public static func fmt(_ value: FromBytesUntilNulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let unit = DynDebug { (inner: Formatter) throws(Panic) in try Unit.Debug.fmt((), inner) }
            return try Formatter.debugTuple(formatter, Str("FromBytesUntilNulError"), [unit])
        }
    }

    public enum Display: DisplayWitness {
        public static func fmt(_ value: FromBytesUntilNulError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try pieces(formatter, ["data provided does not contain a nul"])
        }
    }

    public typealias Clone = Copied<FromBytesUntilNulError>
    public typealias Copy = Copied<FromBytesUntilNulError>
    public typealias PartialEq = Primitive<FromBytesUntilNulError>

    public enum Error: ErrorWitness {
        public typealias Value = FromBytesUntilNulError
        public typealias Bound0 = Debug
        public typealias Bound1 = Display
    }
}
