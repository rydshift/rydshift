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
