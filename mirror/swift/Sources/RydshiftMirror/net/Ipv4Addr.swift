/// `net::Ipv4Addr`, held as its 32 bits in network order: the most significant byte is the first
/// octet, so the bits compare as Rust compares the octets.
public struct Ipv4Addr: Sendable, Hashable, Comparable {
    public let bits: UInt32

    public init(bits: UInt32) {
        self.bits = bits
    }

    public static let LOCALHOST = Ipv4Addr(bits: 0x7f00_0001)
    public static let UNSPECIFIED = Ipv4Addr(bits: 0)
    public static let BROADCAST = Ipv4Addr(bits: 0xffff_ffff)

    public static func < (left: Ipv4Addr, right: Ipv4Addr) -> Swift.Bool { left.bits < right.bits }

    /// `Ipv4Addr::new`.
    public static func new(_ first: UInt8, _ second: UInt8, _ third: UInt8, _ fourth: UInt8) -> Ipv4Addr {
        Ipv4Addr(bits: UInt32(first) << 24 | UInt32(second) << 16 | UInt32(third) << 8 | UInt32(fourth))
    }

    public static func fromBits(_ bits: UInt32) -> Ipv4Addr { Ipv4Addr(bits: bits) }

    /// `Ipv4Addr::from_octets`, and `From<[u8; 4]>`.
    public static func fromOctets(_ octets: [UInt8]) -> Ipv4Addr {
        new(octets[0], octets[1], octets[2], octets[3])
    }

    public func toBits() -> UInt32 { bits }

    public func octets() -> [UInt8] {
        [UInt8(truncatingIfNeeded: bits >> 24), UInt8(truncatingIfNeeded: bits >> 16),
         UInt8(truncatingIfNeeded: bits >> 8), UInt8(truncatingIfNeeded: bits)]
    }

    public func asOctets() -> [UInt8] { octets() }

    var first: UInt8 { UInt8(truncatingIfNeeded: bits >> 24) }
    var second: UInt8 { UInt8(truncatingIfNeeded: bits >> 16) }
    var third: UInt8 { UInt8(truncatingIfNeeded: bits >> 8) }

    public func isUnspecified() -> Swift.Bool { bits == 0 }
    public func isLoopback() -> Swift.Bool { first == 127 }

    public func isPrivate() -> Swift.Bool {
        first == 10 || (first == 172 && second >= 16 && second <= 31) || (first == 192 && second == 168)
    }

    public func isLinkLocal() -> Swift.Bool { first == 169 && second == 254 }
    public func isShared() -> Swift.Bool { first == 100 && second & 0b1100_0000 == 0b0100_0000 }
    public func isBenchmarking() -> Swift.Bool { first == 198 && second & 0xfe == 18 }
    public func isReserved() -> Swift.Bool { first & 240 == 240 && !isBroadcast() }
    public func isMulticast() -> Swift.Bool { first >= 224 && first <= 239 }
    public func isBroadcast() -> Swift.Bool { bits == Ipv4Addr.BROADCAST.bits }

    public func isDocumentation() -> Swift.Bool {
        let prefix = bits >> 8
        return prefix == 0xc0_00_02 || prefix == 0xc6_33_64 || prefix == 0xcb_00_71
    }

    /// `Ipv4Addr::is_global`, as Rust lists the blocks that are not reachable globally.
    public func isGlobal() -> Swift.Bool {
        let fourth = UInt8(truncatingIfNeeded: bits)
        return !(first == 0
            || isPrivate()
            || isShared()
            || isLoopback()
            || isLinkLocal()
            // Reserved for future protocols, but for the two documented as reachable.
            || (bits >> 8 == 0xc0_00_00 && fourth != 9 && fourth != 10)
            // The 6a44 relay's anycast address.
            || bits == 0xc0_58_63_02
            || isDocumentation()
            || isBenchmarking()
            || isReserved()
            || isBroadcast())
    }

    /// `Ipv4Addr::to_ipv6_compatible`: `::a.b.c.d`.
    public func toIpv6Compatible() -> Ipv6Addr { Ipv6Addr(bits: UInt128(bits)) }

    /// `Ipv4Addr::to_ipv6_mapped`: `::ffff:a.b.c.d`.
    public func toIpv6Mapped() -> Ipv6Addr { Ipv6Addr(bits: UInt128(0xffff) << 32 | UInt128(bits)) }

    /// The address's text, as its `Display` writes it before padding.
    public var text: [UInt8] {
        Array("\(first).\(second).\(third).\(UInt8(truncatingIfNeeded: bits))".utf8)
    }
}
