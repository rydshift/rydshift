import Testing
@testable import RydshiftMirror

private func text(_ bytes: [UInt8]) -> Swift.String { Swift.String(decoding: bytes, as: UTF8.self) }

@Test func ipv6TextCompressesItsLongestRunOfZeros() {
    #expect(text(Ipv6Addr.new(0, 0, 0, 0, 0, 0, 0, 0).text) == "::")
    #expect(text(Ipv6Addr.new(0x2001, 0xdb8, 0, 1, 0, 0, 0, 1).text) == "2001:db8:0:1::1")
    #expect(text(Ipv6Addr.new(0x2001, 0xdb8, 1, 0, 0, 1, 0, 0).text) == "2001:db8:1::1:0:0")
    #expect(text(Ipv6Addr.new(1, 0, 3, 4, 5, 6, 7, 8).text) == "1:0:3:4:5:6:7:8")
    #expect(text(Ipv6Addr.new(0, 0, 0, 0, 0, 0xffff, 0xc0a8, 0x0101).text) == "::ffff:192.168.1.1")
}

@Test func addressesParseAsCoreNetReads() {
    func shown<Element: AddressText>(_ result: RustResult<Element, AddrParseError>) -> Swift.String {
        switch result {
        case .ok(let address): text(address.text)
        case .err(let error): "error \(text(Array(Str(error.kindName).bytes)))"
        }
    }
    #expect(shown(Ipv4Addr.fromStr(Str("10.1.2.3"))) == "10.1.2.3")
    #expect(shown(Ipv4Addr.fromStr(Str("01.2.3.4"))) == "error Ipv4")
    #expect(shown(Ipv4Addr.fromStr(Str("256.1.1.1"))) == "error Ipv4")
    #expect(shown(Ipv6Addr.fromStr(Str("::1.2.3.4"))) == "::102:304")
    #expect(shown(Ipv6Addr.fromStr(Str("12345::"))) == "error Ipv6")
    #expect(shown(Ipv6Addr.fromStr(Str("fe80::1%eth0"))) == "error Ipv6")
    #expect(shown(SocketAddr.fromStr(Str("[::1%3]:443"))) == "[::1%3]:443")
    #expect(shown(SocketAddr.fromStr(Str("1.2.3.4:99999"))) == "error Socket")
}

@Test func addressesOrderVersionFourFirst() {
    #expect(IpAddr.v4(Ipv4Addr.BROADCAST) < IpAddr.v6(Ipv6Addr.UNSPECIFIED))
    #expect(Ipv6Addr.new(0, 0, 0, 0, 0, 0, 0xc0a8, 0x0101).toIpv4() == Ipv4Addr.new(192, 168, 1, 1))
    #expect(Ipv6Addr.new(1, 0, 0, 0, 0, 0, 0, 1).toIpv4() == nil)
    #expect(Ipv6Addr.new(0x2001, 0x4860, 0, 0, 0, 0, 0, 0x8888).isGlobal())
    #expect(!Ipv6Addr.new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1).isGlobal())
}

@Test func socketAddressKeepsItsPortAcrossVersions() {
    var address = SocketAddr.v4(.new(Ipv4Addr(bits: 1), 80))
    let place = MutRef(get: { address }, set: { written in address = written })
    place.setIp(.v6(Ipv6Addr.LOCALHOST))
    #expect(text(address.text) == "[::1]:80")
}
