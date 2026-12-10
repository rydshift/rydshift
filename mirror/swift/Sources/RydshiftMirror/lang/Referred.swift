/// What a reference Swift holds as the `T` it refers to is compared by: `T`'s impls, each handed
/// the line of the standard library's impl for the reference that calls it, as Rust's hands its
/// own to a `T` that tracks its caller. `Sites` says which reference's impl that is.
public enum Referred<Element, Sites: ReferenceSites> {
    public enum PartialEq<Held: PartialEqWitness>: PartialEqWitness where Held.Value == Element {
        public typealias Value = Element
        public typealias Other = Held.Other

        public static func eq(_ value: Element, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.eq(value, other, at: Sites.eq)
        }

        public static func ne(_ value: Element, _ other: Other) throws(Panic) -> Swift.Bool {
            try Held.ne(value, other)
        }
    }

    public enum PartialOrd<Held: PartialOrdWitness>: PartialOrdWitness where Held.Value == Element {
        public typealias Value = Element
        public typealias Other = Held.Other

        public static func partialCmp(_ value: Element, _ other: Other, at location: Location) throws(Panic) -> Ordering? {
            try Held.partialCmp(value, other, at: Sites.partialCmp)
        }

        public static func lt(_ value: Element, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.lt(value, other, at: Sites.lt)
        }

        public static func le(_ value: Element, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.le(value, other, at: Sites.le)
        }

        public static func gt(_ value: Element, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.gt(value, other, at: Sites.gt)
        }

        public static func ge(_ value: Element, _ other: Other, at location: Location) throws(Panic) -> Swift.Bool {
            try Held.ge(value, other, at: Sites.ge)
        }

        public static func chainingLess(_ value: Element, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingLess(value, other)
        }

        public static func chainingGreater(_ value: Element, _ other: Other) throws(Panic) -> Swift.Bool? {
            try Held.chainingGreater(value, other)
        }
    }

    /// `Ord`: its value's `cmp`, and Rust's `max`, `min` and `clamp` by the reference's
    /// comparisons.
    public enum Ord<Held: OrdWitness>: OrdWitness where Held.Value == Element {
        public typealias Value = Element
        public typealias Comparing = PartialOrd<Held.Comparing>

        public static func cmp(_ value: Element, _ other: Element) throws(Panic) -> Ordering {
            try Held.cmp(value, other)
        }
    }
}

/// The lines of the standard library's comparisons of a kind of reference that call what it
/// refers to.
public protocol ReferenceSites {
    static var eq: Location { get }
    static var partialCmp: Location { get }
    static var lt: Location { get }
    static var le: Location { get }
    static var gt: Location { get }
    static var ge: Location { get }
}

/// `&T`'s.
public enum SharedReference: ReferenceSites {
    public static var eq: Location { StdLocations.current.library.refEqValue }
    public static var partialCmp: Location { StdLocations.current.library.refPartialCmpValue }
    public static var lt: Location { StdLocations.current.library.refLtValue }
    public static var le: Location { StdLocations.current.library.refLeValue }
    public static var gt: Location { StdLocations.current.library.refGtValue }
    public static var ge: Location { StdLocations.current.library.refGeValue }
}

/// `&mut T`'s, of a value Swift holds whole rather than through a `MutRef`.
public enum MutableReference: ReferenceSites {
    public static var eq: Location { StdLocations.current.library.mutRefEqValue }
    public static var partialCmp: Location { StdLocations.current.library.mutRefPartialCmpValue }
    public static var lt: Location { StdLocations.current.library.mutRefLtValue }
    public static var le: Location { StdLocations.current.library.mutRefLeValue }
    public static var gt: Location { StdLocations.current.library.mutRefGtValue }
    public static var ge: Location { StdLocations.current.library.mutRefGeValue }
}
