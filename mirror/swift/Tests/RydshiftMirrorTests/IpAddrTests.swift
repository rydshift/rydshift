import Testing
@testable import RydshiftMirror

@Test func ipAddrTellsItsVersion() {
    let four = IpAddr.v4(Ipv4Addr.LOCALHOST)
    let six = IpAddr.v6(Ipv6Addr.LOCALHOST)
    #expect(four.isIpv4())
    #expect(!four.isIpv6())
    #expect(!six.isIpv4())
    #expect(six.isIpv6())
}
