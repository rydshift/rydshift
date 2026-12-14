// `std::task::RawWaker` and its `RawWakerVTable`: what a waker is made of.

import Synchronization

/// `std::task::RawWakerVTable`: what a kind of waker does with its data, each a function pointer.
/// Its functions may be called on any thread, as a `Waker` is `Send` and `Sync`.
public final class RawWakerVTable: @unchecked Sendable {
    public typealias Cloning = (AnyObject?) throws(Panic) -> RawWaker
    public typealias Waking = (AnyObject?) throws(Panic) -> Void

    let clone: FnPointer<Cloning>
    let wake: FnPointer<Waking>
    let wakeByRef: FnPointer<Waking>
    let drop: FnPointer<Waking>
    /// What tables that stand for one of Rust's share: the address a table is known by is its own.
    private let standing: AnyObject?

    /// `RawWakerVTable::new` in a static, whose table is an object of its own.
    public init(
        _ clone: FnPointer<Cloning>, _ wake: FnPointer<Waking>, _ wakeByRef: FnPointer<Waking>,
        _ drop: FnPointer<Waking>
    ) {
        self.clone = clone
        self.wake = wake
        self.wakeByRef = wakeByRef
        self.drop = drop
        standing = nil
    }

    /// A table of the runtime's own, which stands for the table of Rust's `kind` names.
    init(
        kind: Kind, clone: @escaping Cloning, wake: @escaping Waking, wakeByRef: @escaping Waking,
        drop: @escaping Waking
    ) {
        let address = kind.address
        self.clone = FnPointer(address &+ 1, clone)
        self.wake = FnPointer(address &+ 2, wake)
        self.wakeByRef = FnPointer(address &+ 3, wakeByRef)
        self.drop = FnPointer(address &+ 4, drop)
        standing = kind
    }

    /// The table's address.
    var address: Swift.UInt { RawPointers.objectAddress(standing ?? self) }

    /// The addresses of the functions a table of a constant is found by.
    private struct Functions: Hashable {
        let clone: Swift.UInt
        let wake: Swift.UInt
        let wakeByRef: Swift.UInt
        let drop: Swift.UInt
    }

    private static let constants = Synchronization.Mutex<[Functions: RawWakerVTable]>([:])

    /// `RawWakerVTable::new` anywhere but in a static: `&'static RawWakerVTable::new(…)` borrows
    /// a constant, which is the same one each time it is evaluated.
    public static func promoted(
        _ clone: FnPointer<Cloning>, _ wake: FnPointer<Waking>, _ wakeByRef: FnPointer<Waking>,
        _ drop: FnPointer<Waking>
    ) -> RawWakerVTable {
        let functions = Functions(
            clone: clone.address, wake: wake.address, wakeByRef: wakeByRef.address, drop: drop.address)
        let made = RawWakerVTable(clone, wake, wakeByRef, drop)
        return constants.withLock { (known: inout [Functions: RawWakerVTable]) in
            if let table = known[functions] { return table }
            known[functions] = made
            return made
        }
    }

    /// A table of Rust's own that tables of the runtime's stand for, whose address is its own.
    final class Kind: Sendable {
        static let noop = Kind()
        static let noopClone = Kind()
        static let calling = Kind()
        static let closure = Kind()
        static let closureClone = Kind()
        static let shared = Kind()
        static let sharedClone = Kind()

        var address: Swift.UInt { RawPointers.objectAddress(self) }
    }

    public typealias Clone = Copied<RawWakerVTable>
    public typealias Copy = Copied<RawWakerVTable>

    /// The derived impl, which compares each function by its address.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = RawWakerVTable
        public typealias Other = RawWakerVTable

        public static func eq(
            _ value: RawWakerVTable, _ other: RawWakerVTable, at location: Location
        ) throws(Panic) -> Swift.Bool {
            value.clone.address == other.clone.address && value.wake.address == other.wake.address
                && value.wakeByRef.address == other.wakeByRef.address
                && value.drop.address == other.drop.address
        }
    }

    /// The derived impl, which writes the address of each function.
    public enum Debug: DebugWitness {
        public typealias Value = RawWakerVTable

        public static func fmt(_ value: RawWakerVTable, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("RawWakerVTable"),
                [
                    (Str("clone"), addressed(value.clone.address)),
                    (Str("wake"), addressed(value.wake.address)),
                    (Str("wake_by_ref"), addressed(value.wakeByRef.address)),
                    (Str("drop"), addressed(value.drop.address)),
                ])
        }
    }
}

/// The `Debug` of a pointer at `address`.
func addressed(_ address: Swift.UInt) -> DynDebug {
    DynDebug { (field: Formatter) throws(Panic) in try field.pointer(address) }
}

/// `std::task::RawWaker`: what a waker is made of, its data and what is done with it. An object,
/// so a `&mut` of one is the object.
public final class RawWaker {
    var data: AnyObject?
    var vtable: RawWakerVTable

    /// `RawWaker::new`.
    public init(_ data: AnyObject?, _ vtable: RawWakerVTable) {
        self.data = data
        self.vtable = vtable
    }

    /// `mem::replace` of the raw waker a `&mut` is, and an assignment through one.
    public func replace(with other: RawWaker) -> RawWaker {
        let old = RawWaker(data, vtable)
        data = other.data
        vtable = other.vtable
        return old
    }

    /// `mem::swap` of two raw wakers.
    public func swap(with other: RawWaker) {
        if self === other { return }
        Swift.swap(&data, &other.data)
        Swift.swap(&vtable, &other.vtable)
    }

    /// The derived impl: the data by its address, and the tables by what they hold.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = RawWaker
        public typealias Other = RawWaker

        public static func eq(
            _ value: RawWaker, _ other: RawWaker, at location: Location
        ) throws(Panic) -> Swift.Bool {
            guard RawPointers.Erased.address(value.data) == RawPointers.Erased.address(other.data) else {
                return false
            }
            return try RawWakerVTable.PartialEq.eq(value.vtable, other.vtable, at: location)
        }
    }

    /// The derived impl.
    public enum Debug: DebugWitness {
        public typealias Value = RawWaker

        public static func fmt(_ value: RawWaker, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let vtable = value.vtable
            return try Formatter.debugStruct(
                formatter, Str("RawWaker"),
                [
                    (Str("data"), addressed(RawPointers.Erased.address(value.data))),
                    (
                        Str("vtable"),
                        DynDebug { (field: Formatter) throws(Panic) in
                            try RawWakerVTable.Debug.fmt(vtable, field)
                        }
                    ),
                ])
        }
    }
}
