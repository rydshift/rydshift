// `net::Ipv6Addr`, held as its 128 bits in network order: a bigint whose most significant 16
// bits are the address's first segment.

import type { Option } from "../option/option.ts";
import { textV4 } from "./v4.ts";
import type { Ipv4Addr } from "./v4.ts";
import type { IpAddr } from "./ip.ts";

/** A version-six address as its network-order bits. */
export type Ipv6Addr = bigint;

/** `net::Ipv6MulticastScope` (unstable `ip`), held as its discriminant: the four bits it names. */
export type Ipv6MulticastScope = number;

const ALL_V6 = (1n << 128n) - 1n;

export const LOCALHOST_V6: Ipv6Addr = 1n;
export const UNSPECIFIED_V6: Ipv6Addr = 0n;

/** `Ipv6Addr::new`. */
export function newIpv6(...parts: number[]): Ipv6Addr {
	let bits = 0n;
	for (const segment of parts) bits = (bits << 16n) | BigInt(segment);
	return bits;
}

/** `Ipv6Addr::to_bits`: the address is its bits. */
export function toBitsV6(address: Ipv6Addr): bigint {
	return address;
}

/** `Ipv6Addr::from_bits`. */
export function fromBitsV6(bits: bigint): Ipv6Addr {
	return BigInt.asUintN(128, bits);
}

/** `Ipv6Addr::segmentsV6`. */
export function segmentsV6(address: Ipv6Addr): number[] {
	const parts: number[] = [];
	for (let shift = 112n; shift >= 0n; shift -= 16n) parts.push(Number((address >> shift) & 0xffffn));
	return parts;
}

/** `Ipv6Addr::from_segments`, and `From<[u16; 8]>`. */
export function fromSegmentsV6(parts: readonly number[]): Ipv6Addr {
	return newIpv6(...parts);
}

/** `Ipv6Addr::octetsV6`. */
export function octetsV6(address: Ipv6Addr): number[] {
	const bytes: number[] = [];
	for (let shift = 120n; shift >= 0n; shift -= 8n) bytes.push(Number((address >> shift) & 0xffn));
	return bytes;
}

/** `Ipv6Addr::from_octets`, and `From<[u8; 16]>`. */
export function fromOctetsV6(bytes: readonly number[]): Ipv6Addr {
	let bits = 0n;
	for (const byte of bytes) bits = (bits << 8n) | BigInt(byte);
	return bits;
}

function segment(address: Ipv6Addr, index: number): number {
	return Number((address >> BigInt(112 - index * 16)) & 0xffffn);
}

export function isUnspecifiedV6(address: Ipv6Addr): boolean {
	return address === UNSPECIFIED_V6;
}

export function isLoopbackV6(address: Ipv6Addr): boolean {
	return address === LOCALHOST_V6;
}

export function isUniqueLocalV6(address: Ipv6Addr): boolean {
	return (segment(address, 0) & 0xfe00) === 0xfc00;
}

export function isMulticastV6(address: Ipv6Addr): boolean {
	return (segment(address, 0) & 0xff00) === 0xff00;
}

export function isUnicastV6(address: Ipv6Addr): boolean {
	return !isMulticastV6(address);
}

export function isUnicastLinkLocalV6(address: Ipv6Addr): boolean {
	return (segment(address, 0) & 0xffc0) === 0xfe80;
}

export function isDocumentationV6(address: Ipv6Addr): boolean {
	const head = segment(address, 0);
	return (head === 0x2001 && segment(address, 1) === 0xdb8) || (head === 0x3fff && segment(address, 1) <= 0x0fff);
}

export function isBenchmarkingV6(address: Ipv6Addr): boolean {
	return segment(address, 0) === 0x2001 && segment(address, 1) === 0x2 && segment(address, 2) === 0;
}

export function isUnicastGlobalV6(address: Ipv6Addr): boolean {
	return isUnicastV6(address) &&
		!isLoopbackV6(address) &&
		!isUnicastLinkLocalV6(address) &&
		!isUniqueLocalV6(address) &&
		!isUnspecifiedV6(address) &&
		!isDocumentationV6(address) &&
		!isBenchmarkingV6(address);
}

/** Whether the address is `::ffff:a.b.c.d`. */
export function isIpv4MappedV6(address: Ipv6Addr): boolean {
	return address >> 32n === 0xffffn;
}

/** `Ipv6Addr::is_global`, as Rust lists the blocks that are notV6 reachable globally. */
export function isGlobalV6(address: Ipv6Addr): boolean {
	const head = segment(address, 0);
	const next = segment(address, 1);
	const prefix64 = address >> 64n;
	const ietf = head === 0x2001 && next < 0x200 && !(
		// The anycast addresses of Port Control, TURN and DNS-SD service registration.
		address === 0x2001_0001_0000_0000_0000_0000_0000_0001n ||
		address === 0x2001_0001_0000_0000_0000_0000_0000_0002n ||
		address === 0x2001_0001_0000_0000_0000_0000_0000_0003n ||
		// AMT, AS112-v6, ORCHIDv2 and drone remote identities.
		next === 3 ||
		(next === 4 && segment(address, 2) === 0x112) ||
		(next >= 0x20 && next <= 0x3f)
	);
	return !(isUnspecifiedV6(address) ||
		isLoopbackV6(address) ||
		isIpv4MappedV6(address) ||
		// IPv4-IPv6 translation.
		(head === 0x64 && next === 0xff9b && segment(address, 2) === 1) ||
		// Discard-only and dummy prefixes.
		prefix64 === 0x0100_0000_0000_0000n ||
		prefix64 === 0x0100_0000_0000_0001n ||
		ietf ||
		// 6to4.
		head === 0x2002 ||
		isDocumentationV6(address) ||
		// Segment routing.
		head === 0x5f00 ||
		isUniqueLocalV6(address) ||
		isUnicastLinkLocalV6(address));
}

/** `Ipv6Addr::multicast_scope`: of a multicast address, the scope its first segment's low four
 * bits name, every one of which is a variant. */
export function multicastScopeV6(address: Ipv6Addr): Option<Ipv6MulticastScope> {
	return isMulticastV6(address) ? segment(address, 0) & 0xf : null;
}

/** `Ipv6Addr::to_ipv4_mapped`. */
export function toIpv4MappedV6(address: Ipv6Addr): Option<Ipv4Addr> {
	return isIpv4MappedV6(address) ? Number(address & 0xffff_ffffn) : null;
}

/** `Ipv6Addr::to_ipv4`: a mapped or compatible address's version-four address. */
export function toIpv4V6(address: Ipv6Addr): Option<Ipv4Addr> {
	const high = address >> 32n;
	return high === 0n || high === 0xffffn ? Number(address & 0xffff_ffffn) : null;
}

/** `Ipv6Addr::to_canonical`. */
export function toCanonicalV6(address: Ipv6Addr): IpAddr {
	return isIpv4MappedV6(address)
		? { tag: "V4", 0: Number(address & 0xffff_ffffn) }
		: { tag: "V6", 0: address };
}

/** The address's textV6, as its `Display` writes it before padding: the longest run of two or more zero segmentsV6, the first of equals, written `::`. */
export function textV6(address: Ipv6Addr): string {
	if (isIpv4MappedV6(address)) return `::ffff:${textV4(Number(address & 0xffff_ffffn))}`;
	const parts = segmentsV6(address);
	let longestStart = 0;
	let longestLength = 0;
	let currentStart = 0;
	let currentLength = 0;
	parts.forEach((part, index) => {
		if (part !== 0) {
			currentLength = 0;
			return;
		}
		if (currentLength === 0) currentStart = index;
		currentLength += 1;
		if (currentLength > longestLength) {
			longestStart = currentStart;
			longestLength = currentLength;
		}
	});
	const hex = (run: number[]) => run.map((part) => part.toString(16)).join(":");
	return longestLength > 1
		? `${hex(parts.slice(0, longestStart))}::${hex(parts.slice(longestStart + longestLength))}`
		: hex(parts);
}

/** `Ipv6Addr`'s `Not`, `BitAnd` and `BitOr`, octet by octet as on the bits. */
export function notV6(address: Ipv6Addr): Ipv6Addr {
	return address ^ ALL_V6;
}

export function bitAndV6(left: Ipv6Addr, right: Ipv6Addr): Ipv6Addr {
	return left & right;
}

export function bitOrV6(left: Ipv6Addr, right: Ipv6Addr): Ipv6Addr {
	return left | right;
}

