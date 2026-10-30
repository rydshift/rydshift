#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// A point of a clock as Rust's Unix `Timespec` holds it: seconds, which may be negative, and the
/// nanoseconds of the second.
struct Timespec: Comparable, Sendable {
    let seconds: Int64
    let nanos: UInt32

    static func < (lhs: Timespec, rhs: Timespec) -> Swift.Bool {
        (lhs.seconds, lhs.nanos) < (rhs.seconds, rhs.nanos)
    }

    /// The time `clock` reads, which Rust's `unwrap` holds to succeed.
    static func now(_ clock: clockid_t) throws(Panic) -> Timespec {
        var read = timespec()
        if clock_gettime(clock, &read) != 0 {
            try Panics.raise("called `Result::unwrap()` on an `Err` value: the clock \(clock) cannot be read (errno \(errno))")
        }
        return Timespec(seconds: Int64(read.tv_sec), nanos: UInt32(read.tv_nsec))
    }

    /// `self - other`, as a duration when `self` is not earlier, and otherwise as the duration
    /// it is earlier by.
    func since(_ other: Timespec) -> RustResult<RustDuration, RustDuration> {
        guard self >= other else {
            switch other.since(self) {
            case .ok(let duration): return .err(duration)
            case .err(let duration): return .ok(duration)
            }
        }
        if nanos >= other.nanos {
            return .ok(
                RustDuration(
                    secs: UInt64(bitPattern: seconds &- other.seconds), nanos: nanos - other.nanos))
        }
        return .ok(
            RustDuration(
                secs: UInt64(bitPattern: (seconds - 1) &- other.seconds),
                nanos: nanos + RustDuration.nanosPerSecond - other.nanos))
    }

    func adding(_ duration: RustDuration) -> Timespec? {
        // `i64::checked_add_unsigned`.
        let sum = Int128(seconds) + Int128(duration.secs)
        guard sum <= Int128(Int64.max) else { return nil }
        var secs = Int64(sum)
        var nsec = duration.nanos + nanos
        if nsec >= RustDuration.nanosPerSecond {
            nsec -= RustDuration.nanosPerSecond
            let (carried, overflow) = secs.addingReportingOverflow(1)
            if overflow { return nil }
            secs = carried
        }
        return Timespec(seconds: secs, nanos: nsec)
    }

    func subtracting(_ duration: RustDuration) -> Timespec? {
        guard let moved = Self.checkedSubUnsigned(seconds, duration.secs) else { return nil }
        var secs = moved
        var nsec = Int32(nanos) - Int32(duration.nanos)
        if nsec < 0 {
            nsec += Int32(RustDuration.nanosPerSecond)
            let (borrowed, overflow) = secs.subtractingReportingOverflow(1)
            if overflow { return nil }
            secs = borrowed
        }
        return Timespec(seconds: secs, nanos: UInt32(nsec))
    }

    /// `i64::checked_sub_unsigned`.
    static func checkedSubUnsigned(_ value: Int64, _ amount: UInt64) -> Int64? {
        let result = Int128(value) - Int128(amount)
        return result < Int128(Int64.min) ? nil : Int64(result)
    }

    /// A struct of its fields, as the platform's `Instant` and `SystemTime` write theirs.
    func debug(_ formatter: Formatter, _ name: StaticString) throws(Panic) -> FmtResult {
        let (seconds, nanos) = (self.seconds, self.nanos)
        return try Formatter.debugStruct(
            formatter, Str(name),
            [
                (Str("tv_sec"), DynDebug { (formatter: Formatter) throws(Panic) in try Integer<Int64>.Debug.fmt(seconds, formatter) }),
                (Str("tv_nsec"), DynDebug { (formatter: Formatter) throws(Panic) in try Integer<UInt32>.Debug.fmt(nanos, formatter) }),
            ])
    }

    /// As its derive writes it: the seconds, then the nanoseconds.
    func hash<State, Hashing: HasherWitness>(_ state: MutRef<State>, _ hashing: Hashing.Type)
        throws(Panic) where Hashing.Value == State
    {
        try Hashing.writeI64(state, seconds)
        try Hashing.writeU32(state, nanos)
    }
}
