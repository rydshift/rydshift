/// `std::task::Context`. A `&mut` of one is the object, which an assignment through it changes in
/// place. Its local waker is its waker where it was made of a waker alone, and its data what it
/// was built with, where it was.
public final class Context {
    public var waker: Waker
    public var localWaker: Waker
    var data: MutRef<DynAny>?

    /// `Context::from_waker`.
    public init(fromWaker waker: Waker) {
        self.waker = waker
        self.localWaker = waker
        self.data = nil
    }

    init(_ waker: Waker, local localWaker: Waker, data: MutRef<DynAny>?) {
        self.waker = waker
        self.localWaker = localWaker
        self.data = data
    }

    /// `Context::ext`: the data the context was built with, or `unit`, a `()` of the call's own,
    /// each a `&mut dyn Any`.
    public func ext(unit: MutRef<DynAny>) -> MutRef<DynAny> {
        data ?? unit
    }

    /// `mem::replace` of the context a `&mut` is, and an assignment through one: it holds
    /// what `other` holds, and what it held is a context of its own.
    public func replace(with other: Context) -> Context {
        let old = Context(waker, local: localWaker, data: data)
        waker = other.waker
        localWaker = other.localWaker
        data = other.data
        return old
    }

    /// `mem::swap` of two contexts.
    public func swap(with other: Context) {
        if self === other { return }
        Swift.swap(&waker, &other.waker)
        Swift.swap(&localWaker, &other.localWaker)
        Swift.swap(&data, &other.data)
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
