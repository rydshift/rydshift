// `std::task::Poll<T>`: a value that is ready, or the promise of one later.

public enum Poll<T> {
    case ready(T)
    case pending

    public var isReady: Swift.Bool {
        if case .ready = self { return true }
        return false
    }

    public var isPending: Swift.Bool { !isReady }

    /// What a `Ready` holds, which a pattern reads once it matched one, and writes through a
    /// `ref mut` binding.
    public var readyValue: T {
        get {
            guard case .ready(let value) = self else {
                fatalError("rydshift: the value of a `Ready` read from a `Pending`")
            }
            return value
        }
        set {
            guard case .ready = self else {
                fatalError("rydshift: the value of a `Ready` written to a `Pending`")
            }
            self = .ready(newValue)
        }
    }

    public func map<U>(_ mapper: (T) throws(Panic) -> U) throws(Panic) -> Poll<U> {
        switch self {
        case .ready(let value): return .ready(try mapper(value))
        case .pending: return .pending
        }
    }

    /// The poll in a place both sides of a call reach, made again around what it holds as the other
    /// side holds it, each object of the runtime's in it a view (`Placing.swift`).
    public func placed<U>(_ each: (T) -> U) -> Poll<U> {
        switch self {
        case .ready(let value): return .ready(each(value))
        case .pending: return .pending
        }
    }
}

/// `?` of a poll of a result, as `Try` of `Poll<Result<O, E>>` and `Poll<Option<Result<O, E>>>`
/// is: a ready error is returned, and anything else is given as a poll without the `Ok`.
extension Poll {
    /// The error of a `Ready(Err)`, which `?` returns.
    public func readyError<O, E>() -> E? where T == RustResult<O, E> {
        guard case .ready(.err(let error)) = self else { return nil }
        return error
    }

    /// The poll of what a `Ready(Ok)` holds, which `?` gives where it does not return.
    public func readyOk<O, E>() -> Poll<O> where T == RustResult<O, E> {
        switch self {
        case .ready(let result): return .ready(result.okValue)
        case .pending: return .pending
        }
    }

    /// The error of a `Ready(Some(Err))`, which `?` returns.
    public func readySomeError<O, E>() -> E? where T == RustResult<O, E>? {
        guard case .ready(.some(.err(let error))) = self else { return nil }
        return error
    }

    /// The poll of what a `Ready(Some(Ok))` holds, or of a `Ready(None)`, which `?` gives where it
    /// does not return.
    public func readySomeOk<O, E>() -> Poll<O?> where T == RustResult<O, E>? {
        switch self {
        case .ready(let item): return .ready(item.map { (result: RustResult<O, E>) in result.okValue })
        case .pending: return .pending
        }
    }
}

/// `map_ok` and `map_err` of a poll of a result, and of a poll of an option of one: what a ready
/// `Ok` or `Err` holds mapped, and anything else as it is.
extension Poll {
    public func mapOk<O, E, Mapped>(_ mapper: (O) throws(Panic) -> Mapped) throws(Panic)
        -> Poll<RustResult<Mapped, E>> where T == RustResult<O, E>
    {
        switch self {
        case .ready(.ok(let value)): return .ready(.ok(try mapper(value)))
        case .ready(.err(let error)): return .ready(.err(error))
        case .pending: return .pending
        }
    }

    public func mapErr<O, E, Mapped>(_ mapper: (E) throws(Panic) -> Mapped) throws(Panic)
        -> Poll<RustResult<O, Mapped>> where T == RustResult<O, E>
    {
        switch self {
        case .ready(.ok(let value)): return .ready(.ok(value))
        case .ready(.err(let error)): return .ready(.err(try mapper(error)))
        case .pending: return .pending
        }
    }

    public func mapSomeOk<O, E, Mapped>(_ mapper: (O) throws(Panic) -> Mapped) throws(Panic)
        -> Poll<RustResult<Mapped, E>?> where T == RustResult<O, E>?
    {
        switch self {
        case .ready(.some(.ok(let value))): return .ready(.ok(try mapper(value)))
        case .ready(.some(.err(let error))): return .ready(.err(error))
        case .ready(.none): return .ready(nil)
        case .pending: return .pending
        }
    }

    public func mapSomeErr<O, E, Mapped>(_ mapper: (E) throws(Panic) -> Mapped) throws(Panic)
        -> Poll<RustResult<O, Mapped>?> where T == RustResult<O, E>?
    {
        switch self {
        case .ready(.some(.ok(let value))): return .ready(.ok(value))
        case .ready(.some(.err(let error))): return .ready(.err(try mapper(error)))
        case .ready(.none): return .ready(nil)
        case .pending: return .pending
        }
    }
}
