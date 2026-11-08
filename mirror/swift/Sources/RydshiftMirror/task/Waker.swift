// `std::task::Waker` and `std::task::Context`: what tells whoever polls a task to poll it again,
// and what a poll is handed of it.

/// `std::task::Waker`, which any thread may hold and wake, as Rust's is `Send` and `Sync`. One made
/// by `Waker::noop`, or by a program that drives its futures itself, does nothing.
public final class Waker: @unchecked Sendable {
    var wakeup: (@Sendable () -> Void)?
    /// What stands for the waker's data, which its clones share.
    var data: WakerData
    var vtable: WakerVtable

    public convenience init(_ wakeup: (@Sendable () -> Void)?) {
        self.init(wakeup, data: WakerData(), vtable: wakeup == nil ? .noop : .waking)
    }

    init(_ wakeup: (@Sendable () -> Void)?, data: WakerData, vtable: WakerVtable) {
        self.wakeup = wakeup
        self.data = data
        self.vtable = vtable
    }

    /// `Waker::noop`.
    public static let noop = Waker(nil)

    /// `wake` and `wake_by_ref`.
    public func wake() {
        wakeup?()
    }

    public func replace(with other: Waker) -> Waker {
        swap(with: other)
        return other
    }

    public func swap(with other: Waker) {
        if self === other { return }
        Swift.swap(&wakeup, &other.wakeup)
        Swift.swap(&data, &other.data)
        Swift.swap(&vtable, &other.vtable)
    }

    /// A clone shares the waker's data, as Rust's does. The no-op waker's clone function returns
    /// a waker whose vtable is the library's own promoted constant, another allocation than the
    /// one `Waker::noop` gives a program built as cargo builds it.
    public enum Clone: CloneWitness {
        public typealias Value = Waker

        public static func clone(_ value: Waker, at location: Location) throws(Panic) -> Waker {
            Waker(value.wakeup, data: value.data, vtable: value.wakeup == nil ? .noopClone : value.vtable)
        }
    }

    /// Rust's `Debug`, the addresses of its data and its vtable: no data for a waker that does
    /// nothing.
    public enum Debug: DebugWitness {
        public typealias Value = Waker

        public static func fmt(_ value: Waker, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let data: Swift.UInt = value.wakeup == nil ? 0 : address(value.data)
            let vtable = address(value.vtable)
            return try Formatter.debugStruct(
                formatter, Str("Waker"),
                [
                    (Str("data"), DynDebug { (field: Formatter) throws(Panic) in try field.pointer(data) }),
                    (
                        Str("vtable"),
                        DynDebug { (field: Formatter) throws(Panic) in try field.pointer(vtable) }
                    ),
                ])
        }
    }
}

/// The address of `object`.
private func address(_ object: AnyObject) -> Swift.UInt {
    Swift.UInt(bitPattern: Unmanaged.passUnretained(object).toOpaque())
}

/// What stands for a kind of waker's vtable, whose address is the vtable's.
final class WakerVtable: Sendable {
    static let noop = WakerVtable()
    static let noopClone = WakerVtable()
    static let waking = WakerVtable()
}

/// What stands for a waker's data, whose address is the data's.
final class WakerData: Sendable {}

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
