/// `std::task::ContextBuilder`: the wakers and the data a context is built with. Each of its
/// methods gives a builder of its own, as Rust's takes the builder by value.
public final class ContextBuilder {
    public var waker: Waker
    public var localWaker: Waker
    var data: MutRef<DynAny>?

    init(_ waker: Waker, local localWaker: Waker, data: MutRef<DynAny>?) {
        self.waker = waker
        self.localWaker = localWaker
        self.data = data
    }

    /// `ContextBuilder::from_waker`, whose local waker is the waker.
    public convenience init(fromWaker waker: Waker) {
        self.init(waker, local: waker, data: nil)
    }

    /// `ContextBuilder::from`, of what `context` holds.
    public convenience init(of context: Context) {
        self.init(context.waker, local: context.localWaker, data: context.data)
    }

    /// `ContextBuilder::waker`.
    public func withWaker(_ waker: Waker) -> ContextBuilder {
        ContextBuilder(waker, local: localWaker, data: data)
    }

    /// `ContextBuilder::local_waker`.
    public func withLocalWaker(_ localWaker: Waker) -> ContextBuilder {
        ContextBuilder(waker, local: localWaker, data: data)
    }

    /// `ContextBuilder::ext`.
    public func withExt(_ data: MutRef<DynAny>) -> ContextBuilder {
        ContextBuilder(waker, local: localWaker, data: data)
    }

    /// `ContextBuilder::build`.
    public func build() -> Context {
        Context(waker, local: localWaker, data: data)
    }

    /// `mem::replace` of the builder a `&mut` is: it holds what `other` holds, and what it held
    /// is a builder of its own.
    public func replace(with other: ContextBuilder) -> ContextBuilder {
        let old = ContextBuilder(waker, local: localWaker, data: data)
        waker = other.waker
        localWaker = other.localWaker
        data = other.data
        return old
    }

    /// `mem::swap` of two builders.
    public func swap(with other: ContextBuilder) {
        if self === other { return }
        Swift.swap(&waker, &other.waker)
        Swift.swap(&localWaker, &other.localWaker)
        Swift.swap(&data, &other.data)
    }

    /// Rust's derived `Debug`: each field, the private `ExtData` as `Some` of the data's `Debug`
    /// or `None(())`, and the markers that keep the builder's lifetime invariant.
    public enum Debug: DebugWitness {
        public typealias Value = ContextBuilder

        public static func fmt(_ value: ContextBuilder, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let ext = DynDebug { (field: Formatter) throws(Panic) in
                guard let data = value.data else {
                    return try Formatter.debugTuple(field, Str("None"), [DynDebug { (unit: Formatter) throws(Panic) in try unit.pad(Str("()")) }])
                }
                return try Formatter.debugTuple(
                    field, Str("Some"),
                    [DynDebug { (inner: Formatter) throws(Panic) in try DynAny.Debug.fmt(data.value, inner) }])
            }
            return try Formatter.debugStruct(
                formatter, Str("ContextBuilder"),
                [
                    (
                        Str("waker"),
                        DynDebug { (field: Formatter) throws(Panic) in try Waker.Debug.fmt(value.waker, field) }
                    ),
                    (
                        Str("local_waker"),
                        DynDebug { (field: Formatter) throws(Panic) in
                            try Waker.LocalDebug.fmt(value.localWaker, field)
                        }
                    ),
                    (Str("ext"), ext),
                    (Str("_marker"), marker("PhantomData<fn(&()) -> &()>")),
                    (Str("_marker2"), marker("PhantomData<*mut ()>")),
                ])
        }

        /// A `PhantomData`, which writes `written`: its name and the name of the type it marks.
        private static func marker(_ written: StaticString) -> DynDebug {
            DynDebug { (field: Formatter) throws(Panic) in try field.writeStr(Str(written)) }
        }
    }
}
