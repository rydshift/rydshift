// The methods of `Result<T, E>`.

extension Formatter {
    /// What `Shown`'s `Debug` writes of `value`, as a panic's message reports it.
    static func debugged<Shown: DebugWitness>(_ value: Shown.Value, _ shown: Shown.Type) throws(Panic)
        -> [UInt8]
    {
        let sink = ByteSink()
        _ = try Shown.fmt(value, Formatter(sink))
        return sink.bytes
    }
}

extension RustResult {
    /// Panics with `message` and what `Shown`'s `Debug` writes of `value`, as Rust's
    /// `unwrap_failed` does.
    static func failed<Shown: DebugWitness>(_ message: [UInt8], _ value: Shown.Value, _ shown: Shown.Type)
        throws(Panic) -> Never
    {
        try Panics.raise(bytes: message + Array(": ".utf8) + (try Formatter.debugged(value, shown)))
    }

    public func unwrap<Failure: DebugWitness>(_ failure: Failure.Type) throws(Panic) -> T where Failure.Value == E {
        switch self {
        case .ok(let held): return held
        case .err(let error):
            try Self.failed(Array("called `Result::unwrap()` on an `Err` value".utf8), error, failure)
        }
    }

    public func expect<Failure: DebugWitness>(_ message: Str, _ failure: Failure.Type) throws(Panic) -> T
    where Failure.Value == E {
        switch self {
        case .ok(let held): return held
        case .err(let error): try Self.failed(Array(message.bytes), error, failure)
        }
    }

    public func unwrapErr<Held: DebugWitness>(_ held: Held.Type) throws(Panic) -> E where Held.Value == T {
        switch self {
        case .ok(let value):
            try Self.failed(Array("called `Result::unwrap_err()` on an `Ok` value".utf8), value, held)
        case .err(let error): return error
        }
    }

    public func expectErr<Held: DebugWitness>(_ message: Str, _ held: Held.Type) throws(Panic) -> E
    where Held.Value == T {
        switch self {
        case .ok(let value): try Self.failed(Array(message.bytes), value, held)
        case .err(let error): return error
        }
    }

    public var isErr: Swift.Bool { !isOk }

    public func ok() -> T? {
        guard case .ok(let held) = self else { return nil }
        return held
    }

    public func err() -> E? {
        guard case .err(let error) = self else { return nil }
        return error
    }

    public func map<Mapped>(_ operation: (T) throws(Panic) -> Mapped) throws(Panic) -> RustResult<Mapped, E> {
        switch self {
        case .ok(let held): return .ok(try operation(held))
        case .err(let error): return .err(error)
        }
    }

    public func mapErr<Mapped>(_ operation: (E) throws(Panic) -> Mapped) throws(Panic) -> RustResult<T, Mapped> {
        switch self {
        case .ok(let held): return .ok(held)
        case .err(let error): return .err(try operation(error))
        }
    }

    public func andThen<Mapped>(_ operation: (T) throws(Panic) -> RustResult<Mapped, E>) throws(Panic)
        -> RustResult<Mapped, E>
    {
        switch self {
        case .ok(let held): return try operation(held)
        case .err(let error): return .err(error)
        }
    }

    public func orElse<Mapped>(_ operation: (E) throws(Panic) -> RustResult<T, Mapped>) throws(Panic)
        -> RustResult<T, Mapped>
    {
        switch self {
        case .ok(let held): return .ok(held)
        case .err(let error): return try operation(error)
        }
    }

    public func unwrapOr(_ fallback: T) -> T {
        guard case .ok(let held) = self else { return fallback }
        return held
    }

    public func unwrapOrElse(_ operation: (E) throws(Panic) -> T) throws(Panic) -> T {
        switch self {
        case .ok(let held): return held
        case .err(let error): return try operation(error)
        }
    }

    public func unwrapOrDefault<Defaulted: DefaultWitness>(_ defaulted: Defaulted.Type) throws(Panic) -> T
    where Defaulted.Value == T {
        guard case .ok(let held) = self else { return try Defaulted.default() }
        return held
    }

    /// `cloned` of a `Result<&T, E>`, by `Cloning`.
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) throws(Panic) -> RustResult<T, E>
    where Cloning.Value == T {
        switch self {
        case .ok(let held): return .ok(try Cloning.clone(held))
        case .err(let error): return .err(error)
        }
    }
}
