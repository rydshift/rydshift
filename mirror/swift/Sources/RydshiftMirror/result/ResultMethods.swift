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
    static func failed<Shown: DebugWitness>(_ message: [UInt8], _ value: Shown.Value, _ shown: Shown.Type, at location: Location)
        throws(Panic) -> Never
    {
        try Panics.raise(bytes: message + Array(": ".utf8) + (try Formatter.debugged(value, shown)), at: location)
    }

    public func unwrap<Failure: DebugWitness>(_ failure: Failure.Type, at location: Location) throws(Panic) -> T where Failure.Value == E {
        switch self {
        case .ok(let held): return held
        case .err(let error):
            try Self.failed(Array("called `Result::unwrap()` on an `Err` value".utf8), error, failure, at: location)
        }
    }

    public func expect<Failure: DebugWitness>(_ message: Str, _ failure: Failure.Type, at location: Location) throws(Panic) -> T
    where Failure.Value == E {
        switch self {
        case .ok(let held): return held
        case .err(let error): try Self.failed(Array(message.bytes), error, failure, at: location)
        }
    }

    public func unwrapErr<Held: DebugWitness>(_ held: Held.Type, at location: Location) throws(Panic) -> E where Held.Value == T {
        switch self {
        case .ok(let value):
            try Self.failed(Array("called `Result::unwrap_err()` on an `Ok` value".utf8), value, held, at: location)
        case .err(let error): return error
        }
    }

    public func expectErr<Held: DebugWitness>(_ message: Str, _ held: Held.Type, at location: Location) throws(Panic) -> E
    where Held.Value == T {
        switch self {
        case .ok(let value): try Self.failed(Array(message.bytes), value, held, at: location)
        case .err(let error): return error
        }
    }

    /// `failed`, and `value` then dropped by `dropValue` as the panic unwinds, as it unwinds out
    /// of the frame of Rust's that held it.
    static func failed<Shown: DebugWitness>(
        _ message: [UInt8], _ value: Shown.Value, _ shown: Shown.Type,
        _ dropValue: (Shown.Value) throws(Panic) -> Void, at location: Location
    ) throws(Panic) -> Never {
        do {
            try failed(message, value, shown, at: location)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropValue(value) }
            throw panic
        }
    }

    /// `unwrap` of a result whose error has glue, which `dropError` runs.
    public func unwrap<Failure: DebugWitness>(
        _ failure: Failure.Type, _ dropError: (E) throws(Panic) -> Void, at location: Location
    )
        throws(Panic) -> T where Failure.Value == E
    {
        switch self {
        case .ok(let held): return held
        case .err(let error):
            try Self.failed(
                Array("called `Result::unwrap()` on an `Err` value".utf8), error, failure, dropError, at: location)
        }
    }

    /// `expect` of a result whose error has glue, which `dropError` runs.
    public func expect<Failure: DebugWitness>(
        _ message: Str, _ failure: Failure.Type, _ dropError: (E) throws(Panic) -> Void,
        at location: Location
    ) throws(Panic) -> T where Failure.Value == E {
        switch self {
        case .ok(let held): return held
        case .err(let error): try Self.failed(Array(message.bytes), error, failure, dropError, at: location)
        }
    }

    /// `unwrap_err` of a result whose value has glue, which `dropValue` runs.
    public func unwrapErr<Held: DebugWitness>(
        _ held: Held.Type, _ dropValue: (T) throws(Panic) -> Void, at location: Location
    )
        throws(Panic) -> E where Held.Value == T
    {
        switch self {
        case .ok(let value):
            try Self.failed(
                Array("called `Result::unwrap_err()` on an `Ok` value".utf8), value, held, dropValue, at: location)
        case .err(let error): return error
        }
    }

    /// `expect_err` of a result whose value has glue, which `dropValue` runs.
    public func expectErr<Held: DebugWitness>(
        _ message: Str, _ held: Held.Type, _ dropValue: (T) throws(Panic) -> Void,
        at location: Location
    ) throws(Panic) -> E where Held.Value == T {
        switch self {
        case .ok(let value): try Self.failed(Array(message.bytes), value, held, dropValue, at: location)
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

    public func map<Mapped, Failure: Swift.Error>(_ operation: (T) throws(Failure) -> Mapped) throws(Failure) -> RustResult<Mapped, E> {
        switch self {
        case .ok(let held): return .ok(try operation(held))
        case .err(let error): return .err(error)
        }
    }

    public func mapErr<Mapped, Failure: Swift.Error>(_ operation: (E) throws(Failure) -> Mapped) throws(Failure) -> RustResult<T, Mapped> {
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

    /// `unwrap_or_default` where its error has glue. The error stays live while the default is
    /// made, then drops before the default is returned; a panic of that drop leaks the default,
    /// which is already Rust's return value.
    public func unwrapOrDefault<Defaulted: DefaultWitness>(
        _ defaulted: Defaulted.Type, _ dropError: (E) throws(Panic) -> Void
    ) throws(Panic) -> T where Defaulted.Value == T {
        let error: E
        switch self {
        case .ok(let held): return held
        case .err(let held): error = held
        }
        let made: T
        do {
            made = try Defaulted.default()
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in try dropError(error) }
            throw panic
        }
        try dropError(error)
        return made
    }

    /// `cloned` of a `Result<&T, E>`, by `Cloning`.
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) throws(Panic) -> RustResult<T, E>
    where Cloning.Value == T {
        switch self {
        case .ok(let held):
            return .ok(try Cloning.clone(
                held, at: StdLocations.current.library.resultClonedValue))
        case .err(let error): return .err(error)
        }
    }
}

extension MutRef {
    /// `Result::as_mut`: the place of what it holds, `Ok`'s or `Err`'s.
    public func asMut<Held, Failure>() -> RustResult<MutRef<Held>, MutRef<Failure>>
    where T == RustResult<Held, Failure> {
        switch value {
        case .ok:
            return .ok(
                MutRef<Held>(get: { self.value.okValue }, set: { (written: Held) in self.value = .ok(written) }))
        case .err:
            return .err(
                MutRef<Failure>(
                    get: { self.value.errValue }, set: { (written: Failure) in self.value = .err(written) }))
        }
    }

    /// `Result::as_mut` where both variants hold reference-like runtime objects.
    public func asMutObjects<Held, Failure>() -> RustResult<Held, Failure>
    where T == RustResult<Held, Failure> {
        value
    }

    /// `Result::as_mut` where only `Ok` holds a reference-like runtime object.
    public func asMutOkObject<Held, Failure>() -> RustResult<Held, MutRef<Failure>>
    where T == RustResult<Held, Failure> {
        switch value {
        case .ok(let held): return .ok(held)
        case .err:
            return .err(MutRef<Failure>(
                get: { self.value.errValue },
                set: { (written: Failure) in self.value = .err(written) }))
        }
    }

    /// `Result::as_mut` where only `Err` holds a reference-like runtime object.
    public func asMutErrObject<Held, Failure>() -> RustResult<MutRef<Held>, Failure>
    where T == RustResult<Held, Failure> {
        switch value {
        case .ok:
            return .ok(MutRef<Held>(
                get: { self.value.okValue },
                set: { (written: Held) in self.value = .ok(written) }))
        case .err(let failure): return .err(failure)
        }
    }
}
