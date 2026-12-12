// The multicast groups of an island's datagram sockets, joined and left as Linux does both. Node
// names the interface of version four by an address of its own and that of version six by its
// name, and Deno gives every failure as `EINVAL`, so what Linux calls each is worked out here.

import { hostFs, HOST_OS } from "../../fs/host.ts";
import { AF_INET6 } from "./addresses.ts";
import { type Answer, errnoOf, refused, SUCCESS } from "./answer.ts";
import { osModule } from "./node.ts";
import { Errno } from "./protocol.ts";
import type { DatagramEntry } from "./table.ts";

/** The bytes of an `ip_mreq`, a group and an interface's address, and of an `ipv6_mreq`, a group and an interface's number. */
const V4_REQUEST = 8;
const V6_REQUEST = 20;
const ANY_V4 = "0.0.0.0";

/** A group, and the interface it is joined through, as Node takes both; none is the system's own choice. */
export interface Membership {
	readonly version: 4 | 6;
	readonly group: string;
	readonly through: string | undefined;
}

/** The name of the interface numbered `index`. */
function interfaceNamed(index: number): string | undefined {
	for (const [name, addresses] of Object.entries(osModule()?.networkInterfaces() ?? {})) {
		if (addresses?.some((address) => address.scopeid === index)) return name;
	}
	if (HOST_OS !== "linux") return undefined;
	// Each line is an address, its interface's number in hexadecimal, three more fields and the name.
	const listed = new TextDecoder().decode(hostFs()?.readFileSync("/proc/net/if_inet6") ?? new Uint8Array());
	for (const line of listed.split("\n")) {
		const [, number, , , , name] = line.trim().split(/\s+/);
		if (number !== undefined && Number.parseInt(number, 16) === index) return name;
	}
	return undefined;
}

/** Whether an interface of the host has the address `address`. */
function hasAddress(address: string): boolean {
	return Object.values(osModule()?.networkInterfaces() ?? {}).some((addresses) => addresses?.some((own) => own.address === address));
}

/** The membership `request` names, or WASI's error for one that names none. */
function membershipOf(version: 4 | 6, request: Uint8Array): Membership | number {
	if (version === 4) {
		if (request.length < V4_REQUEST) return Errno.INVAL;
		const through = request.subarray(4, V4_REQUEST).join(".");
		return { version, group: request.subarray(0, 4).join("."), through: through === ANY_V4 ? undefined : through };
	}
	if (request.length < V6_REQUEST) return Errno.INVAL;
	const view = new DataView(request.buffer, request.byteOffset, request.byteLength);
	const segments = Array.from({ length: 8 }, (_, index) => view.getUint16(index * 2, false).toString(16));
	const index = view.getUint32(16, true);
	if (index === 0) return { version, group: segments.join(":"), through: undefined };
	const name = interfaceNamed(index);
	return name === undefined ? Errno.NODEV : { version, group: segments.join(":"), through: `::%${name}` };
}

/** Whether the address `request` starts with is a group's. */
function isMulticast(version: 4 | 6, request: Uint8Array): boolean {
	const first = request[0] ?? 0;
	return version === 4 ? first >= 224 && first < 240 : first === 0xff;
}

/** Joins a group on the socket of `entry`: Linux's error where the host gives one. */
function joined(entry: DatagramEntry, { version, group, through }: Membership): Answer {
	try {
		entry.socket?.addMembership(group, through);
		return SUCCESS;
	} catch (error) {
		const errno = errnoOf(error);
		if (errno !== Errno.INVAL || (version === 4 && entry.family === AF_INET6)) return refused(errno);
		return refused(version === 4 && through !== undefined && !hasAddress(through) ? Errno.NODEV : Errno.ADDRINUSE);
	}
}

/** `IP_ADD_MEMBERSHIP` and version six's: kept until the socket is bound, where it is not yet. */
export function join(entry: DatagramEntry, version: 4 | 6, request: Uint8Array): Answer {
	const membership = membershipOf(version, request);
	if (typeof membership === "number") return refused(membership);
	if (!isMulticast(version, request)) return refused(Errno.INVAL);
	if (entry.socket !== undefined) return joined(entry, membership);
	if (keptAt(entry, membership) >= 0) return refused(Errno.ADDRINUSE);
	entry.memberships.push(membership);
	return SUCCESS;
}

/** `IP_DROP_MEMBERSHIP` and version six's. */
export function leave(entry: DatagramEntry, version: 4 | 6, request: Uint8Array): Answer {
	const membership = membershipOf(version, request);
	// Linux looks for a membership through the interface named, which one it lacks has none of.
	if (membership === Errno.NODEV) return refused(Errno.ADDRNOTAVAIL);
	if (typeof membership === "number") return refused(membership);
	if (!isMulticast(version, request)) return refused(version === 4 ? Errno.ADDRNOTAVAIL : Errno.INVAL);
	if (entry.socket === undefined) {
		const at = keptAt(entry, membership);
		if (at < 0) return refused(Errno.ADDRNOTAVAIL);
		entry.memberships.splice(at, 1);
		return SUCCESS;
	}
	try {
		entry.socket.dropMembership(membership.group, membership.through);
		return SUCCESS;
	} catch (error) {
		const errno = errnoOf(error);
		return refused(errno === Errno.INVAL ? Errno.ADDRNOTAVAIL : errno);
	}
}

/** Where `membership` is among those kept for a socket not yet bound, or -1. */
function keptAt(entry: DatagramEntry, { group, through }: Membership): number {
	return entry.memberships.findIndex((kept) => kept.group === group && kept.through === through);
}

/** Joins what `entry` joined before it was bound. */
export function joinKept(entry: DatagramEntry): Answer {
	for (const membership of entry.memberships.splice(0)) {
		const answer = joined(entry, membership);
		if (answer.errno !== Errno.SUCCESS) return answer;
	}
	return SUCCESS;
}
