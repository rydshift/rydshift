// `std::task::Poll<T>`: a value that is ready, or the promise of one later.

public enum Poll<T> {
    case ready(T)
    case pending

    public var isReady: Swift.Bool {
        if case .ready = self { return true }
        return false
    }

    public var isPending: Swift.Bool { !isReady }

    public func map<U>(_ mapper: (T) throws(Panic) -> U) throws(Panic) -> Poll<U> {
        switch self {
        case .ready(let value): return .ready(try mapper(value))
        case .pending: return .pending
        }
    }
}
