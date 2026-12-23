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

/// `Deref` for an asserted callable. Its typed-throwing function stays inside `Owning`, while
/// this witness is generic only at the callable's arguments and result.
public final class AssertUnwindSafeFunctionDeref<each Argument, Output>: DerefWitness {
    public typealias Value = Owning<repeat each Argument, Output>
    public typealias Target = Value

    public static func deref(_ value: Value) throws(Panic) -> Target { value }
}

/// `DerefMut` for an asserted callable, lending the place that holds its `Owning`.
public final class AssertUnwindSafeFunctionDerefMut<each Argument, Output>: DerefMutWitness {
    public typealias Value = Owning<repeat each Argument, Output>
    public typealias Lent = MutRef<Value>
    public typealias Bound0 = AssertUnwindSafeFunctionDeref<repeat each Argument, Output>

    public static func derefMut(_ value: MutRef<Value>) throws(Panic) -> Lent { value }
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
            AssertUnwindSafe.lent(value).placed(at: value.placeAddress)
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
