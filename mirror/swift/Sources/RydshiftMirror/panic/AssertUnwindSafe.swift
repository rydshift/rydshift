/// `panic::AssertUnwindSafe`: a value asserted to be safe across an unwind boundary.
public struct AssertUnwindSafe<HeldValue> {
    public var _0: HeldValue

    public init(_ value: HeldValue) {
        _0 = value
    }

    /// A mutable borrow of the field, preserving writes to its enclosing value.
    public static func lent(
        _ value: MutRef<AssertUnwindSafe<HeldValue>>
    ) -> MutRef<HeldValue> {
        MutRef(
            get: { value.value._0 },
            set: { written in
                var wrapper = value.value
                wrapper._0 = written
                value.value = wrapper
            })
    }
}

extension AssertUnwindSafe {
    public enum Debug<Held: DebugWitness>: DebugWitness where Held.Value == HeldValue {
        public typealias Value = AssertUnwindSafe<HeldValue>

        public static func fmt(
            _ value: AssertUnwindSafe<HeldValue>, _ formatter: Formatter
        ) throws(Panic) -> FmtResult {
            try Formatter.debugTuple(
                formatter, Str("AssertUnwindSafe"),
                [DynDebug { (inner: Formatter) throws(Panic) in
                    try Held.fmt(value._0, inner)
                }])
        }
    }

    public enum Default<Held: DefaultWitness>: DefaultWitness where Held.Value == HeldValue {
        public typealias Value = AssertUnwindSafe<HeldValue>

        public static func `default`() throws(Panic) -> AssertUnwindSafe<HeldValue> {
            AssertUnwindSafe(try Held.default())
        }
    }

    public enum Deref: DerefWitness {
        public typealias Value = AssertUnwindSafe<HeldValue>
        public typealias Target = HeldValue

        public static func deref(
            _ value: AssertUnwindSafe<HeldValue>
        ) throws(Panic) -> HeldValue { value._0 }
    }

    public enum DerefMut: DerefMutWitness {
        public typealias Value = AssertUnwindSafe<HeldValue>
        public typealias Lent = MutRef<HeldValue>
        public typealias Bound0 = Deref

        public static func derefMut(
            _ value: MutRef<AssertUnwindSafe<HeldValue>>
        ) throws(Panic) -> MutRef<HeldValue> {
            AssertUnwindSafe.lent(value)
        }
    }

    /// `DerefMut` where Swift holds the target itself as its mutable borrow.
    public enum DerefMutHeld: DerefMutWitness {
        public typealias Value = AssertUnwindSafe<HeldValue>
        public typealias Lent = HeldValue
        public typealias Bound0 = Deref

        public static func derefMut(
            _ value: MutRef<AssertUnwindSafe<HeldValue>>
        ) throws(Panic) -> HeldValue {
            value.value._0
        }
    }

    public enum Future<Held: FutureWitness>: FutureWitness where Held.Value == HeldValue {
        public typealias Value = AssertUnwindSafe<HeldValue>
        public typealias Output = Held.Output

        public static func poll(
            _ future: MutRef<AssertUnwindSafe<HeldValue>>, _ context: Context
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(AssertUnwindSafe.lent(future), context)
        }

        public static func poll(
            _ future: MutRef<AssertUnwindSafe<HeldValue>>, _ context: Context,
            at location: Location
        ) throws(Panic) -> Poll<Held.Output> {
            try Held.poll(AssertUnwindSafe.lent(future), context, at: location)
        }
    }
}
