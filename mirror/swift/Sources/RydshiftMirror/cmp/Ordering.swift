/// `cmp::Ordering`, whose discriminants are Rust's: -1, 0 and 1.
public enum Ordering: Swift.Int8 {
    case Less = -1
    case Equal = 0
    case Greater = 1

    /// The ordering of `value` against `other`, of what Swift orders as Rust does.
    @inlinable
    public static func of<Element: Comparable>(_ value: Element, _ other: Element) -> Ordering {
        value < other ? .Less : value == other ? .Equal : .Greater
    }

    public enum Debug: DebugWitness {
        public typealias Value = Ordering

        public static func fmt(_ value: Ordering, _ formatter: Formatter) throws(Panic) -> FmtResult {
            switch value {
            case .Less: return try formatter.pad(Array("Less".utf8))
            case .Equal: return try formatter.pad(Array("Equal".utf8))
            case .Greater: return try formatter.pad(Array("Greater".utf8))
            }
        }
    }

    public typealias Clone = Copied<Ordering>
    public typealias Copy = Copied<Ordering>
    public typealias PartialEq = Primitive<Ordering>
    public typealias PartialOrd = Ordered<Ordering>
    public typealias Ord = Ordered<Ordering>

    /// `Ordering::then`: `other` where `self` is `Equal`.
    @inlinable
    public func then(_ other: Ordering) -> Ordering {
        self == .Equal ? other : self
    }

    /// `Ordering::then_with`: what `other` gives where `self` is `Equal`, which runs only then.
    @inlinable
    public func thenWith(_ other: () throws(Panic) -> Ordering) throws(Panic) -> Ordering {
        if self == .Equal { return try other() }
        return self
    }

    @inlinable
    public func reverse() -> Ordering {
        switch self {
        case .Less: .Greater
        case .Equal: .Equal
        case .Greater: .Less
        }
    }

    @inlinable public func isLt() -> Swift.Bool { self == .Less }
    @inlinable public func isLe() -> Swift.Bool { self != .Greater }
    @inlinable public func isGt() -> Swift.Bool { self == .Greater }
    @inlinable public func isGe() -> Swift.Bool { self != .Less }
    @inlinable public func isEq() -> Swift.Bool { self == .Equal }
    @inlinable public func isNe() -> Swift.Bool { self != .Equal }
}

/// Rust orders the variants by their discriminants.
extension Ordering: Comparable {
    @inlinable
    public static func < (lhs: Ordering, rhs: Ordering) -> Swift.Bool {
        lhs.rawValue < rhs.rawValue
    }
}
