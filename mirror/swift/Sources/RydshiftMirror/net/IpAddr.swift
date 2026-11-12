/// `net::IpAddr`: a version-four or version-six address, ordered as Rust's derive orders it, a
/// version-four address before a version-six one.
public enum IpAddr: Sendable, Hashable, Comparable {
    case v4(Ipv4Addr)
    case v6(Ipv6Addr)

    public static func < (left: IpAddr, right: IpAddr) -> Swift.Bool {
        switch (left, right) {
        case (.v4(let leftAddress), .v4(let rightAddress)): leftAddress < rightAddress
        case (.v6(let leftAddress), .v6(let rightAddress)): leftAddress < rightAddress
        case (.v4, .v6): true
        case (.v6, .v4): false
        }
    }

    public var isV4: Swift.Bool {
        if case .v4 = self { true } else { false }
    }

    public var isV6: Swift.Bool {
        if case .v6 = self { true } else { false }
    }

    /// What a version-four address holds, which a binding of the variant reads and writes.
    public var v4Value: Ipv4Addr {
        get { if case .v4(let value) = self { value } else { preconditionFailure() } }
        set { self = .v4(newValue) }
    }

    public var v6Value: Ipv6Addr {
        get { if case .v6(let value) = self { value } else { preconditionFailure() } }
        set { self = .v6(newValue) }
    }

    public func isIpv4() -> Swift.Bool { isV4 }
    public func isIpv6() -> Swift.Bool { isV6 }

    public func isUnspecified() -> Swift.Bool {
        switch self {
        case .v4(let address): address.isUnspecified()
        case .v6(let address): address.isUnspecified()
        }
    }

    public func isLoopback() -> Swift.Bool {
        switch self {
        case .v4(let address): address.isLoopback()
        case .v6(let address): address.isLoopback()
        }
    }

    public func isGlobal() -> Swift.Bool {
        switch self {
        case .v4(let address): address.isGlobal()
        case .v6(let address): address.isGlobal()
        }
    }

    public func isMulticast() -> Swift.Bool {
        switch self {
        case .v4(let address): address.isMulticast()
        case .v6(let address): address.isMulticast()
        }
    }

    public func isDocumentation() -> Swift.Bool {
        switch self {
        case .v4(let address): address.isDocumentation()
        case .v6(let address): address.isDocumentation()
        }
    }

    public func isBenchmarking() -> Swift.Bool {
        switch self {
        case .v4(let address): address.isBenchmarking()
        case .v6(let address): address.isBenchmarking()
        }
    }

    public func toCanonical() -> IpAddr {
        switch self {
        case .v4: self
        case .v6(let address): address.toCanonical()
        }
    }

    /// `IpAddr::as_octets`: the address's four or sixteen octets.
    public func asOctets() -> ArraySlice<UInt8> {
        switch self {
        case .v4(let address): address.octets()[...]
        case .v6(let address): address.octets()[...]
        }
    }

    /// `IpAddr::unspecified_from`: the unspecified address of the same version.
    public static func unspecifiedFrom(_ address: IpAddr) -> IpAddr {
        switch address {
        case .v4: .v4(.UNSPECIFIED)
        case .v6: .v6(.UNSPECIFIED)
        }
    }

    public var text: [UInt8] {
        switch self {
        case .v4(let address): address.text
        case .v6(let address): address.text
        }
    }
}
