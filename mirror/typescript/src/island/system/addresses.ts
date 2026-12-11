// A socket's address as the island's C library lays out a `sockaddr`, and as Node names it: a
// host's text and a port.

import { fromStrIpv4, fromStrIpv6 } from "../../net/parse.ts";
import { octetsV4 } from "../../net/v4.ts";
import { octetsV6 } from "../../net/v6.ts";
import type { NodeAddress } from "./node.ts";
import { Errno } from "./protocol.ts";

/** The island's families of address. */
export const AF_INET = 1;
export const AF_INET6 = 2;
/** The bytes of a `sockaddr_in` and of a `sockaddr_in6`, as the island's C library sizes them. */
export const V4_LENGTH = 16;
export const V6_LENGTH = 32;
/** The fewest bytes either holds what it says. */
const V4_SHORTEST = 8;
const V6_SHORTEST = 28;

/** An address and a port, as Node takes them, and the family the island gave. */
export interface Endpoint {
	readonly family: number;
	readonly host: string;
	readonly port: number;
}

/** The endpoint the `sockaddr` in `bytes` names, or WASI's error for one that names none. */
export function endpointOf(bytes: Uint8Array): Endpoint | number {
	if (bytes.length < 2) return Errno.INVAL;
	const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	const family = view.getUint16(0, true);
	if (family === AF_INET) {
		if (bytes.length < V4_SHORTEST) return Errno.INVAL;
		return { family, host: [...bytes.subarray(4, 8)].join("."), port: view.getUint16(2, false) };
	}
	if (family === AF_INET6) {
		if (bytes.length < V6_SHORTEST) return Errno.INVAL;
		const segments: string[] = [];
		for (let index = 0; index < 8; index += 1) segments.push(view.getUint16(8 + index * 2, false).toString(16));
		const scope = view.getUint32(24, true);
		return { family, host: segments.join(":") + (scope === 0 ? "" : `%${scope}`), port: view.getUint16(2, false) };
	}
	return Errno.AFNOSUPPORT;
}

/** The octets of the address `host` names, of 4 bytes or of 16, and its scope. */
function octetsOf(host: string): { octets: number[]; scope: number } | undefined {
	const zone = host.indexOf("%");
	const text = zone < 0 ? host : host.slice(0, zone);
	const scopeText = zone < 0 ? "" : host.slice(zone + 1);
	const scope = /^\d+$/.test(scopeText) ? Number(scopeText) : 0;
	const v4 = fromStrIpv4(text);
	if (v4.ok) return { octets: octetsV4(v4.value), scope };
	const v6 = fromStrIpv6(text);
	return v6.ok ? { octets: octetsV6(v6.value), scope } : undefined;
}

/**
 * The `sockaddr` of `host` and `port` for a socket of `family`: an address of version four is
 * mapped into version six for a socket of version six, as the system gives it one.
 */
export function addressBytes(family: number, host: string, port: number): Uint8Array {
	const found = octetsOf(host);
	if (found === undefined) throw new Error(`the host gave the address \`${host}\`, which is none`);
	const v6 = family === AF_INET6 || found.octets.length === 16;
	const bytes = new Uint8Array(v6 ? V6_LENGTH : V4_LENGTH);
	const view = new DataView(bytes.buffer);
	view.setUint16(0, v6 ? AF_INET6 : AF_INET, true);
	view.setUint16(2, port, false);
	if (!v6) {
		bytes.set(found.octets, 4);
		return bytes;
	}
	const octets = found.octets.length === 4 ? [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, ...found.octets] : found.octets;
	bytes.set(octets, 8);
	view.setUint32(24, found.scope, true);
	return bytes;
}

/** The `sockaddr` of what Node says a socket's address is. */
export function nodeAddressBytes(family: number, address: NodeAddress | Record<string, never> | string | null): Uint8Array {
	if (address === null || typeof address === "string" || !("address" in address)) return unspecified(family);
	return addressBytes(family, address.address, address.port);
}

/** The address of a socket of `family` bound to none: any address, and port 0. */
export function unspecified(family: number): Uint8Array {
	return addressBytes(family, family === AF_INET6 ? "::" : "0.0.0.0", 0);
}

/** The address a socket of `family` takes where it binds itself: any of its family. */
export function anyHost(family: number): string {
	return family === AF_INET6 ? "::" : "0.0.0.0";
}

/** Node's number of a family of the island's. */
export function nodeFamily(family: number): number {
	return family === AF_INET6 ? 6 : 4;
}
