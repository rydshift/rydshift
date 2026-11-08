import { describe, expect, it } from "vitest";
import { IpAddr, Ipv4Addr, Ipv6Addr } from "../src/net/ip.ts";

describe("IpAddr", () => {
	it("tells its version", () => {
		const four: IpAddr = { tag: "V4", 0: Ipv4Addr.LOCALHOST };
		const six: IpAddr = { tag: "V6", 0: Ipv6Addr.LOCALHOST };
		expect(IpAddr.isIpv4(four)).toBe(true);
		expect(IpAddr.isIpv6(four)).toBe(false);
		expect(IpAddr.isIpv4(six)).toBe(false);
		expect(IpAddr.isIpv6(six)).toBe(true);
	});
});
