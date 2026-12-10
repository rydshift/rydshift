// `Try`, `FromResidual` and `Residual` as generic code holds them, and the standard library's
// impls of them: of `Option`, `Result` and `ControlFlow`, which is held as a `Result` is,
// `Continue` first, and of a `Poll` of a `Result` or of an optional `Result`. A residual is the
// type of the family that holds no output: `Option<Infallible>`, `Result<Infallible, E>`.

/// `Try` of `Value`: what it goes on with, `Output`, and what stops it, `Residual`, of which it is
/// made again: it is its own `FromResidual` of its own residual.
public protocol TryWitness: FromResidualWitness {
    associatedtype Output
    static func fromOutput(_ output: Output) throws(Panic) -> Value
    /// The `ControlFlow` of what it goes on with or stops at, held as a `Result` is.
    static func branch(_ value: Value) throws(Panic) -> RustResult<Output, Residual>
}

/// `FromResidual<Residual>` of `Value`.
public protocol FromResidualWitness {
    associatedtype Value
    associatedtype Residual
    static func fromResidual(_ residual: Residual) throws(Panic) -> Value
    /// `from_residual` of a call that hands its location, which an impl that tracks its caller,
    /// as `Result`'s does, reports what it converts at.
    static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Value
}

extension FromResidualWitness {
    public static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Value {
        try fromResidual(residual)
    }
}

/// `Residual<Output>` of `Value`: the type of its family that goes on with `Output`, `TryType`,
/// beside `TryTypeBound0`, its `Try`.
public protocol ResidualWitness {
    associatedtype Value
    associatedtype Output
    associatedtype TryType
    associatedtype TryTypeBound0: TryWitness
    where TryTypeBound0.Value == TryType, TryTypeBound0.Output == Output, TryTypeBound0.Residual == Value
}

/// `Try` of `Option<T>`, whose residual is `None`.
public enum TryOption<Element>: TryWitness {
    public typealias Value = Element?
    public typealias Output = Element
    public typealias Residual = Swift.Never?

    public static func fromOutput(_ output: Element) throws(Panic) -> Element? { .some(output) }

    public static func branch(_ value: Element?) throws(Panic) -> RustResult<Element, Swift.Never?> {
        guard let held = value else { return .err(nil) }
        return .ok(held)
    }

    public static func fromResidual(_ residual: Swift.Never?) throws(Panic) -> Element? { nil }
}

/// `Try` of `Result<T, E>`, or of `ControlFlow<E, T>`, held alike, whose residual is the error.
public enum TryResult<Element, Failure>: TryWitness {
    public typealias Value = RustResult<Element, Failure>
    public typealias Output = Element
    public typealias Residual = RustResult<Swift.Never, Failure>

    public static func fromOutput(_ output: Element) throws(Panic) -> RustResult<Element, Failure> { .ok(output) }

    public static func branch(_ value: RustResult<Element, Failure>) throws(Panic) -> RustResult<Element, RustResult<Swift.Never, Failure>> {
        switch value {
        case .ok(let held): return .ok(held)
        case .err(let failure): return .err(.err(failure))
        }
    }

    public static func fromResidual(_ residual: RustResult<Swift.Never, Failure>) throws(Panic) -> RustResult<Element, Failure> {
        switch residual {
        case .ok(let never): switch never {}
        case .err(let failure): return .err(failure)
        }
    }
}

/// `Try` of `Poll<Result<T, E>>`, which goes on with the poll of the value.
public enum TryPollResult<Element, Failure>: TryWitness {
    public typealias Value = Poll<RustResult<Element, Failure>>
    public typealias Output = Poll<Element>
    public typealias Residual = RustResult<Swift.Never, Failure>

    public static func fromOutput(_ output: Poll<Element>) throws(Panic) -> Poll<RustResult<Element, Failure>> {
        switch output {
        case .ready(let held): return .ready(.ok(held))
        case .pending: return .pending
        }
    }

    public static func branch(_ value: Poll<RustResult<Element, Failure>>) throws(Panic) -> RustResult<Poll<Element>, RustResult<Swift.Never, Failure>> {
        switch value {
        case .ready(.ok(let held)): return .ok(.ready(held))
        case .ready(.err(let failure)): return .err(.err(failure))
        case .pending: return .ok(.pending)
        }
    }

    public static func fromResidual(_ residual: RustResult<Swift.Never, Failure>) throws(Panic) -> Poll<RustResult<Element, Failure>> {
        .ready(try TryResult<Element, Failure>.fromResidual(residual))
    }
}

/// `Try` of `Poll<Option<Result<T, E>>>`, which goes on with the poll of the optional value.
public enum TryPollOptionResult<Element, Failure>: TryWitness {
    public typealias Value = Poll<RustResult<Element, Failure>?>
    public typealias Output = Poll<Element?>
    public typealias Residual = RustResult<Swift.Never, Failure>

    public static func fromOutput(_ output: Poll<Element?>) throws(Panic) -> Poll<RustResult<Element, Failure>?> {
        switch output {
        case .ready(.some(let held)): return .ready(.some(.ok(held)))
        case .ready(.none): return .ready(nil)
        case .pending: return .pending
        }
    }

    public static func branch(_ value: Poll<RustResult<Element, Failure>?>) throws(Panic) -> RustResult<Poll<Element?>, RustResult<Swift.Never, Failure>> {
        switch value {
        case .ready(.some(.ok(let held))): return .ok(.ready(.some(held)))
        case .ready(.some(.err(let failure))): return .err(.err(failure))
        case .ready(.none): return .ok(.ready(nil))
        case .pending: return .ok(.pending)
        }
    }

    public static func fromResidual(_ residual: RustResult<Swift.Never, Failure>) throws(Panic) -> Poll<RustResult<Element, Failure>?> {
        .ready(.some(try TryResult<Element, Failure>.fromResidual(residual)))
    }
}

/// `FromResidual<Option<Infallible>>` of `Option<T>`: `None`.
public enum FromResidualOption<Element>: FromResidualWitness {
    public typealias Value = Element?
    public typealias Residual = Swift.Never?

    public static func fromResidual(_ residual: Swift.Never?) throws(Panic) -> Element? { nil }
}

/// `FromResidual<Result<Infallible, E>>` of `Result<T, F>`, of `ControlFlow<F, T>` too: the error,
/// as `Converting`, `F`'s `From<E>`, makes it.
public enum FromResidualResult<Element, Converting: FromWitness>: FromResidualWitness {
    public typealias Value = RustResult<Element, Converting.Value>
    public typealias Residual = RustResult<Swift.Never, Converting.Source>

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Value {
        switch residual {
        case .ok(let never): switch never {}
        case .err(let failure): return .err(try Converting.from(failure))
        }
    }

    public static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Value {
        switch residual {
        case .ok(let never): switch never {}
        case .err(let failure): return .err(try Converting.from(failure, at: location))
        }
    }
}

/// `FromResidual<Result<Infallible, E>>` of `Poll<Result<T, F>>`: the error, ready.
public enum FromResidualPollResult<Element, Converting: FromWitness>: FromResidualWitness {
    public typealias Value = Poll<RustResult<Element, Converting.Value>>
    public typealias Residual = RustResult<Swift.Never, Converting.Source>

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Value {
        .ready(try FromResidualResult<Element, Converting>.fromResidual(residual))
    }

    public static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Value {
        .ready(try FromResidualResult<Element, Converting>.fromResidual(residual, at: location))
    }
}

/// `FromResidual<Result<Infallible, E>>` of `Poll<Option<Result<T, F>>>`: the error, ready.
public enum FromResidualPollOptionResult<Element, Converting: FromWitness>: FromResidualWitness {
    public typealias Value = Poll<RustResult<Element, Converting.Value>?>
    public typealias Residual = RustResult<Swift.Never, Converting.Source>

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Value {
        .ready(.some(try FromResidualResult<Element, Converting>.fromResidual(residual)))
    }

    public static func fromResidual(_ residual: Residual, at location: Location) throws(Panic) -> Value {
        .ready(.some(try FromResidualResult<Element, Converting>.fromResidual(residual, at: location)))
    }
}

/// `Residual<O>` of `Option<Infallible>`: `Option<O>`.
public enum ResidualOption<Success>: ResidualWitness {
    public typealias Value = Swift.Never?
    public typealias Output = Success
    public typealias TryType = Success?
    public typealias TryTypeBound0 = TryOption<Success>
}

/// `Residual<O>` of `Result<Infallible, E>`, and of `ControlFlow<E, Infallible>`, held alike:
/// `Result<O, E>`.
public enum ResidualResult<Failure, Success>: ResidualWitness {
    public typealias Value = RustResult<Swift.Never, Failure>
    public typealias Output = Success
    public typealias TryType = RustResult<Success, Failure>
    public typealias TryTypeBound0 = TryResult<Success, Failure>
}
