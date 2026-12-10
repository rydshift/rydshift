#if canImport(Darwin)
    import Darwin
#elseif canImport(Glibc)
    import Glibc
#endif

/// `std::time::Instant`: a point of the clock Rust's reads, which on Apple's platforms does not
/// advance while the system sleeps.
public struct Instant: Comparable, Sendable {
    let time: Timespec

    public static func < (lhs: Instant, rhs: Instant) -> Swift.Bool { lhs.time < rhs.time }

    #if canImport(Darwin)
        static let clock = CLOCK_UPTIME_RAW
    #else
        static let clock = CLOCK_MONOTONIC
    #endif

    public static func now() throws(Panic) -> Instant { Instant(time: try Timespec.now(clock)) }

    public func elapsed() throws(Panic) -> RustDuration { try Instant.now().durationSince(self) }

    public func checkedDurationSince(_ earlier: Instant) -> RustDuration? {
        if case .ok(let duration) = time.since(earlier.time) { return duration }
        return nil
    }

    /// `duration_since`, which saturates at zero.
    public func durationSince(_ earlier: Instant) -> RustDuration {
        checkedDurationSince(earlier) ?? .ZERO
    }

    public func saturatingDurationSince(_ earlier: Instant) -> RustDuration { durationSince(earlier) }

    public func checkedAdd(_ duration: RustDuration) -> Instant? {
        time.adding(duration).map { value in Instant(time: value) }
    }

    public func checkedSub(_ duration: RustDuration) -> Instant? {
        time.subtracting(duration).map { value in Instant(time: value) }
    }

    public typealias Clone = Copied<Instant>
    public typealias Copy = Copied<Instant>
    public typealias PartialEq = Primitive<Instant>
    public typealias PartialOrd = Ordered<Instant>
    public typealias Ord = Ordered<Instant>

    public enum Hash: HashWitness {
        public typealias Value = Instant

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Instant, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try value.time.hash(state, hashing)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = Instant

        public static func fmt(_ value: Instant, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.time.debug(formatter, "Instant")
        }
    }

    /// `Add<Duration>`.
    public enum Add: AddWitness {
        public typealias Value = Instant
        public typealias Rhs = RustDuration
        public typealias Output = Instant

        public static func add(_ value: Instant, _ duration: RustDuration, at location: Location) throws(Panic) -> Instant {
            guard let moved = value.checkedAdd(duration) else {
                try Panics.raise("overflow when adding duration to instant", at: location)
            }
            return moved
        }
    }

    /// `Sub<Duration>`.
    public enum Sub: SubWitness {
        public typealias Value = Instant
        public typealias Rhs = RustDuration
        public typealias Output = Instant

        public static func sub(_ value: Instant, _ duration: RustDuration, at location: Location) throws(Panic) -> Instant {
            guard let moved = value.checkedSub(duration) else {
                try Panics.raise("overflow when subtracting duration from instant", at: location)
            }
            return moved
        }
    }

    /// `Sub<Instant>`, which is `duration_since`.
    public enum SubInstant: SubWitness {
        public typealias Value = Instant
        public typealias Rhs = Instant
        public typealias Output = RustDuration

        public static func sub(_ value: Instant, _ earlier: Instant, at location: Location) throws(Panic) -> RustDuration {
            value.durationSince(earlier)
        }
    }

    /// Each assigns what its operator gives, as Rust's impls do.
    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
}

/// `std::time::SystemTime`: a point of the system's clock, since the Unix epoch.
public struct SystemTime: Comparable, Sendable {
    let time: Timespec

    public static func < (lhs: SystemTime, rhs: SystemTime) -> Swift.Bool { lhs.time < rhs.time }

    public static let UNIX_EPOCH = SystemTime(time: Timespec(seconds: 0, nanos: 0))

    public static func now() throws(Panic) -> SystemTime {
        SystemTime(time: try Timespec.now(CLOCK_REALTIME))
    }

    public func durationSince(_ earlier: SystemTime) -> RustResult<RustDuration, SystemTimeError> {
        switch time.since(earlier.time) {
        case .ok(let duration): .ok(duration)
        case .err(let duration): .err(SystemTimeError(difference: duration))
        }
    }

    public func elapsed() throws(Panic) -> RustResult<RustDuration, SystemTimeError> {
        try SystemTime.now().durationSince(self)
    }

    public func checkedAdd(_ duration: RustDuration) -> SystemTime? {
        time.adding(duration).map { value in SystemTime(time: value) }
    }

    public func checkedSub(_ duration: RustDuration) -> SystemTime? {
        time.subtracting(duration).map { value in SystemTime(time: value) }
    }

    public typealias Clone = Copied<SystemTime>
    public typealias Copy = Copied<SystemTime>
    public typealias PartialEq = Primitive<SystemTime>
    public typealias PartialOrd = Ordered<SystemTime>
    public typealias Ord = Ordered<SystemTime>

    public enum Hash: HashWitness {
        public typealias Value = SystemTime

        public static func hash<State, Hashing: HasherWitness>(
            _ value: SystemTime, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try value.time.hash(state, hashing)
        }
    }

    public enum Debug: DebugWitness {
        public typealias Value = SystemTime

        public static func fmt(_ value: SystemTime, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try value.time.debug(formatter, "SystemTime")
        }
    }

    /// `Add<Duration>`.
    public enum Add: AddWitness {
        public typealias Value = SystemTime
        public typealias Rhs = RustDuration
        public typealias Output = SystemTime

        public static func add(_ value: SystemTime, _ duration: RustDuration, at location: Location) throws(Panic) -> SystemTime {
            guard let moved = value.checkedAdd(duration) else {
                try Panics.raise("overflow when adding duration to `SystemTime`", at: location)
            }
            return moved
        }
    }

    /// `Sub<Duration>`.
    public enum Sub: SubWitness {
        public typealias Value = SystemTime
        public typealias Rhs = RustDuration
        public typealias Output = SystemTime

        public static func sub(_ value: SystemTime, _ duration: RustDuration, at location: Location) throws(Panic) -> SystemTime {
            guard let moved = value.checkedSub(duration) else {
                try Panics.raise("overflow when subtracting duration from `SystemTime`", at: location)
            }
            return moved
        }
    }

    /// Each assigns what its operator gives, as Rust's impls do.
    public typealias AddAssign = AddAssigning<Add>
    public typealias SubAssign = SubAssigning<Sub>
}

/// `std::time::SystemTimeError`: how much later the second time was.
public struct SystemTimeError {
    let difference: RustDuration

    public func duration() -> RustDuration { difference }

    public enum Display: DisplayWitness {
        public typealias Value = SystemTimeError

        public static func fmt(_ value: SystemTimeError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str("second time provided was later than self"))
        }
    }

    /// As its derive writes it: a tuple struct of the duration.
    public enum Debug: DebugWitness {
        public typealias Value = SystemTimeError

        public static func fmt(_ value: SystemTimeError, _ formatter: Formatter) throws(Panic) -> FmtResult {
            let difference = value.difference
            return try Formatter.debugTuple(
                formatter, Str("SystemTimeError"),
                [DynDebug { (formatter: Formatter) throws(Panic) in try RustDuration.Debug.fmt(difference, formatter) }])
        }
    }

    public typealias Clone = Copied<SystemTimeError>
}
