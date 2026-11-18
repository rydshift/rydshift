// `Try`, `FromResidual` and `Residual` as generic code holds them, and the standard library's
// impls of them: of `Option`, `Result` and `ControlFlow`, which is held as a `Result` is,
// `Continue` first, and of a `Poll` of a `Result` or of an optional `Result`. A residual is the
// type of the family that holds no output: `Option<Infallible>`, `Result<Infallible, E>`.

/// `Try` of `Value`: what it goes on with, `Output`, and what stops it, `Residual`, of which it is
/// made again, as its `FromResidual` of its own residual does.
public protocol TryWitness {
    associatedtype Value
    associatedtype Output
    associatedtype Residual
    static func fromOutput(_ output: Output) throws(Panic) -> Value
    /// The `ControlFlow` of what it goes on with or stops at, held as a `Result` is.
    static func branch(_ value: Value) throws(Panic) -> RustResult<Output, Residual>
    static func fromResidual(_ residual: Residual) throws(Panic) -> Value
}

/// `FromResidual<Residual>` of `Value`.
public protocol FromResidualWitness {
    associatedtype Value
    associatedtype Residual
    static func fromResidual(_ residual: Residual) throws(Panic) -> Value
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
public enum TryOption<T>: TryWitness {
    public typealias Value = T?
    public typealias Output = T
    public typealias Residual = Swift.Never?

    public static func fromOutput(_ output: T) -> T? { .some(output) }

    public static func branch(_ value: T?) -> RustResult<T, Swift.Never?> {
        guard let held = value else { return .err(nil) }
        return .ok(held)
    }

    public static func fromResidual(_ residual: Swift.Never?) -> T? { nil }
}

/// `Try` of `Result<T, E>`, or of `ControlFlow<E, T>`, held alike, whose residual is the error.
public enum TryResult<T, E>: TryWitness {
    public typealias Value = RustResult<T, E>
    public typealias Output = T
    public typealias Residual = RustResult<Swift.Never, E>

    public static func fromOutput(_ output: T) -> RustResult<T, E> { .ok(output) }

    public static func branch(_ value: RustResult<T, E>) -> RustResult<T, RustResult<Swift.Never, E>> {
        switch value {
        case .ok(let held): return .ok(held)
        case .err(let failure): return .err(.err(failure))
        }
    }

    public static func fromResidual(_ residual: RustResult<Swift.Never, E>) -> RustResult<T, E> {
        switch residual {
        case .ok(let never): switch never {}
        case .err(let failure): return .err(failure)
        }
    }
}

/// `Try` of `Poll<Result<T, E>>`, which goes on with the poll of the value.
public enum TryPollResult<T, E>: TryWitness {
    public typealias Value = Poll<RustResult<T, E>>
    public typealias Output = Poll<T>
    public typealias Residual = RustResult<Swift.Never, E>

    public static func fromOutput(_ output: Poll<T>) -> Poll<RustResult<T, E>> {
        switch output {
        case .ready(let held): return .ready(.ok(held))
        case .pending: return .pending
        }
    }

    public static func branch(_ value: Poll<RustResult<T, E>>) -> RustResult<Poll<T>, RustResult<Swift.Never, E>> {
        switch value {
        case .ready(.ok(let held)): return .ok(.ready(held))
        case .ready(.err(let failure)): return .err(.err(failure))
        case .pending: return .ok(.pending)
        }
    }

    public static func fromResidual(_ residual: RustResult<Swift.Never, E>) -> Poll<RustResult<T, E>> {
        .ready(TryResult<T, E>.fromResidual(residual))
    }
}

/// `Try` of `Poll<Option<Result<T, E>>>`, which goes on with the poll of the optional value.
public enum TryPollOptionResult<T, E>: TryWitness {
    public typealias Value = Poll<RustResult<T, E>?>
    public typealias Output = Poll<T?>
    public typealias Residual = RustResult<Swift.Never, E>

    public static func fromOutput(_ output: Poll<T?>) -> Poll<RustResult<T, E>?> {
        switch output {
        case .ready(.some(let held)): return .ready(.some(.ok(held)))
        case .ready(.none): return .ready(nil)
        case .pending: return .pending
        }
    }

    public static func branch(_ value: Poll<RustResult<T, E>?>) -> RustResult<Poll<T?>, RustResult<Swift.Never, E>> {
        switch value {
        case .ready(.some(.ok(let held))): return .ok(.ready(.some(held)))
        case .ready(.some(.err(let failure))): return .err(.err(failure))
        case .ready(.none): return .ok(.ready(nil))
        case .pending: return .ok(.pending)
        }
    }

    public static func fromResidual(_ residual: RustResult<Swift.Never, E>) -> Poll<RustResult<T, E>?> {
        .ready(.some(TryResult<T, E>.fromResidual(residual)))
    }
}

/// `FromResidual<Option<Infallible>>` of `Option<T>`: `None`.
public enum FromResidualOption<T>: FromResidualWitness {
    public typealias Value = T?
    public typealias Residual = Swift.Never?

    public static func fromResidual(_ residual: Swift.Never?) -> T? { nil }
}

/// `FromResidual<Result<Infallible, E>>` of `Result<T, F>`, of `ControlFlow<F, T>` too: the error,
/// as `Converting`, `F`'s `From<E>`, makes it.
public enum FromResidualResult<T, Converting: FromWitness>: FromResidualWitness {
    public typealias Value = RustResult<T, Converting.Value>
    public typealias Residual = RustResult<Swift.Never, Converting.Source>

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Value {
        switch residual {
        case .ok(let never): switch never {}
        case .err(let failure): return .err(try Converting.from(failure))
        }
    }
}

/// `FromResidual<Result<Infallible, E>>` of `Poll<Result<T, F>>`: the error, ready.
public enum FromResidualPollResult<T, Converting: FromWitness>: FromResidualWitness {
    public typealias Value = Poll<RustResult<T, Converting.Value>>
    public typealias Residual = RustResult<Swift.Never, Converting.Source>

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Value {
        .ready(try FromResidualResult<T, Converting>.fromResidual(residual))
    }
}

/// `FromResidual<Result<Infallible, E>>` of `Poll<Option<Result<T, F>>>`: the error, ready.
public enum FromResidualPollOptionResult<T, Converting: FromWitness>: FromResidualWitness {
    public typealias Value = Poll<RustResult<T, Converting.Value>?>
    public typealias Residual = RustResult<Swift.Never, Converting.Source>

    public static func fromResidual(_ residual: Residual) throws(Panic) -> Value {
        .ready(.some(try FromResidualResult<T, Converting>.fromResidual(residual)))
    }
}

/// `Residual<O>` of `Option<Infallible>`: `Option<O>`.
public enum ResidualOption<O>: ResidualWitness {
    public typealias Value = Swift.Never?
    public typealias Output = O
    public typealias TryType = O?
    public typealias TryTypeBound0 = TryOption<O>
}

/// `Residual<O>` of `Result<Infallible, E>`, and of `ControlFlow<E, Infallible>`, held alike:
/// `Result<O, E>`.
public enum ResidualResult<E, O>: ResidualWitness {
    public typealias Value = RustResult<Swift.Never, E>
    public typealias Output = O
    public typealias TryType = RustResult<O, E>
    public typealias TryTypeBound0 = TryResult<O, E>
}
