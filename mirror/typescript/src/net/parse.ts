// Address text, read as Rust's `core::net::parser` reads it: byte by byte, each reading undone
// where it fails, and the whole text read or an `AddrParseError` of what it was read as.

import type { Result } from "../result/result.ts";
import type { Slice } from "../vec/indexing.ts";
import { arrayOf } from "../vec/indexing.ts";
import type { IpAddr } from "./ip.ts";
import type { SocketAddr, SocketAddrV4, SocketAddrV6 } from "./socket.ts";
import type { Ipv4Addr } from "./v4.ts";
import type { Ipv6Addr } from "./v6.ts";

/** What the text was read as, which names the error. */
export type AddrKind = "Ip" | "Ipv4" | "Ipv6" | "Socket" | "SocketV4" | "SocketV6";

/** `net::AddrParseError`. */
export class AddrParseError {
	constructor(readonly kind: AddrKind) {}
}

/** The message each kind's error writes. */
export function addrParseErrorMessage(error: AddrParseError): string {
	switch (error.kind) {
		case "Ip":
			return "invalid IP address syntax";
		case "Ipv4":
			return "invalid IPv4 address syntax";
		case "Ipv6":
			return "invalid IPv6 address syntax";
		case "Socket":
			return "invalid socket address syntax";
		case "SocketV4":
			return "invalid IPv4 socket address syntax";
		case "SocketV6":
			return "invalid IPv6 socket address syntax";
	}
}

/** The text's bytes and how many of them are read. */
class Parser {
	position = 0;

	constructor(readonly bytes: readonly number[]) {}

	/** `inner`, the position put back where it reads nothing. */
	atomically<T>(inner: () => T | null): T | null {
		const start = this.position;
		const read = inner();
		if (read === null) this.position = start;
		return read;
	}

	char(): number | null {
		const byte = this.bytes[this.position];
		if (byte === undefined) return null;
		this.position += 1;
		return byte;
	}

	given(target: string): true | null {
		return this.atomically(() => this.char() === target.charCodeAt(0) ? true : null);
	}

	separated<T>(separator: string, index: number, inner: () => T | null): T | null {
		return this.atomically(() => {
			if (index > 0 && this.given(separator) === null) return null;
			return inner();
		});
	}

	digit(radix: number): number | null {
		return this.atomically(() => {
			const byte = this.char();
			return byte === null ? null : digitOf(byte, radix);
		});
	}

	/** A number of at most `maxDigits` digits, which only `allowZeroPrefix` lets start with a zero. */
	radixMaxDigits(radix: number, maxDigits: number, allowZeroPrefix: boolean, limit: number): number | null {
		return this.atomically(() => {
			const first = this.digit(radix);
			if (first === null) return null;
			let result = first;
			let count = 1;
			for (let digit = this.digit(radix); digit !== null; digit = this.digit(radix)) {
				if (count >= maxDigits) return null;
				result = result * radix + digit;
				count += 1;
			}
			if (!allowZeroPrefix && first === 0 && count > 1) return null;
			return result <= limit ? result : null;
		});
	}

	/** A decimal of any length that fits `limit`. */
	decimal(limit: number): number | null {
		return this.atomically(() => {
			const first = this.digit(10);
			if (first === null) return null;
			let result = first;
			for (let digit = this.digit(10); digit !== null; digit = this.digit(10)) {
				result = result * 10 + digit;
				if (result > limit) return null;
			}
			return result;
		});
	}

	ipv4(): Ipv4Addr | null {
		return this.atomically(() => {
			let bits = 0;
			for (let index = 0; index < 4; index += 1) {
				const group = this.separated(".", index, () => this.radixMaxDigits(10, 3, false, 0xff));
				if (group === null) return null;
				bits = bits * 256 + group;
			}
			return bits;
		});
	}

	/** Groups of a version-six address into `groups`, the last two of which may be a version-four address. */
	groups(groups: number[]): { size: number; ipv4: boolean } {
		const limit = groups.length;
		for (let index = 0; index < limit; index += 1) {
			if (index < limit - 1) {
				const embedded = this.separated(":", index, () => this.ipv4());
				if (embedded !== null) {
					groups[index] = embedded >>> 16;
					groups[index + 1] = embedded & 0xffff;
					return { size: index + 2, ipv4: true };
				}
			}
			const group = this.separated(":", index, () => this.radixMaxDigits(16, 4, true, 0xffff));
			if (group === null) return { size: index, ipv4: false };
			groups[index] = group;
		}
		return { size: limit, ipv4: false };
	}

	ipv6(): Ipv6Addr | null {
		return this.atomically(() => {
			const head = [0, 0, 0, 0, 0, 0, 0, 0];
			const front = this.groups(head);
			if (front.size === 8) return segmentsBits(head);
			if (front.ipv4) return null;
			if (this.given(":") === null || this.given(":") === null) return null;
			const tail = new Array<number>(8 - (front.size + 1)).fill(0);
			const back = this.groups(tail);
			for (let index = 0; index < back.size; index += 1) head[8 - back.size + index] = tail[index] ?? 0;
			return segmentsBits(head);
		});
	}

	ip(): IpAddr | null {
		const four = this.ipv4();
		if (four !== null) return { tag: "V4", 0: four };
		const six = this.ipv6();
		return six === null ? null : { tag: "V6", 0: six };
	}

	port(): number | null {
		return this.atomically(() => this.given(":") === null ? null : this.decimal(0xffff));
	}

	scopeId(): number | null {
		return this.atomically(() => this.given("%") === null ? null : this.decimal(0xffff_ffff));
	}

	socketV4(): SocketAddrV4 | null {
		return this.atomically(() => {
			const ip = this.ipv4();
			if (ip === null) return null;
			const port = this.port();
			return port === null ? null : { ip, port };
		});
	}

	socketV6(): SocketAddrV6 | null {
		return this.atomically(() => {
			if (this.given("[") === null) return null;
			const ip = this.ipv6();
			if (ip === null) return null;
			const scopeId = this.scopeId() ?? 0;
			if (this.given("]") === null) return null;
			const port = this.port();
			return port === null ? null : { ip, port, flowinfo: 0, scopeId };
		});
	}

	socket(): SocketAddr | null {
		const four = this.socketV4();
		if (four !== null) return { tag: "V4", 0: four };
		const six = this.socketV6();
		return six === null ? null : { tag: "V6", 0: six };
	}

	/** What `inner` read, where it read the whole text. */
	whole<T>(read: T | null, kind: AddrKind): Result<T, AddrParseError> {
		return read !== null && this.position === this.bytes.length
			? { ok: true, value: read }
			: { ok: false, error: new AddrParseError(kind) };
	}
}

function digitOf(byte: number, radix: number): number | null {
	const value = byte >= 0x30 && byte <= 0x39
		? byte - 0x30
		: byte >= 0x61 && byte <= 0x7a
		? byte - 0x61 + 10
		: byte >= 0x41 && byte <= 0x5a
		? byte - 0x41 + 10
		: null;
	return value !== null && value < radix ? value : null;
}

function segmentsBits(segments: readonly number[]): Ipv6Addr {
	let bits = 0n;
	for (const segment of segments) bits = (bits << 16n) | BigInt(segment);
	return bits;
}

function bytesOf(text: string): number[] {
	return [...new TextEncoder().encode(text)];
}

export function parseIp(bytes: Slice<number>): Result<IpAddr, AddrParseError> {
	const parser = new Parser(arrayOf(bytes));
	return parser.whole(parser.ip(), "Ip");
}

/** `Ipv4Addr::parse_ascii`, which refuses more than fifteen bytes before reading any. */
export function parseIpv4(bytes: Slice<number>): Result<Ipv4Addr, AddrParseError> {
	const read = arrayOf(bytes);
	if (read.length > 15) return { ok: false, error: new AddrParseError("Ipv4") };
	const parser = new Parser(read);
	return parser.whole(parser.ipv4(), "Ipv4");
}

export function parseIpv6(bytes: Slice<number>): Result<Ipv6Addr, AddrParseError> {
	const parser = new Parser(arrayOf(bytes));
	return parser.whole(parser.ipv6(), "Ipv6");
}

export function parseSocket(bytes: Slice<number>): Result<SocketAddr, AddrParseError> {
	const parser = new Parser(arrayOf(bytes));
	return parser.whole(parser.socket(), "Socket");
}

export function parseSocketV4(bytes: Slice<number>): Result<SocketAddrV4, AddrParseError> {
	const parser = new Parser(arrayOf(bytes));
	return parser.whole(parser.socketV4(), "SocketV4");
}

export function parseSocketV6(bytes: Slice<number>): Result<SocketAddrV6, AddrParseError> {
	const parser = new Parser(arrayOf(bytes));
	return parser.whole(parser.socketV6(), "SocketV6");
}

/** Each type's `FromStr`, which parses the text's bytes. */
export const fromStrIp = (text: string) => parseIp(bytesOf(text));
export const fromStrIpv4 = (text: string) => parseIpv4(bytesOf(text));
export const fromStrIpv6 = (text: string) => parseIpv6(bytesOf(text));
export const fromStrSocket = (text: string) => parseSocket(bytesOf(text));
export const fromStrSocketV4 = (text: string) => parseSocketV4(bytesOf(text));
export const fromStrSocketV6 = (text: string) => parseSocketV6(bytesOf(text));
