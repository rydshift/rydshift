// `std::task::Waker` and `std::task::Context`: what tells whoever polls a task to poll it again,
// and what a poll is handed of it.

import Synchronization

/// `std::task::Waker`, which any thread may hold and wake, as Rust's is `Send` and `Sync`. One made
/// by `Waker::noop`, or by a program that drives its futures itself, does nothing.
public final class Waker: @unchecked Sendable {
    var wakeup: (@Sendable () -> Void)?
    /// What stands for the waker's data, which its clones share.
    var data: WakerData
    var vtable: WakerVtable
    /// The closure a program's waker calls, which its clones share.
    var called: CalledByWakers?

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

    /// `waker_fn`: a waker that calls `wakeup`, which `dropping` drops with the last of its clones.
    public convenience init(
        calling wakeup: @escaping () throws(Panic) -> Void,
        dropping: ((() throws(Panic) -> Void) throws(Panic) -> Void)? = nil
    ) {
        self.init(nil, data: WakerData(), vtable: .waking)
        called = CalledByWakers(wakeup, dropping: dropping)
    }

    /// `wake_by_ref`.
    public func wake() throws(Panic) {
        if let called {
            try called.wakeup()
        } else {
            wakeup?()
        }
    }

    /// `wake`, which takes the waker: it is dropped once it has woken its task, or panicked.
    public func wakeOwned() throws(Panic) {
        do {
            try wake()
        } catch {
            throw Panics.unwound(error) { () throws(Panic) in try self.drop() }
        }
        try drop()
    }

    /// Drops the waker, and what it calls where no other shares it.
    public func drop() throws(Panic) {
        try called?.release()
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
        Swift.swap(&called, &other.called)
    }

    /// A clone shares the waker's data, as Rust's does. The no-op waker's clone function returns
    /// a waker whose vtable is the library's own promoted constant, another allocation than the
    /// one `Waker::noop` gives a program built as cargo builds it.
    public enum Clone: CloneWitness {
        public typealias Value = Waker

        public static func clone(_ value: Waker, at location: Location) throws(Panic) -> Waker {
            guard let called = value.called else {
                return Waker(
                    value.wakeup, data: value.data, vtable: value.wakeup == nil ? .noopClone : value.vtable)
            }
            called.retain()
            let clone = Waker(nil, data: value.data, vtable: value.vtable)
            clone.called = called
            return clone
        }
    }

    /// Rust's `Debug`, the addresses of its data and its vtable: no data for a waker that does
    /// nothing.
    public enum Debug: DebugWitness {
        public typealias Value = Waker

        public static func fmt(_ value: Waker, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let data: Swift.UInt =
                value.wakeup == nil && value.called == nil ? 0 : address(value.data)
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

/// The closure the wakers of a program share, which the last of them drops. Rust's is `Send` and
/// `Sync`, so any thread may call it.
final class CalledByWakers: @unchecked Sendable {
    let wakeup: () throws(Panic) -> Void
    private let dropping: ((() throws(Panic) -> Void) throws(Panic) -> Void)?
    private let count = Atomic<Swift.UInt>(1)

    init(
        _ wakeup: @escaping () throws(Panic) -> Void,
        dropping: ((() throws(Panic) -> Void) throws(Panic) -> Void)?
    ) {
        self.wakeup = wakeup
        self.dropping = dropping
    }

    func retain() {
        count.wrappingAdd(1, ordering: .relaxed)
    }

    func release() throws(Panic) {
        if count.wrappingSubtract(1, ordering: .acquiringAndReleasing).newValue == 0 {
            try dropping?(wakeup)
        }
    }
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
