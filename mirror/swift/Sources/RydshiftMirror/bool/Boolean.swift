/// `bool`.
public enum Boolean {
    public enum Display: DisplayWitness, DebugWitness {
        public typealias Value = Swift.Bool

        /// Rust's: `true` or `false` made a string.
        public static func _toString(_ value: Swift.Bool) throws(Panic) -> RustString {
            RustString(Str(value ? "true" : "false"))
        }

        public static func fmt(_ value: Swift.Bool, _ formatter: Formatter) throws(Panic)
            -> FmtResult
        {
            try formatter.pad(Array((value ? "true" : "false").utf8))
        }
    }

    public typealias Debug = Display

    /// `false` before `true`, each comparison the primitive's own; its `min` and `max` are the
    /// defaults', which choose the same values.
    public enum Ord: PartialOrdWitness, OrdWitness {
        public typealias Value = Swift.Bool
        public typealias Other = Swift.Bool
        public typealias Comparing = Ord

        static func rank(_ value: Swift.Bool) -> UInt8 { value ? 1 : 0 }

        public static func partialCmp(_ value: Swift.Bool, _ other: Swift.Bool, at location: Location) throws(Panic) -> Ordering? {
            Ordering.of(rank(value), rank(other))
        }

        public static func cmp(_ value: Swift.Bool, _ other: Swift.Bool) throws(Panic) -> Ordering {
            Ordering.of(rank(value), rank(other))
        }

        public static func lt(_ value: Swift.Bool, _ other: Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
            rank(value) < rank(other)
        }

        public static func le(_ value: Swift.Bool, _ other: Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
            rank(value) <= rank(other)
        }

        public static func gt(_ value: Swift.Bool, _ other: Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
            rank(value) > rank(other)
        }

        /// `bool`'s own `clamp`: `self.max(min).min(max)`, its bounds asserted where the
        /// library asserts them.
        public static func clamp(
            _ value: Swift.Bool, _ low: Swift.Bool, _ high: Swift.Bool, at location: Location
        ) throws(Panic) -> Swift.Bool {
            if rank(low) > rank(high) {
                try Panics.raise(
                    "assertion failed: min <= max", at: StdLocations.current.library.boolClamp)
            }
            return (value || low) && high
        }

        public static func ge(_ value: Swift.Bool, _ other: Swift.Bool, at location: Location) throws(Panic) -> Swift.Bool {
            rank(value) >= rank(other)
        }

        public static func chainingLess(_ value: Swift.Bool, _ other: Swift.Bool) throws(Panic) -> Swift.Bool? {
            value == other ? nil : rank(value) < rank(other)
        }

        public static func chainingGreater(_ value: Swift.Bool, _ other: Swift.Bool) throws(Panic) -> Swift.Bool? {
            value == other ? nil : rank(value) > rank(other)
        }
    }

    public typealias PartialOrd = Ord

    public enum Default: DefaultWitness {
        public typealias Value = Swift.Bool

        public static func `default`() throws(Panic) -> Swift.Bool { false }
    }
}

/// `()`.
public enum Unit {
    public enum Debug: DebugWitness {
        public typealias Value = ()

        public static func fmt(_ value: (), _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.pad(Array("()".utf8))
        }
    }

    public enum Default: DefaultWitness {
        public typealias Value = ()

        public static func `default`() throws(Panic) {}
    }

    /// Every unit is equal to every other.
    public enum PartialEq: PartialEqWitness {
        public typealias Value = ()
        public typealias Other = ()

        public static func eq(_ value: (), _ other: (), at location: Location) throws(Panic) -> Swift.Bool { true }
    }

    /// Rust's `Ord` of `()`: every unit is equal to every other.
    public enum Ord: PartialOrdWitness, OrdWitness {
        public typealias Value = ()
        public typealias Other = ()
        public typealias Comparing = Ord

        public static func partialCmp(_ value: (), _ other: (), at location: Location) throws(Panic) -> Ordering? { .Equal }
        public static func cmp(_ value: (), _ other: ()) throws(Panic) -> Ordering { .Equal }
        public static func lt(_ value: (), _ other: (), at location: Location) throws(Panic) -> Swift.Bool { false }
        public static func le(_ value: (), _ other: (), at location: Location) throws(Panic) -> Swift.Bool { true }
        public static func gt(_ value: (), _ other: (), at location: Location) throws(Panic) -> Swift.Bool { false }
        public static func ge(_ value: (), _ other: (), at location: Location) throws(Panic) -> Swift.Bool { true }
        public static func chainingLess(_ value: (), _ other: ()) throws(Panic) -> Swift.Bool? { nil }
        public static func chainingGreater(_ value: (), _ other: ()) throws(Panic) -> Swift.Bool? { nil }
    }

    public typealias PartialOrd = Ord
}
