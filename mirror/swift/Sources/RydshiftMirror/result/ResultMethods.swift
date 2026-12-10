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

    public func unwrap<Failure: DebugWitness>(_ failure: Failure.Type, at location: Location) throws(Panic) -> Element where Failure.Value == FailureType {
        switch self {
        case .ok(let held): return held
        case .err(let error):
            try Self.failed(Array("called `Result::unwrap()` on an `Err` value".utf8), error, failure, at: location)
        }
    }

    public func expect<Failure: DebugWitness>(_ message: Str, _ failure: Failure.Type, at location: Location) throws(Panic) -> Element
    where Failure.Value == FailureType {
        switch self {
        case .ok(let held): return held
        case .err(let error): try Self.failed(Array(message.bytes), error, failure, at: location)
        }
    }

    public func unwrapErr<Held: DebugWitness>(_ held: Held.Type, at location: Location) throws(Panic) -> FailureType where Held.Value == Element {
        switch self {
        case .ok(let value):
            try Self.failed(Array("called `Result::unwrap_err()` on an `Ok` value".utf8), value, held, at: location)
        case .err(let error): return error
        }
    }

    public func expectErr<Held: DebugWitness>(_ message: Str, _ held: Held.Type, at location: Location) throws(Panic) -> FailureType
    where Held.Value == Element {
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
        _ failure: Failure.Type, _ dropError: (FailureType) throws(Panic) -> Void, at location: Location
    )
        throws(Panic) -> Element where Failure.Value == FailureType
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
        _ message: Str, _ failure: Failure.Type, _ dropError: (FailureType) throws(Panic) -> Void,
        at location: Location
    ) throws(Panic) -> Element where Failure.Value == FailureType {
        switch self {
        case .ok(let held): return held
        case .err(let error): try Self.failed(Array(message.bytes), error, failure, dropError, at: location)
        }
    }

    /// `unwrap_err` of a result whose value has glue, which `dropValue` runs.
    public func unwrapErr<Held: DebugWitness>(
        _ held: Held.Type, _ dropValue: (Element) throws(Panic) -> Void, at location: Location
    )
        throws(Panic) -> FailureType where Held.Value == Element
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
        _ message: Str, _ held: Held.Type, _ dropValue: (Element) throws(Panic) -> Void,
        at location: Location
    ) throws(Panic) -> FailureType where Held.Value == Element {
        switch self {
        case .ok(let value): try Self.failed(Array(message.bytes), value, held, dropValue, at: location)
        case .err(let error): return error
        }
    }

    public var isErr: Swift.Bool { !isOk }

    public func ok() -> Element? {
        guard case .ok(let held) = self else { return nil }
        return held
    }

    public func err() -> FailureType? {
        guard case .err(let error) = self else { return nil }
        return error
    }

    public func map<Mapped, Failure: Swift.Error>(_ operation: (Element) throws(Failure) -> Mapped) throws(Failure) -> RustResult<Mapped, FailureType> {
        switch self {
        case .ok(let held): return .ok(try operation(held))
        case .err(let error): return .err(error)
        }
    }

    public func mapErr<Mapped, Failure: Swift.Error>(_ operation: (FailureType) throws(Failure) -> Mapped) throws(Failure) -> RustResult<Element, Mapped> {
        switch self {
        case .ok(let held): return .ok(held)
        case .err(let error): return .err(try operation(error))
        }
    }

    public func andThen<Mapped>(_ operation: (Element) throws(Panic) -> RustResult<Mapped, FailureType>) throws(Panic)
        -> RustResult<Mapped, FailureType>
    {
        switch self {
        case .ok(let held): return try operation(held)
        case .err(let error): return .err(error)
        }
    }

    public func orElse<Mapped>(_ operation: (FailureType) throws(Panic) -> RustResult<Element, Mapped>) throws(Panic)
        -> RustResult<Element, Mapped>
    {
        switch self {
        case .ok(let held): return .ok(held)
        case .err(let error): return try operation(error)
        }
    }

    public func unwrapOr(_ fallback: Element) -> Element {
        guard case .ok(let held) = self else { return fallback }
        return held
    }

    public func unwrapOrElse(_ operation: (FailureType) throws(Panic) -> Element) throws(Panic) -> Element {
        switch self {
        case .ok(let held): return held
        case .err(let error): return try operation(error)
        }
    }

    public func unwrapOrDefault<Defaulted: DefaultWitness>(_ defaulted: Defaulted.Type) throws(Panic) -> Element
    where Defaulted.Value == Element {
        guard case .ok(let held) = self else { return try Defaulted.default() }
        return held
    }

    /// `unwrap_or_default` where its error has glue. The error stays live while the default is
    /// made, then drops before the default is returned; a panic of that drop leaks the default,
    /// which is already Rust's return value.
    public func unwrapOrDefault<Defaulted: DefaultWitness>(
        _ defaulted: Defaulted.Type, _ dropError: (FailureType) throws(Panic) -> Void
    ) throws(Panic) -> Element where Defaulted.Value == Element {
        let error: FailureType
        switch self {
        case .ok(let held): return held
        case .err(let held): error = held
        }
        let made: Element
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
    public func cloned<Cloning: CloneWitness>(_ cloning: Cloning.Type) throws(Panic) -> RustResult<Element, FailureType>
    where Cloning.Value == Element {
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
    where Element == RustResult<Held, Failure> {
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
    where Element == RustResult<Held, Failure> {
        value
    }

    /// `Result::as_mut` where only `Ok` holds a reference-like runtime object.
    public func asMutOkObject<Held, Failure>() -> RustResult<Held, MutRef<Failure>>
    where Element == RustResult<Held, Failure> {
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
    where Element == RustResult<Held, Failure> {
        switch value {
        case .ok:
            return .ok(MutRef<Held>(
                get: { self.value.okValue },
                set: { (written: Held) in self.value = .ok(written) }))
        case .err(let failure): return .err(failure)
        }
    }
}
