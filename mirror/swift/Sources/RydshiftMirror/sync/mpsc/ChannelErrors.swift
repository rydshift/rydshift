/// `mpsc::SendError<T>`: a send to a channel whose receiver is gone, holding what was sent.
public struct SendError<Element> {
    public var _0: Element

    public init(_ value: Element) {
        _0 = value
    }

    /// Rust's writes none of what it holds.
    public enum Debug: DebugWitness {
        public typealias Value = SendError<Element>

        public static func fmt(_ value: SendError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try DebugStruct(formatter, Str("SendError")).finishNonExhaustive()
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = SendError<Element>

        public static func fmt(_ value: SendError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Str("sending on a closed channel"))
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = SendError<Element>

        public static func clone(_ value: SendError<Element>, at location: Location) throws(Panic) -> SendError<Element> {
            SendError(try Held.clone(
                value._0, at: StdLocations.current.library.sendErrorCloneValue))
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == Element {
        public typealias Value = SendError<Element>

        public static func copy(_ value: SendError<Element>) -> SendError<Element> {
            SendError(Held.copy(value._0))
        }
    }

    /// Derived: what each holds compared by `eq`.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = SendError<Element>
        public typealias Other = SendError<Element>

        public static func eq(_ value: SendError<Element>, _ other: SendError<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value._0, other._0, at: StdLocations.current.library.sendErrorEqValue)
        }
    }
}

/// `mpsc::TrySendError<T>`: a `try_send` that could not send, holding what was sent.
public enum TrySendError<Element> {
    case Full(Element)
    case Disconnected(Element)

    /// `From<SendError<T>>`: a send to a channel whose receiver is gone.
    public static func from(_ error: SendError<Element>) -> TrySendError<Element> {
        .Disconnected(error._0)
    }

    /// Rust's writes the variant's path and none of what it holds.
    public enum Debug: DebugWitness {
        public typealias Value = TrySendError<Element>

        public static func fmt(_ value: TrySendError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Full: return try DebugTuple(formatter, Str("TrySendError::Full")).finishNonExhaustive()
            case .Disconnected:
                return try DebugTuple(formatter, Str("TrySendError::Disconnected")).finishNonExhaustive()
            }
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TrySendError<Element>

        public static func fmt(_ value: TrySendError<Element>, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Full: return try formatter.pad(Str("sending on a full channel"))
            case .Disconnected: return try formatter.pad(Str("sending on a closed channel"))
            }
        }
    }

    public enum Clone<Held: CloneWitness>: CloneWitness where Held.Value == Element {
        public typealias Value = TrySendError<Element>

        public static func clone(_ value: TrySendError<Element>, at location: Location) throws(Panic) -> TrySendError<Element> {
            switch value {
            case .Full(let held):
                return .Full(try Held.clone(
                    held, at: StdLocations.current.library.trySendErrorCloneValue))
            case .Disconnected(let held):
                return .Disconnected(try Held.clone(
                    held, at: StdLocations.current.library.trySendErrorCloneValue))
            }
        }
    }

    public enum Copy<Held: CopyWitness>: CopyWitness where Held.Value == Element {
        public typealias Value = TrySendError<Element>

        public static func copy(_ value: TrySendError<Element>) -> TrySendError<Element> {
            switch value {
            case .Full(let held): .Full(Held.copy(held))
            case .Disconnected(let held): .Disconnected(Held.copy(held))
            }
        }
    }

    /// Derived: equal where both are the same variant and what they hold is equal by `eq`.
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element, Held.Other == Element {
        public typealias Value = TrySendError<Element>
        public typealias Other = TrySendError<Element>

        public static func eq(_ value: TrySendError<Element>, _ other: TrySendError<Element>, at location: Location) throws(Panic) -> Swift.Bool {
            switch (value, other) {
            case (.Full(let held), .Full(let compared)), (.Disconnected(let held), .Disconnected(let compared)):
                return try Held.eq(
                    held, compared, at: StdLocations.current.library.trySendErrorEqValue)
            case (.Full, .Disconnected), (.Disconnected, .Full):
                return false
            }
        }
    }
}

/// `mpsc::RecvError`: a `recv` of a channel every sender of which is gone, and which holds nothing.
public struct RecvError: Equatable, Sendable {
    public init() {}

    /// Derived: the struct's name.
    public enum Debug: DebugWitness {
        public typealias Value = RecvError

        public static func fmt(_ value: RecvError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("RecvError"))
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = RecvError

        public static func fmt(_ value: RecvError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Str("receiving on a closed channel"))
        }
    }

    public typealias Clone = Copied<RecvError>
    public typealias Copy = Copied<RecvError>
    public typealias PartialEq = Primitive<RecvError>
}

/// `mpsc::TryRecvError`.
public enum TryRecvError: Equatable, Sendable {
    case Empty
    case Disconnected

    /// `From<RecvError>`.
    public static func from(_ error: RecvError) -> TryRecvError {
        .Disconnected
    }

    /// Derived: the variant's name.
    public enum Debug: DebugWitness {
        public typealias Value = TryRecvError

        public static func fmt(_ value: TryRecvError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Empty: return try formatter.writeStr(Str("Empty"))
            case .Disconnected: return try formatter.writeStr(Str("Disconnected"))
            }
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryRecvError

        public static func fmt(_ value: TryRecvError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Empty: return try formatter.pad(Str("receiving on an empty channel"))
            case .Disconnected: return try formatter.pad(Str("receiving on a closed channel"))
            }
        }
    }

    public typealias Clone = Copied<TryRecvError>
    public typealias Copy = Copied<TryRecvError>
    public typealias PartialEq = Primitive<TryRecvError>
}

/// `mpsc::RecvTimeoutError`.
public enum RecvTimeoutError: Equatable, Sendable {
    case Timeout
    case Disconnected

    /// `From<RecvError>`.
    public static func from(_ error: RecvError) -> RecvTimeoutError {
        .Disconnected
    }

    /// Derived: the variant's name.
    public enum Debug: DebugWitness {
        public typealias Value = RecvTimeoutError

        public static func fmt(_ value: RecvTimeoutError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Timeout: return try formatter.writeStr(Str("Timeout"))
            case .Disconnected: return try formatter.writeStr(Str("Disconnected"))
            }
        }
    }

    public enum Display: DisplayWitness {
        public typealias Value = RecvTimeoutError

        public static func fmt(_ value: RecvTimeoutError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Timeout: return try formatter.pad(Str("timed out waiting on channel"))
            case .Disconnected: return try formatter.pad(Str("channel is empty and sending half is closed"))
            }
        }
    }

    public typealias Clone = Copied<RecvTimeoutError>
    public typealias Copy = Copied<RecvTimeoutError>
    public typealias PartialEq = Primitive<RecvTimeoutError>
}

extension SendError {
    /// `SendError<T>` as generic code that holds the message otherwise holds it.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (Element) throws(Failure) -> Other) throws(Failure) -> SendError<Other> {
        SendError<Other>(try crossing(_0))
    }
}

extension TrySendError {
    /// `TrySendError<T>` as generic code that holds the message otherwise holds it.
    public func crossed<Other, Failure: Swift.Error>(_ crossing: (Element) throws(Failure) -> Other) throws(Failure) -> TrySendError<Other> {
        switch self {
        case .Full(let message): .Full(try crossing(message))
        case .Disconnected(let message): .Disconnected(try crossing(message))
        }
    }
}
