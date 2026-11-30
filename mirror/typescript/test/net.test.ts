import { describe, expect, it } from "vitest";
import { DEFAULT_SPEC, Formatter, toString } from "../src/fmt/fmt.ts";
import type { Display } from "../src/lang/traits.ts";
import { type AddrParseError, fromStrIpv4, fromStrIpv6, fromStrSocket } from "../src/net/parse.ts";
import type { ResultType } from "../src/result/index.ts";
import { ShownIpv4, ShownIpv6, ShownSocket, DisplayAddrParseError, OrdIp } from "../src/net/records.ts";
import { isIpv4Ip } from "../src/net/ip.ts";
import { LOCALHOST_V4, newIpv4 } from "../src/net/v4.ts";
import { isGlobalV6, LOCALHOST_V6, newIpv6, toIpv4V6 } from "../src/net/v6.ts";
import { setIpSocket } from "../src/net/socket.ts";
import type { SocketAddr } from "../src/net/socket.ts";

function shown<T>(record: Display<T>, value: T, width: number | null = null): string {
	const formatter = new Formatter({ ...DEFAULT_SPEC, width });
	record.fmt(value, formatter);
	return toString(formatter);
}

/** What `str::parse` gives, written as the probe writes it: the address, or the error's message. */
function parsed<T>(result: ResultType<T, AddrParseError>, record: Display<T>): string {
	if (result.ok) return shown(record, result.value);
	return `error ${result.error.kind}`;
}

describe("an address", () => {
	it("writes a version-six address with its longest run of zero segments compressed, the first of equals", () => {
		expect(shown(ShownIpv6, newIpv6(0, 0, 0, 0, 0, 0, 0, 0))).toBe("::");
		expect(shown(ShownIpv6, newIpv6(0x2001, 0xdb8, 0, 1, 0, 0, 0, 1))).toBe("2001:db8:0:1::1");
		expect(shown(ShownIpv6, newIpv6(0x2001, 0xdb8, 1, 0, 0, 1, 0, 0))).toBe("2001:db8:1::1:0:0");
		expect(shown(ShownIpv6, newIpv6(1, 0, 3, 4, 5, 6, 7, 8))).toBe("1:0:3:4:5:6:7:8");
		expect(shown(ShownIpv6, newIpv6(0, 0, 0, 0, 0, 0xffff, 0xc0a8, 0x0101))).toBe("::ffff:192.168.1.1");
	});

	it("pads its text to the width", () => {
		expect(shown(ShownIpv4, newIpv4(127, 0, 0, 1), 12)).toBe("127.0.0.1   ");
	});

	it("parses as core::net's parser reads, refusing a leading zero, an overlong group and a zone", () => {
		expect(parsed(fromStrIpv4("10.1.2.3"), ShownIpv4)).toBe("10.1.2.3");
		expect(parsed(fromStrIpv4("01.2.3.4"), ShownIpv4)).toBe("error Ipv4");
		expect(parsed(fromStrIpv4("256.1.1.1"), ShownIpv4)).toBe("error Ipv4");
		expect(parsed(fromStrIpv6("::1.2.3.4"), ShownIpv6)).toBe("::102:304");
		expect(parsed(fromStrIpv6("12345::"), ShownIpv6)).toBe("error Ipv6");
		expect(parsed(fromStrIpv6("fe80::1%eth0"), ShownIpv6)).toBe("error Ipv6");
		expect(parsed(fromStrSocket("[::1%3]:443"), ShownSocket)).toBe("[::1%3]:443");
		expect(parsed(fromStrSocket("1.2.3.4:99999"), ShownSocket)).toBe("error Socket");
	});

	it("writes a parse error's message", () => {
		const result = fromStrIpv4("a.b.c.d");
		expect(result.ok ? "parsed" : shown(DisplayAddrParseError, result.error)).toBe("invalid IPv4 address syntax");
	});

	it("tells its version", () => {
		expect(isIpv4Ip({ tag: "V4", 0: LOCALHOST_V4 })).toBe(true);
		expect(isIpv4Ip({ tag: "V6", 0: LOCALHOST_V6 })).toBe(false);
	});

	it("orders a version-four address before a version-six one", () => {
		expect(OrdIp.cmp({ tag: "V6", 0: 0n }, { tag: "V4", 0: 0xffff_ffff })).toBe("Greater");
	});

	it("is a mapped or compatible version-four address, and reachable by Rust's lists", () => {
		expect(toIpv4V6(newIpv6(0, 0, 0, 0, 0, 0, 0xc0a8, 0x0101))).toBe(0xc0a8_0101);
		expect(toIpv4V6(newIpv6(1, 0, 0, 0, 0, 0, 0, 1))).toBe(null);
		expect(isGlobalV6(newIpv6(0x2001, 0x4860, 0, 0, 0, 0, 0, 0x8888))).toBe(true);
		expect(isGlobalV6(newIpv6(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1))).toBe(false);
	});

	it("keeps its port when set to an address of the other version", () => {
		const start: SocketAddr = { tag: "V4", 0: { ip: 1, port: 80 } };
		const place = { v: start };
		setIpSocket(place, { tag: "V6", 0: 1n });
		expect(shown(ShownSocket, place.v)).toBe("[::1]:80");
	});
});
