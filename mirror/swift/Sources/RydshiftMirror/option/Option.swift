/// The standard library's impls for `Option<T>`, which Swift holds as `T?`.
public enum Option<Subject> {
    /// `None`, or `Some` and its payload's `Debug`, as a tuple struct.
    public enum Debug<Element: DebugWitness>: DebugWitness where Element.Value == Subject {
        public typealias Value = Subject?

        public static func fmt(_ value: Subject?, _ formatter: Formatter) throws(Panic) -> FmtResult {
            guard let payload = value else { return try formatter.written("None") }
            return try Formatter.debugTuple(
                formatter, Str("Some"),
                [DynDebug { (inner: Formatter) throws(Panic) in try Element.fmt(payload, inner) }])
        }
    }

    /// Its `clone_from` Rust's: one payload cloned from the other's, or the clone written over the
    /// place and what it held dropped.
    public enum Clone<Element: CloneWitness>: ClonesFromDropping where Element.Value == Subject {
        public typealias Value = Subject?

        public static func clone(_ value: Subject?, at location: Location) throws(Panic) -> Subject? {
            guard let payload = value else { return nil }
            return try Element.clone(
                payload, at: StdLocations.current.library.optionCloneValue)
        }

        public static func cloneFrom(_ value: inout Subject?, _ source: Subject?, at location: Location) throws(Panic) {
            try cloneFrom(&value, source, dropping: nil, at: location)
        }

        public static func cloneFrom(
            _ value: inout Subject?, _ source: Subject?, dropping: ((Subject?) throws(Panic) -> Void)?,
            at location: Location
        ) throws(Panic) {
            if var payload = value, let from = source {
                defer { value = payload }
                try Element.cloneFrom(&payload, from, at: StdLocations.current.library.optionCloneFromValue)
                return
            }
            let made = try clone(source, at: location)
            let replaced = value
            value = made
            try dropping?(replaced)
        }
    }

    /// `None`.
    public enum Default: DefaultWitness {
        public typealias Value = Subject?

        public static func `default`() throws(Panic) -> Subject? { nil }
    }

    public enum Copy<Element: CopyWitness>: CopyWitness where Element.Value == Subject {
        public typealias Value = Subject?

        public static func copy(_ value: Subject?) -> Subject? {
            guard let held = value else { return nil }
            return Element.copy(held)
        }
    }

    /// Equal where both are `None`, or both `Some` of equal payloads.
    public enum PartialEq<Element: PartialEqWitness>: PartialEqWitness where Element.Value == Subject {
        public typealias Value = Subject?
        public typealias Other = Element.Other?

        public static func eq(_ value: Subject?, _ other: Element.Other?, at location: Location) throws(Panic) -> Swift.Bool {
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
    public enum PartialOrd<Element: PartialOrdWitness>: PartialOrdWitness where Element.Value == Subject {
        public typealias Value = Subject?
        public typealias Other = Element.Other?

        public static func partialCmp(_ value: Subject?, _ other: Element.Other?, at location: Location) throws(Panic)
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

    public enum Ord<Element: OrdWitness>: OrdWitness where Element.Value == Subject {
        public typealias Value = Subject?
        public typealias Comparing = Option<Subject>.PartialOrd<Element.Comparing>

        public static func cmp(_ value: Subject?, _ other: Subject?) throws(Panic) -> Ordering {
            switch (value, other) {
            case (let left?, let right?): return try Element.cmp(left, right)
            case (_?, nil): return .Greater
            case (nil, _?): return .Less
            case (nil, nil): return .Equal
            }
        }
    }
}
