/// `net::SocketAddrV4`: an address and a port, compared field by field as its derive does.
public struct SocketAddrV4: Sendable, Hashable, Comparable {
    var address: Ipv4Addr
    var portNumber: UInt16

    public static func < (left: SocketAddrV4, right: SocketAddrV4) -> Swift.Bool {
        (left.address, left.portNumber) < (right.address, right.portNumber)
    }

    public static func new(_ ip: Ipv4Addr, _ port: UInt16) -> SocketAddrV4 {
        SocketAddrV4(address: ip, portNumber: port)
    }

    public func ip() -> Ipv4Addr { address }
    public func port() -> UInt16 { portNumber }

    public var text: [UInt8] { address.text + Array(":\(portNumber)".utf8) }
}

/// `net::SocketAddrV6`: an address, a port, a flow and a scope.
public struct SocketAddrV6: Sendable, Hashable, Comparable {
    var address: Ipv6Addr
    var portNumber: UInt16
    var flow: UInt32
    var scope: UInt32

    public static func < (left: SocketAddrV6, right: SocketAddrV6) -> Swift.Bool {
        (left.address, left.portNumber, left.flow, left.scope)
            < (right.address, right.portNumber, right.flow, right.scope)
    }

    public static func new(_ ip: Ipv6Addr, _ port: UInt16, _ flowinfo: UInt32, _ scopeId: UInt32) -> SocketAddrV6 {
        SocketAddrV6(address: ip, portNumber: port, flow: flowinfo, scope: scopeId)
    }

    public func ip() -> Ipv6Addr { address }
    public func port() -> UInt16 { portNumber }
    public func flowinfo() -> UInt32 { flow }
    public func scopeId() -> UInt32 { scope }

    public var text: [UInt8] {
        let scoped = scope == 0 ? [] : Array("%\(scope)".utf8)
        return Array("[".utf8) + address.text + scoped + Array("]:\(portNumber)".utf8)
    }
}

/// `net::SocketAddr`: a version-four or version-six socket address.
public enum SocketAddr: Sendable, Hashable, Comparable {
    case v4(SocketAddrV4)
    case v6(SocketAddrV6)

    public static func < (left: SocketAddr, right: SocketAddr) -> Swift.Bool {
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

    public var v4Value: SocketAddrV4 {
        get { if case .v4(let value) = self { value } else { preconditionFailure() } }
        set { self = .v4(newValue) }
    }

    public var v6Value: SocketAddrV6 {
        get { if case .v6(let value) = self { value } else { preconditionFailure() } }
        set { self = .v6(newValue) }
    }

    /// `SocketAddr::new`: a version-six one with no flow and no scope.
    public static func new(_ ip: IpAddr, _ port: UInt16) -> SocketAddr {
        switch ip {
        case .v4(let address): .v4(.new(address, port))
        case .v6(let address): .v6(.new(address, port, 0, 0))
        }
    }

    public func ip() -> IpAddr {
        switch self {
        case .v4(let address): .v4(address.address)
        case .v6(let address): .v6(address.address)
        }
    }

    public func port() -> UInt16 {
        switch self {
        case .v4(let address): address.portNumber
        case .v6(let address): address.portNumber
        }
    }

    public func isIpv4() -> Swift.Bool { isV4 }
    public func isIpv6() -> Swift.Bool { isV6 }

    /// `SocketAddr::unspecified_from`: the unspecified address and port zero, keeping a
    /// version-six one's flow and scope.
    public static func unspecifiedFrom(_ address: SocketAddr) -> SocketAddr {
        switch address {
        case .v4: .v4(.new(.UNSPECIFIED, 0))
        case .v6(let held): .v6(.new(.UNSPECIFIED, 0, held.flow, held.scope))
        }
    }

    /// `From<(I, u16)>`: the address made an `IpAddr` by its `Into`, and the port.
    public static func fromPair<Address>(_ pair: (Address, UInt16), _ ip: (Address) -> IpAddr) -> SocketAddr {
        new(ip(pair.0), pair.1)
    }

    public var text: [UInt8] {
        switch self {
        case .v4(let address): address.text
        case .v6(let address): address.text
        }
    }
}

/// The setters of the socket addresses, through the `&mut` that borrows one.
extension MutRef where Element == SocketAddrV4 {
    public func setIp(_ ip: Ipv4Addr) { value.address = ip }
    public func setPort(_ port: UInt16) { value.portNumber = port }
}

extension MutRef where Element == SocketAddrV6 {
    public func setIp(_ ip: Ipv6Addr) { value.address = ip }
    public func setPort(_ port: UInt16) { value.portNumber = port }
    public func setFlowinfo(_ flowinfo: UInt32) { value.flow = flowinfo }
    public func setScopeId(_ scopeId: UInt32) { value.scope = scopeId }
}

extension MutRef where Element == SocketAddr {
    /// `SocketAddr::set_ip`: an address of the other version makes it anew, keeping its port.
    public func setIp(_ ip: IpAddr) {
        switch (value, ip) {
        case (.v4(var address), .v4(let newAddress)):
            address.address = newAddress
            value = .v4(address)
        case (.v6(var address), .v6(let newAddress)):
            address.address = newAddress
            value = .v6(address)
        case (.v4, .v6), (.v6, .v4):
            value = .new(ip, value.port())
        }
    }

    public func setPort(_ port: UInt16) {
        switch value {
        case .v4(var address):
            address.portNumber = port
            value = .v4(address)
        case .v6(var address):
            address.portNumber = port
            value = .v6(address)
        }
    }
}
