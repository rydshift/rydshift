/// `std::task::Context`. A `&mut` of one is the object, which an assignment through it changes in
/// place.
public final class Context {
    public var waker: Waker

    /// `Context::from_waker`.
    public init(fromWaker waker: Waker) {
        self.waker = waker
    }

    /// `mem::replace` of the context a `&mut` is, and an assignment through one: it holds
    /// `other`'s waker, and what it held is a context of its own.
    public func replace(with other: Context) -> Context {
        let old = Context(fromWaker: waker)
        waker = other.waker
        return old
    }

    /// `mem::swap` of two contexts.
    public func swap(with other: Context) {
        if self === other { return }
        Swift.swap(&waker, &other.waker)
    }

    /// Rust's `Debug`, of its waker.
    public enum Debug: DebugWitness {
        public typealias Value = Context

        public static func fmt(_ value: Context, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("Context"),
                [
                    (
                        Str("waker"),
                        DynDebug { (field: Formatter) throws(Panic) in try Waker.Debug.fmt(value.waker, field) }
                    )
                ])
        }
    }
}
