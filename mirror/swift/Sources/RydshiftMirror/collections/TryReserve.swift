/// `collections::TryReserveError`, and each collection's `try_reserve`: room as `reserve` makes
/// it, or the error where it cannot be laid out. Every request the runtime can lay out is granted,
/// as an allocation that succeeds, so the only kind it reports is a capacity overflow.

/// `TryReserveError`.
public struct TryReserveError: Sendable, Equatable {
    /// The `Ok` or the capacity overflow a reservation that `fits` or not gives.
    static func reservation(_ fits: Swift.Bool) -> RustResult<(), TryReserveError> {
        fits ? .ok(()) : .err(TryReserveError())
    }

    public enum Display: DisplayWitness {
        public typealias Value = TryReserveError

        public static func fmt(_ value: TryReserveError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(
                Str("memory allocation failed because the computed capacity exceeded the collection's maximum"))
        }
    }

    /// The derived `Debug`: `TryReserveError { kind: CapacityOverflow }`.
    public enum Debug: DebugWitness {
        public typealias Value = TryReserveError

        public static func fmt(_ value: TryReserveError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try Formatter.debugStruct(
                formatter, Str("TryReserveError"),
                [
                    (
                        Str("kind"),
                        DynDebug { (formatter: Formatter) throws(Panic) in
                            try formatter.writeStr(Str("CapacityOverflow"))
                        }
                    )
                ])
        }
    }

    public typealias Clone = Copied<TryReserveError>
    public typealias PartialEq = Primitive<TryReserveError>
}

extension VecGrowth {
    /// `RawVec::try_reserve` and `try_reserve_exact`: the cap grown as `reserve` grows it, `cap`
    /// as it was where nothing needs to grow, or nil where the room cannot be laid out.
    func tried(_ cap: Cap, _ len: Swift.UInt, _ additional: Swift.UInt, exactly: Swift.Bool) -> Cap? {
        guard needsToGrow(cap, len, additional), let element, let held = cap else { return .some(cap) }
        let (required, overflow) = len.addingReportingOverflow(additional)
        if element.isZeroSized || overflow { return nil }
        let grown =
            exactly
            ? required
            : Swift.max(Swift.max(held.multipliedReportingOverflow(by: 2).partialValue, required), VecGrowth.minimumNonZero(element))
        return VecGrowth.overflows(grown, element) ? nil : .some(grown)
    }
}

extension Vec {
    public func tryReserve(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        tried(additional, exactly: false)
    }

    public func tryReserveExact(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        tried(additional, exactly: true)
    }

    func tried(_ additional: Swift.UInt, exactly: Swift.Bool) -> RustResult<(), TryReserveError> {
        guard let grown = growth.tried(cap, len, additional, exactly: exactly) else {
            return TryReserveError.reservation(false)
        }
        cap = grown
        return TryReserveError.reservation(true)
    }
}

extension RustString {
    /// `String::try_reserve` and `try_reserve_exact`: its bytes' room, as a vector of bytes'.
    public func tryReserve(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        tried(additional, exactly: false)
    }

    public func tryReserveExact(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        tried(additional, exactly: true)
    }

    func tried(_ additional: Swift.UInt, exactly: Swift.Bool) -> RustResult<(), TryReserveError> {
        guard let grown = VecGrowth.bytes.tried(cap, len, additional, exactly: exactly) else {
            return TryReserveError.reservation(false)
        }
        cap = grown
        return TryReserveError.reservation(true)
    }
}

extension BinaryHeap {
    public func tryReserve(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        data.tryReserve(additional)
    }

    public func tryReserveExact(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        data.tryReserveExact(additional)
    }
}

extension VecDeque {
    /// `VecDeque::try_reserve` and `try_reserve_exact`: its length and what is asked for must
    /// fit a `usize`, then room as a vector's.
    public func tryReserve(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        tried(additional, exactly: false)
    }

    public func tryReserveExact(_ additional: Swift.UInt) -> RustResult<(), TryReserveError> {
        tried(additional, exactly: true)
    }

    func tried(_ additional: Swift.UInt, exactly: Swift.Bool) -> RustResult<(), TryReserveError> {
        let (wanted, overflow) = len.addingReportingOverflow(additional)
        if overflow { return TryReserveError.reservation(false) }
        guard !zeroSized, wanted > Swift.UInt(ring.count) else { return TryReserveError.reservation(true) }
        guard let grown = growth.tried(cap, len, additional, exactly: exactly) else {
            return TryReserveError.reservation(false)
        }
        let oldCapacity = ring.count
        cap = grown
        capacityIncreased(from: oldCapacity, needed: count + Swift.Int(clamping: additional))
        return TryReserveError.reservation(true)
    }
}

extension HashMap {
    /// `try_reserve`: room as `reserve` makes it, or a `TryReserveError` and the map as it was.
    public func tryReserve(_ additional: Swift.UInt, _ drops: EntryDrops<MapKey, Payload> = .none) throws(Panic)
        -> RustResult<(), TryReserveError>
    {
        TryReserveError.reservation(try table.tryReserve(additional, rehash, entryDrop(drops)))
    }
}

extension HashSet {
    public func tryReserve(_ additional: Swift.UInt, _ drops: EntryDrops<Held, ()> = .none) throws(Panic)
        -> RustResult<(), TryReserveError>
    {
        try map.tryReserve(additional, drops)
    }
}
