// The options of the island's sockets. Each set is kept, as `getsockopt` reads it back, and
// applied to Node's socket where Node has a call for it, at once or once the socket exists. A
// socket of the Unix family has the socket's own level alone, as on Linux.

import { type Answer, gives, hosted, refused, SUCCESS } from "./answer.ts";
import { AF_INET6, AF_UNIX } from "./addresses.ts";
import { HOST_OS } from "../../fs/host.ts";
import { join, leave } from "./multicast.ts";
import { Errno } from "./protocol.ts";
import type { DatagramEntry, PairEnd, StreamEntry } from "./table.ts";

const SOL_SOCKET = 0x7fffffff;
const IPPROTO_IP = 0;
const IPPROTO_TCP = 6;
const IPPROTO_IPV6 = 41;

const SO_REUSEADDR = 2;
const SO_TYPE = 3;
const SO_ERROR = 4;
const SO_BROADCAST = 6;
const SO_SNDBUF = 7;
const SO_RCVBUF = 8;
const SO_KEEPALIVE = 9;
const SO_LINGER = 13;
/** The timeouts, which Rust's `libc` and the island's C headers number apart. */
const SO_RCVTIMEO = 66;
const SO_SNDTIMEO = 67;
const SO_RCVTIMEO_C = 20;
const SO_SNDTIMEO_C = 21;
const SO_ACCEPTCONN = 30;
const SO_PROTOCOL = 38;
const SO_DOMAIN = 39;
const TCP_NODELAY = 1;
const TCP_KEEPIDLE = 4;
const TCP_KEEPINTVL = 5;
const TCP_KEEPCNT = 6;
const IP_TTL = 2;
const IP_MULTICAST_TTL = 33;
const IP_MULTICAST_LOOP = 34;
const IP_ADD_MEMBERSHIP = 35;
const IP_DROP_MEMBERSHIP = 36;
const IPV6_UNICAST_HOPS = 16;
const IPV6_MULTICAST_HOPS = 18;
const IPV6_MULTICAST_LOOP = 19;
const IPV6_ADD_MEMBERSHIP = 20;
const IPV6_DROP_MEMBERSHIP = 21;
const IPV6_V6ONLY = 26;

const SOCK_DGRAM = 5;
const SOCK_STREAM = 6;
const TCP = 6;
const UDP = 17;
const INT_BYTES = 4;
/** A `timeval`: seconds, then microseconds, each 8 bytes. */
const TIMEVAL_BYTES = 16;
/** A `linger`: whether, then how long, each 4 bytes. */
const LINGER_BYTES = 8;

type Socket = StreamEntry | DatagramEntry | PairEnd;

/** Whether `socket` moves a stream of bytes rather than datagrams. */
function streams(socket: Socket): boolean {
	return socket.kind === "pair" ? !socket.pair.datagrams : socket.kind === "stream";
}

/** The protocol `SO_PROTOCOL` gives: TCP's or UDP's, and none of the Unix family. */
function protocolOf(socket: Socket): number {
	if (socket.family === AF_UNIX) return 0;
	return streams(socket) ? TCP : UDP;
}

/** Whether `level` is one `socket` has options of: a Unix socket's own alone. */
function hasLevel(socket: Socket, level: number): boolean {
	return socket.family !== AF_UNIX || level === SOL_SOCKET;
}

/** The key an option is kept by: its level and name, the timeouts by Rust's numbers. */
function keyOf(level: number, name: number): string {
	const canonical = level === SOL_SOCKET && name === SO_RCVTIMEO_C ? SO_RCVTIMEO : level === SOL_SOCKET && name === SO_SNDTIMEO_C ? SO_SNDTIMEO : name;
	return `${level}:${canonical}`;
}

/** The size of the value of each option the host knows, by its key. */
const SIZES = new Map<string, number>([
	[keyOf(SOL_SOCKET, SO_REUSEADDR), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_TYPE), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_ERROR), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_BROADCAST), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_SNDBUF), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_RCVBUF), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_KEEPALIVE), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_LINGER), LINGER_BYTES],
	[keyOf(SOL_SOCKET, SO_RCVTIMEO), TIMEVAL_BYTES],
	[keyOf(SOL_SOCKET, SO_SNDTIMEO), TIMEVAL_BYTES],
	[keyOf(SOL_SOCKET, SO_ACCEPTCONN), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_PROTOCOL), INT_BYTES],
	[keyOf(SOL_SOCKET, SO_DOMAIN), INT_BYTES],
	[keyOf(IPPROTO_TCP, TCP_NODELAY), INT_BYTES],
	[keyOf(IPPROTO_TCP, TCP_KEEPIDLE), INT_BYTES],
	[keyOf(IPPROTO_TCP, TCP_KEEPINTVL), INT_BYTES],
	[keyOf(IPPROTO_TCP, TCP_KEEPCNT), INT_BYTES],
	[keyOf(IPPROTO_IP, IP_TTL), INT_BYTES],
	[keyOf(IPPROTO_IP, IP_MULTICAST_TTL), INT_BYTES],
	[keyOf(IPPROTO_IP, IP_MULTICAST_LOOP), INT_BYTES],
	[keyOf(IPPROTO_IPV6, IPV6_UNICAST_HOPS), INT_BYTES],
	[keyOf(IPPROTO_IPV6, IPV6_MULTICAST_HOPS), INT_BYTES],
	[keyOf(IPPROTO_IPV6, IPV6_MULTICAST_LOOP), INT_BYTES],
	[keyOf(IPPROTO_IPV6, IPV6_V6ONLY), INT_BYTES],
]);

/** The options only the socket itself says, which none sets. */
const READ_ONLY = new Set([keyOf(SOL_SOCKET, SO_TYPE), keyOf(SOL_SOCKET, SO_ERROR), keyOf(SOL_SOCKET, SO_ACCEPTCONN), keyOf(SOL_SOCKET, SO_PROTOCOL), keyOf(SOL_SOCKET, SO_DOMAIN)]);

/** The fewest hops each limit allows, whose most is 255. */
const FEWEST_HOPS = new Map([
	[keyOf(IPPROTO_IP, IP_TTL), 1],
	[keyOf(IPPROTO_IP, IP_MULTICAST_TTL), 0],
	[keyOf(IPPROTO_IPV6, IPV6_UNICAST_HOPS), 0],
	[keyOf(IPPROTO_IPV6, IPV6_MULTICAST_HOPS), 0],
]);
const MOST_HOPS = 255;

function int(value: number): Uint8Array {
	const bytes = new Uint8Array(INT_BYTES);
	new DataView(bytes.buffer).setInt32(0, value, true);
	return bytes;
}

function intOf(value: Uint8Array | undefined): number | undefined {
	if (value === undefined || value.length < INT_BYTES) return undefined;
	return new DataView(value.buffer, value.byteOffset, value.byteLength).getInt32(0, true);
}

/** The value an option has that was never set, as the system gives it. */
function initial(socket: Socket, key: string): Uint8Array {
	const stream = streams(socket);
	const unix = socket.family === AF_UNIX;
	switch (key) {
		case keyOf(SOL_SOCKET, SO_TYPE):
			return int(stream ? SOCK_STREAM : SOCK_DGRAM);
		case keyOf(SOL_SOCKET, SO_ACCEPTCONN):
			return int(socket.kind === "stream" && socket.server !== undefined ? 1 : 0);
		case keyOf(SOL_SOCKET, SO_PROTOCOL):
			return int(protocolOf(socket));
		case keyOf(SOL_SOCKET, SO_DOMAIN):
			return int(socket.family);
		case keyOf(IPPROTO_IP, IP_TTL):
		case keyOf(IPPROTO_IPV6, IPV6_UNICAST_HOPS):
			return int(64);
		case keyOf(IPPROTO_IP, IP_MULTICAST_TTL):
		case keyOf(IPPROTO_IP, IP_MULTICAST_LOOP):
		case keyOf(IPPROTO_IPV6, IPV6_MULTICAST_HOPS):
		case keyOf(IPPROTO_IPV6, IPV6_MULTICAST_LOOP):
			return int(1);
		case keyOf(SOL_SOCKET, SO_SNDBUF):
			return int(stream && !unix ? 16_384 : 212_992);
		case keyOf(SOL_SOCKET, SO_RCVBUF):
			return int(stream && !unix ? 131_072 : 212_992);
		case keyOf(IPPROTO_TCP, TCP_KEEPIDLE):
			return int(7200);
		case keyOf(IPPROTO_TCP, TCP_KEEPINTVL):
			return int(75);
		case keyOf(IPPROTO_TCP, TCP_KEEPCNT):
			return int(9);
		default:
			return new Uint8Array(SIZES.get(key) ?? INT_BYTES);
	}
}

/** `getsockopt`: the value set, or the system's own, as many bytes as `capacity` holds. */
export function getOption(socket: Socket, level: number, name: number, capacity: number): Answer {
	if (!hasLevel(socket, level) || (level === IPPROTO_IPV6 && socket.family !== AF_INET6)) return refused(Errno.NOTSUP);
	const key = keyOf(level, name);
	if (!SIZES.has(key)) return refused(Errno.NOPROTOOPT);
	let value: Uint8Array;
	if (key === keyOf(SOL_SOCKET, SO_ERROR)) {
		value = int(socket.error);
		socket.error = 0;
	} else {
		value = socket.options.get(key) ?? initial(socket, key);
	}
	const given = value.subarray(0, capacity);
	return gives([BigInt(given.length)], Uint8Array.from(given));
}

/** Linux keeps twice the size of a buffer it is set, for its own use, and gives that back. */
function buffered(value: Uint8Array): Uint8Array {
	const size = intOf(value);
	return HOST_OS === "linux" && size !== undefined ? int(size * 2) : value;
}

/** What `value` sets the option `key` of `socket` to, as Linux keeps it, or the error it refuses it with. */
function keptValue(socket: Socket, key: string, value: Uint8Array): Uint8Array | number {
	const given = intOf(value) ?? 0;
	const fewest = FEWEST_HOPS.get(key);
	if (fewest !== undefined) {
		if (streams(socket) && key === keyOf(IPPROTO_IP, IP_MULTICAST_TTL)) return Errno.INVAL;
		if (streams(socket) && key === keyOf(IPPROTO_IPV6, IPV6_MULTICAST_HOPS)) return Errno.NOPROTOOPT;
		if (given === -1) return initial(socket, key);
		return given < fewest || given > MOST_HOPS ? Errno.INVAL : value;
	}
	switch (key) {
		case keyOf(SOL_SOCKET, SO_SNDBUF):
		case keyOf(SOL_SOCKET, SO_RCVBUF):
			return buffered(value);
		case keyOf(IPPROTO_IP, IP_MULTICAST_LOOP):
			return int(given === 0 ? 0 : 1);
		case keyOf(IPPROTO_IPV6, IPV6_MULTICAST_LOOP):
			return given === 0 || given === 1 ? value : Errno.INVAL;
		default:
			return value;
	}
}

/** The option `key` as a group joined or left, or none where it is another. */
function grouped(socket: Socket, key: string, value: Uint8Array): Answer | undefined {
	const v4 = key === keyOf(IPPROTO_IP, IP_ADD_MEMBERSHIP) || key === keyOf(IPPROTO_IP, IP_DROP_MEMBERSHIP);
	const v6 = key === keyOf(IPPROTO_IPV6, IPV6_ADD_MEMBERSHIP) || key === keyOf(IPPROTO_IPV6, IPV6_DROP_MEMBERSHIP);
	if (!v4 && !v6) return undefined;
	if (socket.kind !== "datagram") return refused(Errno.PROTO);
	const joins = key === keyOf(IPPROTO_IP, IP_ADD_MEMBERSHIP) || key === keyOf(IPPROTO_IPV6, IPV6_ADD_MEMBERSHIP);
	return (joins ? join : leave)(socket, v4 ? 4 : 6, value);
}

/** `setsockopt`: kept, and applied to Node's socket where it exists and Node has a call for it. */
export function setOption(socket: Socket, level: number, name: number, value: Uint8Array): Answer {
	if (!hasLevel(socket, level)) return refused(Errno.NOTSUP);
	if (level === IPPROTO_IPV6 && socket.family !== AF_INET6) return refused(Errno.NOPROTOOPT);
	const key = keyOf(level, name);
	const membership = grouped(socket, key, value);
	if (membership !== undefined) return membership;
	const size = SIZES.get(key);
	if (size === undefined) return refused(Errno.NOPROTOOPT);
	if (READ_ONLY.has(key)) return refused(Errno.NOPROTOOPT);
	if (value.length < size) return refused(Errno.INVAL);
	const kept = keptValue(socket, key, Uint8Array.from(value.subarray(0, size)));
	if (typeof kept === "number") return refused(kept);
	const before = socket.options.get(key);
	socket.options.set(key, kept);
	const applied = hosted(() => {
		if (socket.kind === "stream") applyStreamOptions(socket);
		else if (socket.kind === "datagram") applyDatagramOptions(socket);
		return SUCCESS;
	});
	if (applied.errno === Errno.SUCCESS) return applied;
	if (before === undefined) socket.options.delete(key);
	else socket.options.set(key, before);
	return applied;
}

/** Whether the option `key` is set and not zero. */
function enabled(socket: Socket, key: string): boolean {
	const value = intOf(socket.options.get(key));
	return value !== undefined && value !== 0;
}

/** What of a stream socket's options Node's socket takes. */
export function applyStreamOptions(entry: StreamEntry): undefined {
	const socket = entry.socket;
	if (socket === undefined) return undefined;
	socket.setNoDelay(enabled(entry, keyOf(IPPROTO_TCP, TCP_NODELAY)));
	const idle = intOf(entry.options.get(keyOf(IPPROTO_TCP, TCP_KEEPIDLE)));
	socket.setKeepAlive(enabled(entry, keyOf(SOL_SOCKET, SO_KEEPALIVE)), idle === undefined ? 0 : idle * 1000);
	return undefined;
}

/** What of a datagram socket's options Node's socket takes, once it is bound. */
export function applyDatagramOptions(entry: DatagramEntry): undefined {
	const socket = entry.socket;
	if (socket === undefined) return undefined;
	socket.setBroadcast(enabled(entry, keyOf(SOL_SOCKET, SO_BROADCAST)));
	// Node sets the limits of the socket's own version alone.
	const v6 = entry.family === AF_INET6;
	const ttl = intOf(entry.options.get(v6 ? keyOf(IPPROTO_IPV6, IPV6_UNICAST_HOPS) : keyOf(IPPROTO_IP, IP_TTL)));
	if (ttl !== undefined) socket.setTTL(ttl);
	const multicastTtl = intOf(entry.options.get(v6 ? keyOf(IPPROTO_IPV6, IPV6_MULTICAST_HOPS) : keyOf(IPPROTO_IP, IP_MULTICAST_TTL)));
	if (multicastTtl !== undefined) socket.setMulticastTTL(multicastTtl);
	const loops = intOf(entry.options.get(v6 ? keyOf(IPPROTO_IPV6, IPV6_MULTICAST_LOOP) : keyOf(IPPROTO_IP, IP_MULTICAST_LOOP)));
	if (loops !== undefined) socket.setMulticastLoopback(loops !== 0);
	const receive = intOf(entry.options.get(keyOf(SOL_SOCKET, SO_RCVBUF)));
	if (receive !== undefined) socket.setRecvBufferSize(receive);
	const send = intOf(entry.options.get(keyOf(SOL_SOCKET, SO_SNDBUF)));
	if (send !== undefined) socket.setSendBufferSize(send);
	return undefined;
}

/** Whether a datagram socket of `entry` takes an address that others are bound to too. */
export function reusesAddress(entry: Socket): boolean {
	return enabled(entry, keyOf(SOL_SOCKET, SO_REUSEADDR));
}

/** Whether a socket of version six takes only addresses of version six. */
export function v6Only(entry: Socket): boolean {
	return enabled(entry, keyOf(IPPROTO_IPV6, IPV6_V6ONLY));
}

/** The timeout of a socket's receiving or sending, in milliseconds, where one is set. */
export function timeout(entry: Socket, of: "receive" | "send"): number | undefined {
	const value = entry.options.get(keyOf(SOL_SOCKET, of === "receive" ? SO_RCVTIMEO : SO_SNDTIMEO));
	if (value === undefined) return undefined;
	const view = new DataView(value.buffer, value.byteOffset, value.byteLength);
	const milliseconds = Number(view.getBigInt64(0, true)) * 1000 + Number(view.getBigInt64(8, true)) / 1000;
	return milliseconds > 0 ? milliseconds : undefined;
}
