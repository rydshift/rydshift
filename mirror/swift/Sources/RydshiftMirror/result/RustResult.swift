/// `Result<T, E>`. Swift's own asks its error to be an `Error`, which Rust's need not be.
public enum RustResult<T, E> {
    case ok(T)
    case err(E)
}
