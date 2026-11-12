// `net::Ipv4Addr`, held as its 32 bits in network order: an unsigned number whose most
// significant byte is the address's first octet.

import type { Ipv6Addr } from "./v6.ts";

/** A version-four address as its network-order bits. */
export type Ipv4Addr = number;

export const LOCALHOST_V4: Ipv4Addr = 0x7f00_0001;
export const UNSPECIFIED_V4: Ipv4Addr = 0;
export const BROADCAST_V4: Ipv4Addr = 0xffff_ffff;

/** `Ipv4Addr::new`. */
export function newIpv4(first: number, second: number, third: number, fourth: number): Ipv4Addr {
	return ((first << 24) | (second << 16) | (third << 8) | fourth) >>> 0;
}

/** `Ipv4Addr::to_bits`: the address is its bits. */
export function toBitsV4(address: Ipv4Addr): number {
	return address;
}

/** `Ipv4Addr::from_bits`. */
export function fromBitsV4(bits: number): Ipv4Addr {
	return bits >>> 0;
}

/** `Ipv4Addr::octetsV4`. */
export function octetsV4(address: Ipv4Addr): number[] {
	return [address >>> 24, (address >>> 16) & 0xff, (address >>> 8) & 0xff, address & 0xff];
}

/** `Ipv4Addr::from_octets`, and `From<[u8; 4]>`. */
export function fromOctetsV4(bytes: readonly number[]): Ipv4Addr {
	return newIpv4(bytes[0] ?? 0, bytes[1] ?? 0, bytes[2] ?? 0, bytes[3] ?? 0);
}

function first(address: Ipv4Addr): number {
	return address >>> 24;
}

function second(address: Ipv4Addr): number {
	return (address >>> 16) & 0xff;
}

function third(address: Ipv4Addr): number {
	return (address >>> 8) & 0xff;
}

export function isUnspecifiedV4(address: Ipv4Addr): boolean {
	return address === 0;
}

export function isLoopbackV4(address: Ipv4Addr): boolean {
	return first(address) === 127;
}

export function isPrivateV4(address: Ipv4Addr): boolean {
	const head = first(address);
	return head === 10 ||
		(head === 172 && second(address) >= 16 && second(address) <= 31) ||
		(head === 192 && second(address) === 168);
}

export function isLinkLocalV4(address: Ipv4Addr): boolean {
	return first(address) === 169 && second(address) === 254;
}

export function isSharedV4(address: Ipv4Addr): boolean {
	return first(address) === 100 && (second(address) & 0b1100_0000) === 0b0100_0000;
}

export function isBenchmarkingV4(address: Ipv4Addr): boolean {
	return first(address) === 198 && (second(address) & 0xfe) === 18;
}

export function isReservedV4(address: Ipv4Addr): boolean {
	return (first(address) & 240) === 240 && !isBroadcastV4(address);
}

export function isMulticastV4(address: Ipv4Addr): boolean {
	return first(address) >= 224 && first(address) <= 239;
}

export function isBroadcastV4(address: Ipv4Addr): boolean {
	return address === BROADCAST_V4;
}

export function isDocumentationV4(address: Ipv4Addr): boolean {
	const prefix = address >>> 8;
	return prefix === 0xc0_00_02 || prefix === 0xc6_33_64 || prefix === 0xcb_00_71;
}

/** `Ipv4Addr::is_global`, as Rust lists the blocks that are notV4 reachable globally. */
export function isGlobalV4(address: Ipv4Addr): boolean {
	const fourth = address & 0xff;
	return !(first(address) === 0 ||
		isPrivateV4(address) ||
		isSharedV4(address) ||
		isLoopbackV4(address) ||
		isLinkLocalV4(address) ||
		// Reserved for future protocols, but for the two documented as reachable.
		((address >>> 8) === 0xc0_00_00 && fourth !== 9 && fourth !== 10) ||
		// The 6a44 relay's anycast address.
		address === 0xc0_58_63_02 ||
		isDocumentationV4(address) ||
		isBenchmarkingV4(address) ||
		isReservedV4(address) ||
		isBroadcastV4(address));
}

/** `Ipv4Addr::to_ipv6_compatible`: `::a.b.c.d`. */
export function toIpv6CompatibleV4(address: Ipv4Addr): Ipv6Addr {
	return BigInt(address);
}

/** `Ipv4Addr::to_ipv6_mapped`: `::ffff:a.b.c.d`. */
export function toIpv6MappedV4(address: Ipv4Addr): Ipv6Addr {
	return (0xffffn << 32n) | BigInt(address);
}

/** The textV4 of the address, as its `Display` writes it before padding. */
export function textV4(address: Ipv4Addr): string {
	return `${first(address)}.${second(address)}.${third(address)}.${address & 0xff}`;
}

/** `Ipv4Addr`'s `Not`, `BitAnd` and `BitOr`, octet by octet as on the bits. */
export function notV4(address: Ipv4Addr): Ipv4Addr {
	return ~address >>> 0;
}

export function bitAndV4(left: Ipv4Addr, right: Ipv4Addr): Ipv4Addr {
	return (left & right) >>> 0;
}

export function bitOrV4(left: Ipv4Addr, right: Ipv4Addr): Ipv4Addr {
	return (left | right) >>> 0;
}

