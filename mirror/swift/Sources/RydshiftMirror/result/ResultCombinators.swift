// What `Result<T, E>` tests, inspects and combines of what it holds.

extension RustResult {
    /// `Result::is_ok_and`.
    public func isOkAnd(_ predicate: (T) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard case .ok(let held) = self else { return false }
        return try predicate(held)
    }

    /// `Result::is_err_and`.
    public func isErrAnd(_ predicate: (E) throws(Panic) -> Swift.Bool) throws(Panic) -> Swift.Bool {
        guard case .err(let error) = self else { return false }
        return try predicate(error)
    }

    /// `Result::map_or`.
    public func mapOr<Mapped>(_ fallback: Mapped, _ operation: (T) throws(Panic) -> Mapped) throws(Panic)
        -> Mapped
    {
        guard case .ok(let held) = self else { return fallback }
        return try operation(held)
    }

    /// `Result::map_or_else`.
    public func mapOrElse<Mapped>(
        _ fallback: (E) throws(Panic) -> Mapped, _ operation: (T) throws(Panic) -> Mapped
    ) throws(Panic) -> Mapped {
        switch self {
        case .ok(let held): return try operation(held)
        case .err(let error): return try fallback(error)
        }
    }

    /// `Result::inspect`: the result, after `operation` has seen what `Ok` holds.
    public func inspect(_ operation: (T) throws(Panic) -> Void) throws(Panic) -> RustResult<T, E> {
        if case .ok(let held) = self { try operation(held) }
        return self
    }

    /// `Result::inspect_err`: the result, after `operation` has seen what `Err` holds.
    public func inspectErr(_ operation: (E) throws(Panic) -> Void) throws(Panic) -> RustResult<T, E> {
        if case .err(let error) = self { try operation(error) }
        return self
    }

    /// `Result::and`: `other` where this holds a value, and this error otherwise.
    public func and<Other>(_ other: RustResult<Other, E>) -> RustResult<Other, E> {
        switch self {
        case .ok: return other
        case .err(let error): return .err(error)
        }
    }

    /// `Result::or`: this value where it holds one, and `other` otherwise.
    public func or<Failure>(_ other: RustResult<T, Failure>) -> RustResult<T, Failure> {
        switch self {
        case .ok(let held): return .ok(held)
        case .err: return other
        }
    }

    /// `Result::unwrap_unchecked`: what `Ok` holds, which the caller has made sure of, so where
    /// it is called reports nothing.
    public func unwrapUnchecked(at location: Location) -> T {
        okValue
    }

    /// `Result::unwrap_err_unchecked`: what `Err` holds, which the caller has made sure of, so
    /// where it is called reports nothing.
    public func unwrapErrUnchecked(at location: Location) -> E {
        errValue
    }

    /// `Result::flatten`: the result this holds as its value, or this error.
    public func flatten<Held>() -> RustResult<Held, E> where T == RustResult<Held, E> {
        switch self {
        case .ok(let inner): return inner
        case .err(let error): return .err(error)
        }
    }
}
