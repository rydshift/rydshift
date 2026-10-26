/// `Result<T, E>`. Swift's own asks its error to be an `Error`, which Rust's need not be.
public enum RustResult<T, E> {
    case ok(T)
    case err(E)

    /// Whether it is `Ok`, as a pattern of it asks.
    public var isOk: Bool {
        if case .ok = self { return true }
        return false
    }

    /// What `Ok` holds, which a pattern reads once it has seen the value is `Ok`.
    public var okValue: T {
        guard case .ok(let value) = self else {
            fatalError("rydshift: the value of an `Ok` read from an `Err`")
        }
        return value
    }

    /// What `Err` holds, which a pattern reads once it has seen the value is `Err`.
    public var errValue: E {
        guard case .err(let error) = self else {
            fatalError("rydshift: the error of an `Err` read from an `Ok`")
        }
        return error
    }
}
