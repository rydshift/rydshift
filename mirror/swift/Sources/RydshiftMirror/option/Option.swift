/// The standard library's impls for `Option<T>`, which Swift holds as `T?`.
public enum Option<T> {
    /// `None`, or `Some` and its payload's `Debug`, as a tuple struct.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == T {
        public typealias Value = T?

        public static func fmt(_ value: T?, _ formatter: Formatter) throws(Panic) -> FmtResult {
            guard let payload = value else { return try formatter.written("None") }
            return try Formatter.debugTuple(
                formatter, Str("Some"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Element.fmt(payload, inner) }])
        }
    }

    public enum Clone<Element: CloneWitness>: CloneWitness where Element.Value == T {
        public typealias Value = T?

        public static func clone(_ value: T?, at location: Location) throws(Panic) -> T? {
            guard let payload = value else { return nil }
            return try Element.clone(
                payload, at: StdLocations.current.library.optionCloneValue)
        }
    }

    /// `None`.
    public enum Default: DefaultWitness {
        public typealias Value = T?

        public static func `default`() throws(Panic) -> T? { nil }
    }

    public enum Copy<Element: CopyWitness>: CopyWitness where Element.Value == T {
        public typealias Value = T?

        public static func copy(_ value: T?) -> T? {
            guard let held = value else { return nil }
            return Element.copy(held)
        }
    }

    /// Equal where both are `None`, or both `Some` of equal payloads.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == T {
        public typealias Value = T?
        public typealias Other = Element.Other?

        public static func eq(_ value: T?, _ other: Element.Other?, at location: Location) throws(Panic) -> Swift.Bool {
            switch (value, other) {
            case (let left?, let right?):
                return try Element.eq(
                    left, right, at: StdLocations.current.library.optionEqValue)
            case (nil, nil): return true
            case (_?, nil), (nil, _?): return false
            }
        }
    }

    /// `None` before every `Some`, which compare by their payloads.
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == T {
        public typealias Value = T?
        public typealias Other = Element.Other?

        public static func partialCmp(_ value: T?, _ other: Element.Other?, at location: Location) throws(Panic)
            -> Ordering?
        {
            switch (value, other) {
            case (let left?, let right?):
                return try Element.partialCmp(
                    left, right, at: StdLocations.current.library.optionPartialCmpValue)
            case (_?, nil): return .Greater
            case (nil, _?): return .Less
            case (nil, nil): return .Equal
            }
        }
    }

    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == T {
        public typealias Value = T?
        public typealias Comparing = Option<T>.PartialOrd<Element.Comparing>

        public static func cmp(_ value: T?, _ other: T?) throws(Panic) -> Ordering {
            switch (value, other) {
            case (let left?, let right?): return try Element.cmp(left, right)
            case (_?, nil): return .Greater
            case (nil, _?): return .Less
            case (nil, nil): return .Equal
            }
        }
    }
}
