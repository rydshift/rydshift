/// Address text, read as Rust's `core::net::parser` reads it: byte by byte, each reading undone
/// where it fails, and the whole text read or an `AddrParseError` of what it was read as.

/// `net::AddrParseError`: which kind of address the text failed to read as.
public struct AddrParseError: Sendable, Equatable {
    public enum Kind: Sendable, Equatable {
        case Ip, Ipv4, Ipv6, Socket, SocketV4, SocketV6
    }

    let kind: Kind

    var message: StaticString {
        switch kind {
        case .Ip: "invalid IP address syntax"
        case .Ipv4: "invalid IPv4 address syntax"
        case .Ipv6: "invalid IPv6 address syntax"
        case .Socket: "invalid socket address syntax"
        case .SocketV4: "invalid IPv4 socket address syntax"
        case .SocketV6: "invalid IPv6 socket address syntax"
        }
    }

    var kindName: StaticString {
        switch kind {
        case .Ip: "Ip"
        case .Ipv4: "Ipv4"
        case .Ipv6: "Ipv6"
        case .Socket: "Socket"
        case .SocketV4: "SocketV4"
        case .SocketV6: "SocketV6"
        }
    }
}

/// The text's bytes and how many of them are read.
struct AddrParser {
    let bytes: ArraySlice<UInt8>
    var position: ArraySlice<UInt8>.Index

    init(_ bytes: ArraySlice<UInt8>) {
        self.bytes = bytes
        position = bytes.startIndex
    }

    /// `inner`, the position put back where it reads nothing.
    mutating func atomically<Element>(_ inner: (inout AddrParser) -> Element?) -> Element? {
        let start = position
        let read = inner(&self)
        if read == nil { position = start }
        return read
    }

    mutating func char() -> UInt8? {
        guard position < bytes.endIndex else { return nil }
        defer { position += 1 }
        return bytes[position]
    }

    mutating func given(_ target: UInt8) -> Swift.Bool {
        atomically { parser in parser.char() == target ? () : nil } != nil
    }

    mutating func digit(_ radix: UInt32) -> UInt32? {
        atomically { parser in
            guard let byte = parser.char() else { return nil }
            let value: UInt32? =
                switch byte {
                case 0x30...0x39: UInt32(byte - 0x30)
                case 0x61...0x7a: UInt32(byte - 0x61 + 10)
                case 0x41...0x5a: UInt32(byte - 0x41 + 10)
                default: nil
                }
            guard let value, value < radix else { return nil }
            return value
        }
    }

    /// A number of at most `maxDigits` digits, which only `allowZeroPrefix` lets start with a zero.
    mutating func radixMaxDigits(_ radix: UInt32, _ maxDigits: Swift.Int, _ allowZeroPrefix: Swift.Bool, _ limit: UInt32)
        -> UInt32?
    {
        atomically { parser in
            guard let first = parser.digit(radix) else { return nil }
            var result = first
            var count = 1
            while let digit = parser.digit(radix) {
                if count >= maxDigits { return nil }
                result = result * radix + digit
                count += 1
            }
            if !allowZeroPrefix && first == 0 && count > 1 { return nil }
            return result <= limit ? result : nil
        }
    }

    /// A decimal of any length that fits `limit`.
    mutating func decimal(_ limit: UInt64) -> UInt64? {
        atomically { parser in
            guard let first = parser.digit(10) else { return nil }
            var result = UInt64(first)
            while let digit = parser.digit(10) {
                result = result * 10 + UInt64(digit)
                if result > limit { return nil }
            }
            return result
        }
    }

    mutating func separated<Element>(_ separator: UInt8, _ index: Swift.Int, _ inner: (inout AddrParser) -> Element?) -> Element? {
        atomically { parser in
            if index > 0 && !parser.given(separator) { return nil }
            return inner(&parser)
        }
    }

    mutating func ipv4() -> Ipv4Addr? {
        atomically { parser in
            var bits: UInt32 = 0
            for index in 0..<4 {
                guard let group = parser.separated(0x2e, index, { inner in inner.radixMaxDigits(10, 3, false, 0xff) })
                else { return nil }
                bits = bits << 8 | group
            }
            return Ipv4Addr(bits: bits)
        }
    }

    /// Groups of a version-six address into `groups`, the last two of which may be a
    /// version-four address.
    mutating func groups(_ groups: inout [UInt16]) -> (size: Swift.Int, ipv4: Swift.Bool) {
        let limit = groups.count
        for index in 0..<limit {
            if index < limit - 1, let embedded = separated(0x3a, index, { inner in inner.ipv4() }) {
                groups[index] = UInt16(truncatingIfNeeded: embedded.bits >> 16)
                groups[index + 1] = UInt16(truncatingIfNeeded: embedded.bits)
                return (index + 2, true)
            }
            guard let group = separated(0x3a, index, { inner in inner.radixMaxDigits(16, 4, true, 0xffff) }) else {
                return (index, false)
            }
            groups[index] = UInt16(group)
        }
        return (limit, false)
    }

    mutating func ipv6() -> Ipv6Addr? {
        atomically { parser in
            var head = [UInt16](repeating: 0, count: 8)
            let front = parser.groups(&head)
            if front.size == 8 { return Ipv6Addr.fromSegments(head) }
            if front.ipv4 { return nil }
            guard parser.given(0x3a), parser.given(0x3a) else { return nil }
            var tail = [UInt16](repeating: 0, count: 8 - (front.size + 1))
            let back = parser.groups(&tail)
            for index in 0..<back.size { head[8 - back.size + index] = tail[index] }
            return Ipv6Addr.fromSegments(head)
        }
    }

    mutating func ip() -> IpAddr? {
        if let four = ipv4() { return .v4(four) }
        return ipv6().map { value in .v6(value) }
    }

    mutating func port() -> UInt16? {
        atomically { parser in
            guard parser.given(0x3a), let port = parser.decimal(0xffff) else { return nil }
            return UInt16(port)
        }
    }

    mutating func scopeId() -> UInt32? {
        atomically { parser in
            guard parser.given(0x25), let scope = parser.decimal(0xffff_ffff) else { return nil }
            return UInt32(scope)
        }
    }

    mutating func socketV4() -> SocketAddrV4? {
        atomically { parser in
            guard let ip = parser.ipv4(), let port = parser.port() else { return nil }
            return .new(ip, port)
        }
    }

    mutating func socketV6() -> SocketAddrV6? {
        atomically { parser in
            guard parser.given(0x5b), let ip = parser.ipv6() else { return nil }
            let scope = parser.scopeId() ?? 0
            guard parser.given(0x5d), let port = parser.port() else { return nil }
            return .new(ip, port, 0, scope)
        }
    }

    mutating func socket() -> SocketAddr? {
        if let four = socketV4() { return .v4(four) }
        return socketV6().map { value in .v6(value) }
    }

    /// What was read, where it read the whole text.
    func whole<Element>(_ read: Element?, _ kind: AddrParseError.Kind) -> RustResult<Element, AddrParseError> {
        guard let read, position == bytes.endIndex else { return .err(AddrParseError(kind: kind)) }
        return .ok(read)
    }
}

extension IpAddr {
    public static func parseAscii(_ bytes: ArraySlice<UInt8>) -> RustResult<IpAddr, AddrParseError> {
        var parser = AddrParser(bytes)
        let read = parser.ip()
        return parser.whole(read, .Ip)
    }
}

extension Ipv4Addr {
    /// `Ipv4Addr::parse_ascii`, which refuses more than fifteen bytes before reading any.
    public static func parseAscii(_ bytes: ArraySlice<UInt8>) -> RustResult<Ipv4Addr, AddrParseError> {
        if bytes.count > 15 { return .err(AddrParseError(kind: .Ipv4)) }
        var parser = AddrParser(bytes)
        let read = parser.ipv4()
        return parser.whole(read, .Ipv4)
    }
}

extension Ipv6Addr {
    public static func parseAscii(_ bytes: ArraySlice<UInt8>) -> RustResult<Ipv6Addr, AddrParseError> {
        var parser = AddrParser(bytes)
        let read = parser.ipv6()
        return parser.whole(read, .Ipv6)
    }
}

extension SocketAddr {
    public static func parseAscii(_ bytes: ArraySlice<UInt8>) -> RustResult<SocketAddr, AddrParseError> {
        var parser = AddrParser(bytes)
        let read = parser.socket()
        return parser.whole(read, .Socket)
    }
}

extension SocketAddrV4 {
    public static func parseAscii(_ bytes: ArraySlice<UInt8>) -> RustResult<SocketAddrV4, AddrParseError> {
        var parser = AddrParser(bytes)
        let read = parser.socketV4()
        return parser.whole(read, .SocketV4)
    }
}

extension SocketAddrV6 {
    public static func parseAscii(_ bytes: ArraySlice<UInt8>) -> RustResult<SocketAddrV6, AddrParseError> {
        var parser = AddrParser(bytes)
        let read = parser.socketV6()
        return parser.whole(read, .SocketV6)
    }
}

/// `str::parse` of each address: its bytes, read whole.
extension IpAddr {
    public static func fromStr(_ text: Str) -> RustResult<IpAddr, AddrParseError> { parseAscii(text.bytes) }
}

extension Ipv4Addr {
    public static func fromStr(_ text: Str) -> RustResult<Ipv4Addr, AddrParseError> { parseAscii(text.bytes) }
}

extension Ipv6Addr {
    public static func fromStr(_ text: Str) -> RustResult<Ipv6Addr, AddrParseError> { parseAscii(text.bytes) }
}

extension SocketAddr {
    public static func fromStr(_ text: Str) -> RustResult<SocketAddr, AddrParseError> { parseAscii(text.bytes) }
}

extension SocketAddrV4 {
    public static func fromStr(_ text: Str) -> RustResult<SocketAddrV4, AddrParseError> { parseAscii(text.bytes) }
}

extension SocketAddrV6 {
    public static func fromStr(_ text: Str) -> RustResult<SocketAddrV6, AddrParseError> { parseAscii(text.bytes) }
}
