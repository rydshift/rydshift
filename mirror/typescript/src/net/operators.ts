// The addresses' bit operators, octet by octet as on their bits, and the conversions of arrays
// into an `IpAddr`.

import type { IpAddr } from "./ip.ts";
import { bitAndV4, bitOrV4, fromOctetsV4, type Ipv4Addr, notV4 } from "./v4.ts";
import { bitAndV6, bitOrV6, fromOctetsV6, fromSegmentsV6, type Ipv6Addr, notV6 } from "./v6.ts";

export const BitAndIpv4 = { bitand: (left: Ipv4Addr, right: Ipv4Addr): Ipv4Addr => bitAndV4(left, right) };
export const BitOrIpv4 = { bitor: (left: Ipv4Addr, right: Ipv4Addr): Ipv4Addr => bitOrV4(left, right) };
export const NotIpv4 = { not: (value: Ipv4Addr): Ipv4Addr => notV4(value) };
export const BitAndIpv6 = { bitand: (left: Ipv6Addr, right: Ipv6Addr): Ipv6Addr => bitAndV6(left, right) };
export const BitOrIpv6 = { bitor: (left: Ipv6Addr, right: Ipv6Addr): Ipv6Addr => bitOrV6(left, right) };
export const NotIpv6 = { not: (value: Ipv6Addr): Ipv6Addr => notV6(value) };

/** `From<[u8; 4]>` of an `IpAddr`. */
export function fromOctetsIp4(bytes: readonly number[]): IpAddr {
	return { tag: "V4", 0: fromOctetsV4(bytes) };
}

/** `From<[u8; 16]>` of an `IpAddr`. */
export function fromOctetsIp16(bytes: readonly number[]): IpAddr {
	return { tag: "V6", 0: fromOctetsV6(bytes) };
}

/** `From<[u16; 8]>` of an `IpAddr`. */
export function fromSegmentsIp(segments: readonly number[]): IpAddr {
	return { tag: "V6", 0: fromSegmentsV6(segments) };
}
