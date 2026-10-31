// `std::task::Poll<T>`: a value that is ready, or the promise of one later.

public enum Poll<T> {
    case ready(T)
    case pending

    public var isReady: Swift.Bool {
        if case .ready = self { return true }
        return false
    }

    public var isPending: Swift.Bool { !isReady }

    /// What a `Ready` holds, which a pattern reads once it matched one.
    public var readyValue: T {
        guard case .ready(let value) = self else {
            fatalError("rydshift: the value of a `Ready` read from a `Pending`")
        }
        return value
    }

    public func map<U>(_ mapper: (T) throws(Panic) -> U) throws(Panic) -> Poll<U> {
        switch self {
        case .ready(let value): return .ready(try mapper(value))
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
