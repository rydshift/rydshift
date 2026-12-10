/// `net::Ipv6Addr`, held as its 128 bits in network order: the most significant 16 bits are the
/// first segment, so the bits compare as Rust compares the segments.
public struct Ipv6Addr: Sendable, Hashable, Comparable {
    public let bits: UInt128

    public init(bits: UInt128) {
        self.bits = bits
    }

    public static let LOCALHOST = Ipv6Addr(bits: 1)
    public static let UNSPECIFIED = Ipv6Addr(bits: 0)

    public static func < (left: Ipv6Addr, right: Ipv6Addr) -> Swift.Bool { left.bits < right.bits }

    /// `Ipv6Addr::new`.
    public static func new(
        _ first: UInt16, _ second: UInt16, _ third: UInt16, _ fourth: UInt16,
        _ fifth: UInt16, _ sixth: UInt16, _ seventh: UInt16, _ eighth: UInt16
    ) -> Ipv6Addr {
        fromSegments([first, second, third, fourth, fifth, sixth, seventh, eighth])
    }

    public static func fromBits(_ bits: UInt128) -> Ipv6Addr { Ipv6Addr(bits: bits) }

    /// `Ipv6Addr::from_segments`, and `From<[u16; 8]>`.
    public static func fromSegments(_ segments: [UInt16]) -> Ipv6Addr {
        Ipv6Addr(bits: segments.reduce(UInt128(0)) { bits, segment in bits << 16 | UInt128(segment) })
    }

    /// `Ipv6Addr::from_octets`, and `From<[u8; 16]>`.
    public static func fromOctets(_ octets: [UInt8]) -> Ipv6Addr {
        Ipv6Addr(bits: octets.reduce(UInt128(0)) { bits, octet in bits << 8 | UInt128(octet) })
    }

    public func toBits() -> UInt128 { bits }

    public func segments() -> [UInt16] {
        (0..<8).map { index in UInt16(truncatingIfNeeded: bits >> UInt128(112 - index * 16)) }
    }

    public func octets() -> [UInt8] {
        (0..<16).map { index in UInt8(truncatingIfNeeded: bits >> UInt128(120 - index * 8)) }
    }

    public func asOctets() -> [UInt8] { octets() }

    func segment(_ index: Swift.Int) -> UInt16 {
        UInt16(truncatingIfNeeded: bits >> UInt128(112 - index * 16))
    }

    public func isUnspecified() -> Swift.Bool { bits == 0 }
    public func isLoopback() -> Swift.Bool { bits == 1 }
    public func isUniqueLocal() -> Swift.Bool { segment(0) & 0xfe00 == 0xfc00 }
    public func isMulticast() -> Swift.Bool { segment(0) & 0xff00 == 0xff00 }
    public func isUnicast() -> Swift.Bool { !isMulticast() }
    public func isUnicastLinkLocal() -> Swift.Bool { segment(0) & 0xffc0 == 0xfe80 }

    public func isDocumentation() -> Swift.Bool {
        (segment(0) == 0x2001 && segment(1) == 0xdb8) || (segment(0) == 0x3fff && segment(1) <= 0x0fff)
    }

    public func isBenchmarking() -> Swift.Bool {
        segment(0) == 0x2001 && segment(1) == 0x2 && segment(2) == 0
    }

    public func isUnicastGlobal() -> Swift.Bool {
        isUnicast() && !isLoopback() && !isUnicastLinkLocal() && !isUniqueLocal() && !isUnspecified()
            && !isDocumentation() && !isBenchmarking()
    }

    /// Whether the address is `::ffff:a.b.c.d`.
    public func isIpv4Mapped() -> Swift.Bool { bits >> 32 == 0xffff }

    /// `Ipv6Addr::is_global`, as Rust lists the blocks that are not reachable globally.
    public func isGlobal() -> Swift.Bool {
        let head = segment(0)
        let next = segment(1)
        let prefix = bits >> 64
        let ietf = head == 0x2001 && next < 0x200 && !(
            // The anycast addresses of Port Control, TURN and DNS-SD service registration.
            bits == 0x2001_0001_0000_0000_0000_0000_0000_0001
            || bits == 0x2001_0001_0000_0000_0000_0000_0000_0002
            || bits == 0x2001_0001_0000_0000_0000_0000_0000_0003
            // AMT, AS112-v6, ORCHIDv2 and drone remote identities.
            || next == 3
            || (next == 4 && segment(2) == 0x112)
            || (next >= 0x20 && next <= 0x3f))
        return !(isUnspecified()
            || isLoopback()
            || isIpv4Mapped()
            // IPv4-IPv6 translation.
            || (head == 0x64 && next == 0xff9b && segment(2) == 1)
            // Discard-only and dummy prefixes.
            || prefix == 0x0100_0000_0000_0000
            || prefix == 0x0100_0000_0000_0001
            || ietf
            // 6to4.
            || head == 0x2002
            || isDocumentation()
            // Segment routing.
            || head == 0x5f00
            || isUniqueLocal()
            || isUnicastLinkLocal())
    }

    var low32: Ipv4Addr { Ipv4Addr(bits: UInt32(truncatingIfNeeded: bits)) }

    public func toIpv4Mapped() -> Ipv4Addr? { isIpv4Mapped() ? low32 : nil }

    /// `Ipv6Addr::to_ipv4`: a mapped or compatible address's version-four address.
    public func toIpv4() -> Ipv4Addr? {
        let high = bits >> 32
        return high == 0 || high == 0xffff ? low32 : nil
    }

    public func toCanonical() -> IpAddr { isIpv4Mapped() ? .v4(low32) : .v6(self) }

    /// The address's text, as its `Display` writes it before padding: the longest run of two or
    /// more zero segments, the first of equals, written `::`.
    public var text: [UInt8] {
        if isIpv4Mapped() { return Array("::ffff:".utf8) + low32.text }
        let parts = segments()
        var longest = (start: 0, length: 0)
        var current = (start: 0, length: 0)
        for (index, part) in parts.enumerated() {
            if part != 0 {
                current.length = 0
                continue
            }
            if current.length == 0 { current.start = index }
            current.length += 1
            if current.length > longest.length { longest = current }
        }
        let hex = { (run: ArraySlice<UInt16>) in run.map { value in Swift.String(value, radix: 16) }.joined(separator: ":") }
        let written = longest.length > 1
            ? hex(parts[..<longest.start]) + "::" + hex(parts[(longest.start + longest.length)...])
            : hex(parts[...])
        return Array(written.utf8)
    }
}
