/// `net::Ipv6MulticastScope` (unstable `ip`): the scope the low four bits of a multicast address's
/// first segment name. Its cases are Rust's, each its discriminant, by which its derived traits
/// compare and hash it.
public enum Ipv6MulticastScope: UInt8, Sendable, Comparable {
    case Reserved0 = 0x0
    case InterfaceLocal = 0x1
    case LinkLocal = 0x2
    case RealmLocal = 0x3
    case AdminLocal = 0x4
    case SiteLocal = 0x5
    case Unassigned6 = 0x6
    case Unassigned7 = 0x7
    case OrganizationLocal = 0x8
    case Unassigned9 = 0x9
    case UnassignedA = 0xA
    case UnassignedB = 0xB
    case UnassignedC = 0xC
    case UnassignedD = 0xD
    case Global = 0xE
    case ReservedF = 0xF

    public static func < (lhs: Ipv6MulticastScope, rhs: Ipv6MulticastScope) -> Swift.Bool {
        lhs.rawValue < rhs.rawValue
    }

    /// Derived: the variant's name.
    public enum Debug: DebugWitness {
        public typealias Value = Ipv6MulticastScope

        public static func fmt(_ value: Ipv6MulticastScope, _ formatter: Formatter) throws(Panic) -> FmtResult {
            try formatter.writeStr(Str(bytes: Array(Swift.String(describing: value).utf8)[...]))
        }
    }

    /// Derived: the discriminant, as an `isize`.
    public enum Hash: HashWitness {
        public typealias Value = Ipv6MulticastScope

        public static func hash<State, Hashing: HasherWitness>(
            _ value: Ipv6MulticastScope, _ state: MutRef<State>, _ hashing: Hashing.Type
        ) throws(Panic) where Hashing.Value == State {
            try Hashing.writeIsize(state, Swift.Int(value.rawValue))
        }
    }

    public typealias Clone = Copied<Ipv6MulticastScope>
    public typealias Copy = Copied<Ipv6MulticastScope>
    public typealias PartialEq = Primitive<Ipv6MulticastScope>
    public typealias PartialOrd = Ordered<Ipv6MulticastScope>
    public typealias Ord = Ordered<Ipv6MulticastScope>
}

extension Ipv6Addr {
    /// `multicast_scope`: of a multicast address, the scope its first segment's low four bits name,
    /// every one of which is a case.
    public func multicastScope() -> Ipv6MulticastScope? {
        guard isMulticast() else { return nil }
        return Ipv6MulticastScope(rawValue: UInt8(segment(0) & 0xF))
    }
}
