// The codecs of the addresses a worker's message carries: a version-four address as its 32
// bits, a version-six one as its 128, a socket address as its address and the numbers beside
// it, and a parse error as the kind of text it failed to read.

import type { IpAddr } from "../net/ip.ts";
import { AddrParseError, type AddrKind } from "../net/parse.ts";
import type { SocketAddr, SocketAddrV4, SocketAddrV6 } from "../net/socket.ts";
import type { Ipv4Addr } from "../net/v4.ts";
import type { Ipv6Addr } from "../net/v6.ts";
import { u128, u16, u32 } from "./codec.ts";
import { readVariant, type Wire, writeVariant } from "./wire.ts";

export const ipv4Addr: Wire<Ipv4Addr> = u32;
export const ipv6Addr: Wire<Ipv6Addr> = u128;

export const ipAddr: Wire<IpAddr> = {
	encode(writer, value) {
		if (value.tag === "V4") {
			writeVariant(writer, 0);
			u32.encode(writer, value[0]);
		} else {
			writeVariant(writer, 1);
			u128.encode(writer, value[0]);
		}
	},
	decode(reader) {
		const variant = readVariant(reader);
		if (variant === 0) return { tag: "V4", 0: u32.decode(reader) };
		if (variant === 1) return { tag: "V6", 0: u128.decode(reader) };
		throw new Error(`variant ${variant} names no case of an IpAddr`);
	},
};

export const socketAddrV4: Wire<SocketAddrV4> = {
	encode(writer, value) {
		u32.encode(writer, value.ip);
		u16.encode(writer, value.port);
	},
	decode(reader) {
		const ip = u32.decode(reader);
		return { ip, port: u16.decode(reader) };
	},
};

export const socketAddrV6: Wire<SocketAddrV6> = {
	encode(writer, value) {
		u128.encode(writer, value.ip);
		u16.encode(writer, value.port);
		u32.encode(writer, value.flowinfo);
		u32.encode(writer, value.scopeId);
	},
	decode(reader) {
		const ip = u128.decode(reader);
		const port = u16.decode(reader);
		const flowinfo = u32.decode(reader);
		return { ip, port, flowinfo, scopeId: u32.decode(reader) };
	},
};

export const socketAddr: Wire<SocketAddr> = {
	encode(writer, value) {
		if (value.tag === "V4") {
			writeVariant(writer, 0);
			socketAddrV4.encode(writer, value[0]);
		} else {
			writeVariant(writer, 1);
			socketAddrV6.encode(writer, value[0]);
		}
	},
	decode(reader) {
		const variant = readVariant(reader);
		if (variant === 0) return { tag: "V4", 0: socketAddrV4.decode(reader) };
		if (variant === 1) return { tag: "V6", 0: socketAddrV6.decode(reader) };
		throw new Error(`variant ${variant} names no case of a SocketAddr`);
	},
};

const KINDS: readonly AddrKind[] = ["Ip", "Ipv4", "Ipv6", "Socket", "SocketV4", "SocketV6"];

export const addrParseError: Wire<AddrParseError> = {
	encode(writer, value) {
		writeVariant(writer, KINDS.indexOf(value.kind));
	},
	decode(reader) {
		const variant = readVariant(reader);
		const kind = KINDS[variant];
		if (kind === undefined) throw new Error(`variant ${variant} names no kind of an AddrParseError`);
		return new AddrParseError(kind);
	},
};
