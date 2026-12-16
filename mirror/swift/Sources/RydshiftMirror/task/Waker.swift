// `std::task::Waker`: what tells whoever polls a task to poll it again, made of a raw waker, of a
// function, or of what an `Arc` shares.

/// `std::task::Waker`, which any thread may hold and wake, as Rust's is `Send` and `Sync`. One made
/// by `Waker::noop`, or by a program that drives its futures itself, does nothing.
public final class Waker: @unchecked Sendable {
    var raw: RawWaker

    /// `Waker::from_raw`.
    public init(raw: RawWaker) {
        self.raw = raw
    }

    /// `Waker::new`.
    public convenience init(_ data: AnyObject?, _ vtable: RawWakerVTable) {
        self.init(raw: RawWaker(data, vtable))
    }

    /// A waker that calls `wakeup`, as an executor's does.
    public convenience init(_ wakeup: (@Sendable () -> Void)?) {
        guard let wakeup else {
            self.init(nil, Self.noopTable)
            return
        }
        self.init(Wakeup { () throws(Panic) in wakeup() }, Self.callingTable)
    }

    /// `Waker::from_fn_ptr`, whose data is the function.
    public convenience init(function: FnPointer<() throws(Panic) -> Void>) {
        self.init(
            RawPointers.Placement(Wakeup(function.function), address: function.address), Self.callingTable)
    }

    /// `waker_fn`: a waker that calls `wakeup`, which `dropping` drops with the last of its clones.
    public convenience init(
        calling wakeup: @escaping () throws(Panic) -> Void,
        dropping: ((@escaping () throws(Panic) -> Void) throws(Panic) -> Void)? = nil
    ) {
        self.init(CalledByWakers(wakeup, dropping: dropping), CalledByWakers.table)
    }

    /// `Waker::from(arc)`, which `Waking` wakes, and `dropping` drops what the last `Arc` held.
    public convenience init<Waking: WakeWitness>(
        shared: Rc<Waking.Value>, by waking: Waking.Type, cloned: ClonedTable,
        dropping: ((Waking.Value) throws(Panic) -> Void)? = nil
    ) {
        self.init(raw: RawWaker(shared: shared, by: waking, cloned: cloned, dropping: dropping))
    }

    /// `Waker::noop`.
    public static let noop = Waker(nil)

    private static let noopTable = RawWakerVTable(
        kind: .noop, clone: { (_: AnyObject?) throws(Panic) in RawWaker(nil, noopCloneTable) },
        wake: ignored, wakeByRef: ignored, drop: ignored)

    /// The no-op waker's clone function returns a waker whose vtable is the library's own promoted
    /// constant, another allocation than the one `Waker::noop` gives a program built as cargo
    /// builds it.
    private static let noopCloneTable: RawWakerVTable = RawWakerVTable(
        kind: .noopClone, clone: { (_: AnyObject?) throws(Panic) in RawWaker(nil, noopCloneTable) },
        wake: ignored, wakeByRef: ignored, drop: ignored)

    private static let callingTable: RawWakerVTable = RawWakerVTable(
        kind: .calling, clone: { (data: AnyObject?) throws(Panic) in RawWaker(data, callingTable) },
        wake: { (data: AnyObject?) throws(Panic) in try wakeup(data).call() },
        wakeByRef: { (data: AnyObject?) throws(Panic) in try wakeup(data).call() }, drop: ignored)

    private static func ignored(_: AnyObject?) throws(Panic) {}

    private static func wakeup(_ data: AnyObject?) -> Wakeup {
        if let wakeup = data as? Wakeup { return wakeup }
        guard let placed = data as? RawPointers.Placement, let wakeup = placed.pointer as? Wakeup else {
            fatalError("rydshift: a waker of no function")
        }
        return wakeup
    }

    /// `Waker::data`.
    public var data: AnyObject? { raw.data }

    /// `Waker::vtable`.
    public var vtable: RawWakerVTable { raw.vtable }

    /// `Waker::will_wake`: both hold the same data and the same table.
    public func willWake(_ other: Waker) -> Swift.Bool {
        raw.vtable.address == other.raw.vtable.address
            && RawPointers.Erased.address(raw.data) == RawPointers.Erased.address(other.raw.data)
    }

    /// `wake_by_ref`.
    public func wake() throws(Panic) {
        try raw.vtable.wakeByRef.function(raw.data)
    }

    /// `wake`, which takes the waker.
    public func wakeOwned() throws(Panic) {
        try raw.vtable.wake.function(raw.data)
    }

    /// Drops the waker, and what it holds where no other shares it.
    public func drop() throws(Panic) {
        try raw.vtable.drop.function(raw.data)
    }

    public func replace(with other: Waker) -> Waker {
        swap(with: other)
        return other
    }

    public func swap(with other: Waker) {
        if self === other { return }
        Swift.swap(&raw, &other.raw)
    }

    /// A clone is what the waker's own clone function makes of its data.
    public enum Clone: CloneWitness {
        public typealias Value = Waker

        public static func clone(_ value: Waker, at location: Location) throws(Panic) -> Waker {
            Waker(raw: try value.raw.vtable.clone.function(value.raw.data))
        }

        /// Rust's: a clone of `source` in its place unless it wakes the same task, and the waker
        /// it held dropped once the clone is there.
        public static func cloneFrom(_ value: inout Waker, _ source: Waker, at location: Location) throws(Panic) {
            if value.willWake(source) { return }
            let made = try clone(source, at: location)
            let replaced = value
            value = made
            try replaced.drop()
        }

        public static func cloneFrom(_ value: MutRef<Waker>, _ source: Waker, at location: Location) throws(Panic) {
            var held = value.value
            defer { value.value = held }
            try cloneFrom(&held, source, at: location)
        }
    }

    /// Rust's `Debug`, the addresses of its data and its vtable.
    public enum Debug: DebugWitness {
        public typealias Value = Waker

        public static func fmt(_ value: Waker, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.written(Str("Waker"), formatter)
        }
    }

    /// `Debug` of a `LocalWaker`, which is a waker here, as it is a waker's `RawWaker` in Rust.
    public enum LocalDebug: DebugWitness {
        public typealias Value = Waker

        public static func fmt(_ value: Waker, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.written(Str("LocalWaker"), formatter)
        }
    }

    func written(_ name: Str, _ formatter: Formatter) throws(Panic) -> FmtResult {
        try Formatter.debugStruct(
            formatter, name,
            [
                (Str("data"), addressed(RawPointers.Erased.address(raw.data))),
                (Str("vtable"), addressed(raw.vtable.address)),
            ])
    }
}

/// The function a waker that only calls one calls, which is its data.
private final class Wakeup {
    let call: () throws(Panic) -> Void

    init(_ call: @escaping () throws(Panic) -> Void) {
        self.call = call
    }
}
