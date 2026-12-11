// `getaddrinfo` of the island, answered by the host's resolver: a name through Node's `lookup`,
// which asks the system's `getaddrinfo`, a numeric address as it is, and a service by its number
// or by the system's list of services. Its failures are the `EAI_` codes of the island's C library.

import { fromStrIpv4, fromStrIpv6 } from "../../net/parse.ts";
import { type Answer, errnoOf, gives } from "./answer.ts";
import { AF_INET, AF_INET6, addressBytes, V6_LENGTH } from "./addresses.ts";
import { fileSystem } from "./files.ts";
import { EAI_ADDRFAMILY, EAI_AGAIN, EAI_BADFLAGS, EAI_FAIL, EAI_FAMILY, EAI_MEMORY, EAI_NODATA, EAI_NONAME, EAI_SERVICE, EAI_SOCKTYPE, EAI_SYSTEM } from "./eai.ts";
import { dnsModule, errorCode, type LookupAddress } from "./node.ts";

const AI_PASSIVE = 0x01;
const AI_NUMERICHOST = 0x04;
const AI_V4MAPPED = 0x08;
const AI_ADDRCONFIG = 0x20;
const AI_NUMERICSERV = 0x400;
const SOCK_DGRAM = 5;

/** The island's code of a failure of Node's `lookup`, or none where it is an error of the system. */
const LOOKUP_CODES: ReadonlyMap<string, number> = new Map([
	["ENOTFOUND", EAI_NONAME],
	["EAI_NONAME", EAI_NONAME],
	["EAI_AGAIN", EAI_AGAIN],
	["EAI_FAIL", EAI_FAIL],
	["ENODATA", EAI_NODATA],
	["EAI_NODATA", EAI_NODATA],
	["EAI_FAMILY", EAI_FAMILY],
	["EAI_SOCKTYPE", EAI_SOCKTYPE],
	["EAI_SERVICE", EAI_SERVICE],
	["EAI_BADFLAGS", EAI_BADFLAGS],
	["EAI_MEMORY", EAI_MEMORY],
	["EAI_ADDRFAMILY", EAI_ADDRFAMILY],
]);

/** An answer of the code `code`, with the error of the system where it is `EAI_SYSTEM`. */
function failed(code: number, errno = 0): Answer {
	return gives([BigInt(code), 0n, BigInt(errno)]);
}

/** The port `service` names for sockets of `type`: its number, or the system's name for one. */
function portOf(service: string | undefined, type: number, flags: number): number | undefined {
	if (service === undefined) return 0;
	if (/^\d+$/.test(service)) {
		const port = Number(service);
		return port <= 0xffff ? port : undefined;
	}
	if ((flags & AI_NUMERICSERV) !== 0) return undefined;
	const protocol = type === SOCK_DGRAM ? "udp" : "tcp";
	let listed: string;
	try {
		listed = new TextDecoder().decode(fileSystem().readFileSync("/etc/services"));
	} catch (error) {
		// A system with no list of services names none, as its `getaddrinfo` finds none.
		if (errorCode(error) === "ENOENT") return undefined;
		throw error;
	}
	for (const line of listed.split("\n")) {
		const words = line.replace(/#.*/, "").trim().split(/\s+/);
		const [name, portAndProtocol, ...aliases] = words;
		if (name === undefined || portAndProtocol === undefined) continue;
		const [port, named] = portAndProtocol.split("/");
		if (named === protocol && (name === service || aliases.includes(service))) return Number(port);
	}
	return undefined;
}

/** The addresses Node's `lookup` finds of `name`, in the order the system gives them. */
function lookup(name: string, family: number, flags: number): Promise<LookupAddress[] | { error: unknown }> {
	const dns = dnsModule();
	const hints = ((flags & AI_ADDRCONFIG) !== 0 ? dns.ADDRCONFIG : 0) | ((flags & AI_V4MAPPED) !== 0 ? dns.V4MAPPED : 0);
	const nodeFamily = family === AF_INET ? 4 : family === AF_INET6 ? 6 : 0;
	return new Promise((resolve) => {
		dns.lookup(name, { all: true, family: nodeFamily, hints, order: "verbatim" }, (error, addresses) => resolve(error === null ? addresses : { error }));
	});
}

/** The numeric address `name` is, of version four or six, where it is one. */
function numeric(name: string): LookupAddress | undefined {
	if (fromStrIpv4(name).ok) return { address: name, family: 4 };
	return fromStrIpv6(name.replace(/%.*$/, "")).ok ? { address: name, family: 6 } : undefined;
}

/**
 * Resolves `node` and `service` for sockets of `family` and `type`: the code, how many addresses,
 * the error of the system, and each address and port as the bytes of a `sockaddr_in6`'s room,
 * where there is room for `capacity` of them.
 */
export async function resolve(node: string | undefined, service: string | undefined, family: number, type: number, flags: number, capacity: number): Promise<Answer> {
	const port = portOf(service, type, flags);
	if (port === undefined) return failed((flags & AI_NUMERICSERV) !== 0 ? EAI_NONAME : EAI_SERVICE);
	let found: LookupAddress[];
	if (node === undefined) {
		const passive = (flags & AI_PASSIVE) !== 0;
		const v4: LookupAddress = { address: passive ? "0.0.0.0" : "127.0.0.1", family: 4 };
		const v6: LookupAddress = { address: passive ? "::" : "::1", family: 6 };
		found = family === AF_INET ? [v4] : family === AF_INET6 ? [v6] : [v6, v4];
	} else {
		const given = numeric(node);
		if (given !== undefined) {
			if (family === AF_INET && given.family === 6) return failed(EAI_ADDRFAMILY);
			if (family === AF_INET6 && given.family === 4 && (flags & AI_V4MAPPED) === 0) return failed(EAI_ADDRFAMILY);
			found = [given];
		} else if ((flags & AI_NUMERICHOST) !== 0) {
			return failed(EAI_NONAME);
		} else {
			const looked = await lookup(node, family, flags);
			if (!Array.isArray(looked)) {
				const code = errorCode(looked.error);
				const known = code === undefined ? undefined : LOOKUP_CODES.get(code);
				if (known !== undefined) return failed(known);
				return failed(EAI_SYSTEM, errnoOf(looked.error));
			}
			found = looked;
		}
	}
	// Where the island made room for fewer, it is told how many, and asks again.
	if (found.length > capacity) return gives([0n, BigInt(found.length), 0n]);
	const bytes = new Uint8Array(found.length * V6_LENGTH);
	found.forEach((address, index) => {
		const socketFamily = family === AF_INET6 || address.family === 6 ? AF_INET6 : AF_INET;
		bytes.set(addressBytes(socketFamily, address.address, port), index * V6_LENGTH);
	});
	return gives([0n, BigInt(found.length), 0n], bytes);
}
