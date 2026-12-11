// A socket's address as the island's C library lays out a `sockaddr`, and as Node names it: a
// host's text and a port, or a Unix socket's path.

import { fromStrIpv4, fromStrIpv6 } from "../../net/parse.ts";
import { octetsV4 } from "../../net/v4.ts";
import { octetsV6 } from "../../net/v6.ts";
import type { NodeAddress } from "./node.ts";
import { Errno } from "./protocol.ts";

/** The island's families of address. */
export const AF_INET = 1;
export const AF_INET6 = 2;
export const AF_UNIX = 3;
/** The bytes of a `sockaddr_storage`, which holds an address of any family. */
export const STORAGE_LENGTH = 128;
/** Where a `sockaddr_un`'s path starts, and the most bytes the whole holds. */
const UNIX_PATH_OFFSET = 2;
const UNIX_LENGTH = UNIX_PATH_OFFSET + 108;
/** The hexadecimal digits of the abstract name Linux binds a Unix socket to that is bound to none. */
const AUTOBOUND_DIGITS = 5;
const decoder = new TextDecoder();
const encoder = new TextEncoder();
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

/**
 * A Unix socket's name: the path Node takes, an abstract name led by a NUL as Linux has them, and
 * its `sockaddr_un` as the system gives it back.
 */
export interface UnixName {
	readonly path: string;
	readonly bytes: Uint8Array;
}

/** The `sockaddr_un` of a Unix socket that has no name: its family alone. */
export function unnamedBytes(): Uint8Array {
	const bytes = new Uint8Array(UNIX_PATH_OFFSET);
	new DataView(bytes.buffer).setUint16(0, AF_UNIX, true);
	return bytes;
}

/**
 * The name the `sockaddr_un` in `bytes` gives, as Linux reads one: a path ends at its first NUL,
 * an abstract name is every byte after the NUL it starts with. A name Node cannot take, which is
 * not UTF-8, is unsupported; one of no bytes is `undefined`, which `bind` gives a name of its own.
 */
export function unixNameOf(bytes: Uint8Array): UnixName | undefined | number {
	if (bytes.length < UNIX_PATH_OFFSET || bytes.length > UNIX_LENGTH) return Errno.INVAL;
	if (new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint16(0, true) !== AF_UNIX) return Errno.INVAL;
	const path = bytes.subarray(UNIX_PATH_OFFSET);
	if (path.length === 0) return undefined;
	if (path[0] === 0) {
		const name = decoded(path.subarray(1));
		return name === undefined ? Errno.NOTSUP : { path: `\0${name}`, bytes: Uint8Array.from(bytes) };
	}
	const end = path.indexOf(0);
	const named = end < 0 ? path : path.subarray(0, end);
	const name = decoded(named);
	if (name === undefined) return Errno.NOTSUP;
	const given = new Uint8Array(UNIX_PATH_OFFSET + named.length + 1);
	given.set(bytes.subarray(0, UNIX_PATH_OFFSET));
	given.set(named, UNIX_PATH_OFFSET);
	return { path: name, bytes: given };
}

/** The abstract name Linux binds a Unix socket to that `bind` or `listen` gives none: five hexadecimal digits. */
export function autobound(): UnixName {
	const digits = Math.floor(Math.random() * 0x100000).toString(16).padStart(AUTOBOUND_DIGITS, "0");
	const name = encoder.encode(digits);
	const bytes = new Uint8Array(UNIX_PATH_OFFSET + 1 + name.length);
	new DataView(bytes.buffer).setUint16(0, AF_UNIX, true);
	bytes.set(name, UNIX_PATH_OFFSET + 1);
	return { path: `\0${digits}`, bytes };
}

/** The text of `bytes`, where they are UTF-8: Node names a Unix socket by text, which other bytes are none of. */
function decoded(bytes: Uint8Array): string | undefined {
	const text = decoder.decode(bytes);
	const back = encoder.encode(text);
	return back.length === bytes.length && back.every((byte, index) => byte === bytes[index]) ? text : undefined;
}
