// The failures of `getaddrinfo`, as the island's C library numbers them, and the text the host's
// own `gai_strerror` gives each.

import { HOST_OS } from "../../fs/host.ts";

export const EAI_BADFLAGS = -1;
export const EAI_NONAME = -2;
export const EAI_AGAIN = -3;
export const EAI_FAIL = -4;
export const EAI_NODATA = -5;
export const EAI_FAMILY = -6;
export const EAI_SOCKTYPE = -7;
export const EAI_SERVICE = -8;
export const EAI_ADDRFAMILY = -9;
export const EAI_MEMORY = -10;
export const EAI_SYSTEM = -11;
export const EAI_OVERFLOW = -12;

/** What the system's `gai_strerror` says of each code, on Linux, whose C library is glibc. */
const GLIBC: ReadonlyMap<number, string> = new Map([
	[EAI_BADFLAGS, "Bad value for ai_flags"],
	[EAI_NONAME, "Name or service not known"],
	[EAI_AGAIN, "Temporary failure in name resolution"],
	[EAI_FAIL, "Non-recoverable failure in name resolution"],
	[EAI_NODATA, "No address associated with hostname"],
	[EAI_FAMILY, "ai_family not supported"],
	[EAI_SOCKTYPE, "ai_socktype not supported"],
	[EAI_SERVICE, "Servname not supported for ai_socktype"],
	[EAI_ADDRFAMILY, "Address family for hostname not supported"],
	[EAI_MEMORY, "Memory allocation failure"],
	[EAI_SYSTEM, "System error"],
	[EAI_OVERFLOW, "Argument buffer overflow"],
]);

/** What Darwin's `gai_strerror` says of each code. */
const DARWIN: ReadonlyMap<number, string> = new Map([
	[EAI_BADFLAGS, "Invalid value for ai_flags"],
	[EAI_NONAME, "nodename nor servname provided, or not known"],
	[EAI_AGAIN, "Temporary failure in name resolution"],
	[EAI_FAIL, "Non-recoverable failure in name resolution"],
	[EAI_NODATA, "No address associated with nodename"],
	[EAI_FAMILY, "ai_family not supported"],
	[EAI_SOCKTYPE, "ai_socktype not supported"],
	[EAI_SERVICE, "servname not supported for ai_socktype"],
	[EAI_ADDRFAMILY, "Address family for nodename not supported"],
	[EAI_MEMORY, "Memory allocation failure"],
	[EAI_SYSTEM, "System error returned in errno"],
	[EAI_OVERFLOW, "Argument buffer overflow"],
]);

/** What the host's `gai_strerror` says of the island's code `code`. */
export function resolveMessage(code: number): Uint8Array {
	const texts = HOST_OS === "darwin" ? DARWIN : GLIBC;
	return new TextEncoder().encode(texts.get(code) ?? "Unknown error");
}

