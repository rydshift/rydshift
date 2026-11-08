/// A version-four address as its network-order bits.
public struct Ipv4Addr: Sendable {
    public let bits: UInt32

    public init(bits: UInt32) {
        self.bits = bits
    }

    public static let LOCALHOST = Ipv4Addr(bits: 0x7f00_0001)
}

/// A version-six address as its two network-order halves.
public struct Ipv6Addr: Sendable {
    public let high: UInt64
    public let low: UInt64

    public init(high: UInt64, low: UInt64) {
        self.high = high
        self.low = low
    }

    public static let LOCALHOST = Ipv6Addr(high: 0, low: 1)
}

/// `std::net::IpAddr`.
public enum IpAddr: Sendable {
    case v4(Ipv4Addr)
    case v6(Ipv6Addr)

    public var isV4: Bool {
        if case .v4 = self { true } else { false }
    }

    public var isV6: Bool {
        if case .v6 = self { true } else { false }
    }

    /// `IpAddr::is_ipv4`.
    public func isIpv4() -> Bool {
        isV4
    }

    /// `IpAddr::is_ipv6`.
    public func isIpv6() -> Bool {
        isV6
    }

    public var v4Value: Ipv4Addr {
        if case .v4(let value) = self { value } else { preconditionFailure() }
    }

    public var v6Value: Ipv6Addr {
        if case .v6(let value) = self { value } else { preconditionFailure() }
    }
}
