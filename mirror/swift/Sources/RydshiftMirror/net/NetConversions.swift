/// The witnesses of the standard library's `From` between the addresses, their bits, their arrays
/// and their sockets.

extension Ipv4Addr {
    public enum FromBits: FromWitness {
        public typealias Value = Ipv4Addr
        public typealias Source = UInt32
        public static func from(_ value: UInt32) throws(Panic) -> Ipv4Addr { Ipv4Addr(bits: value) }
    }

    /// `From<Ipv4Addr> for u32`.
    public enum ToBits: FromWitness {
        public typealias Value = UInt32
        public typealias Source = Ipv4Addr
        public static func from(_ value: Ipv4Addr) throws(Panic) -> UInt32 { value.bits }
    }

    public enum FromOctets: FromWitness {
        public typealias Value = Ipv4Addr
        public typealias Source = [UInt8]
        public static func from(_ value: [UInt8]) throws(Panic) -> Ipv4Addr { Ipv4Addr.fromOctets(value) }
    }
}

extension Ipv6Addr {
    public enum FromBits: FromWitness {
        public typealias Value = Ipv6Addr
        public typealias Source = UInt128
        public static func from(_ value: UInt128) throws(Panic) -> Ipv6Addr { Ipv6Addr(bits: value) }
    }

    /// `From<Ipv6Addr> for u128`.
    public enum ToBits: FromWitness {
        public typealias Value = UInt128
        public typealias Source = Ipv6Addr
        public static func from(_ value: Ipv6Addr) throws(Panic) -> UInt128 { value.bits }
    }

    public enum FromOctets: FromWitness {
        public typealias Value = Ipv6Addr
        public typealias Source = [UInt8]
        public static func from(_ value: [UInt8]) throws(Panic) -> Ipv6Addr { Ipv6Addr.fromOctets(value) }
    }

    public enum FromSegments: FromWitness {
        public typealias Value = Ipv6Addr
        public typealias Source = [UInt16]
        public static func from(_ value: [UInt16]) throws(Panic) -> Ipv6Addr { Ipv6Addr.fromSegments(value) }
    }
}

extension IpAddr {
    public enum FromIpv4: FromWitness {
        public typealias Value = IpAddr
        public typealias Source = Ipv4Addr
        public static func from(_ value: Ipv4Addr) throws(Panic) -> IpAddr { .v4(value) }
    }

    public enum FromIpv6: FromWitness {
        public typealias Value = IpAddr
        public typealias Source = Ipv6Addr
        public static func from(_ value: Ipv6Addr) throws(Panic) -> IpAddr { .v6(value) }
    }

    public enum FromOctets4: FromWitness {
        public typealias Value = IpAddr
        public typealias Source = [UInt8]
        public static func from(_ value: [UInt8]) throws(Panic) -> IpAddr { .v4(Ipv4Addr.fromOctets(value)) }
    }

    public enum FromOctets16: FromWitness {
        public typealias Value = IpAddr
        public typealias Source = [UInt8]
        public static func from(_ value: [UInt8]) throws(Panic) -> IpAddr { .v6(Ipv6Addr.fromOctets(value)) }
    }

    public enum FromSegments: FromWitness {
        public typealias Value = IpAddr
        public typealias Source = [UInt16]
        public static func from(_ value: [UInt16]) throws(Panic) -> IpAddr { .v6(Ipv6Addr.fromSegments(value)) }
    }
}

extension SocketAddr {
    public enum FromV4: FromWitness {
        public typealias Value = SocketAddr
        public typealias Source = SocketAddrV4
        public static func from(_ value: SocketAddrV4) throws(Panic) -> SocketAddr { .v4(value) }
    }

    public enum FromV6: FromWitness {
        public typealias Value = SocketAddr
        public typealias Source = SocketAddrV6
        public static func from(_ value: SocketAddrV6) throws(Panic) -> SocketAddr { .v6(value) }
    }

    /// `From<(I, u16)>`: the address made an `IpAddr` by `Making`, its `Into`, and the port.
    public enum FromPair<Making: FromWitness>: FromWitness where Making.Value == IpAddr {
        public typealias Value = SocketAddr
        public typealias Source = (Making.Source, UInt16)
        public static func from(_ value: (Making.Source, UInt16)) throws(Panic) -> SocketAddr {
            SocketAddr.new(try Making.from(value.0), value.1)
        }
    }
}
