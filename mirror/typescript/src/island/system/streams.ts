// The island's stream sockets, of the internet's families and the Unix family, as Node's `net` runs
// them. Node connects, accepts and moves bytes only by events, so what arrives is held here until
// the island reads it, a socket stops reading while that is more than it holds, and a call that
// blocks waits for the event it needs.

import { type Answer, errnoOf, gives, refused, SUCCESS } from "./answer.ts";
import { AF_UNIX, addressBytes, anyHost, autobound, type Endpoint, nodeAddressBytes, nodeFamily, type UnixName, unnamedBytes, unspecified } from "./addresses.ts";
import { closeServer } from "./unix-names.ts";
import { netModule, type NodeServer, type NodeSocket } from "./node.ts";
import { applyStreamOptions, timeout, v6Only } from "./options.ts";
import { Errno, FdFlags } from "./protocol.ts";
import { StreamEntry, type Table, until } from "./table.ts";

/** The most bytes a socket holds unread, or unsent, before it waits for the island. */
export const HELD = 65_536;
/** How `shutdown` is asked to shut a socket's reading and writing. */
const SHUT_RD = 1;
const SHUT_WR = 2;
/** What a call of `recv` and `send` asks. */
export const MSG_PEEK = 0x2;
export const MSG_DONTWAIT = 0x40;
export const MSG_WAITALL = 0x100;
export const MSG_TRUNC = 0x20;

/** Whether a call on `entry` with `flags` returns rather than wait. */
export function nonblocking(entry: { flags: number }, flags = 0): boolean {
	return (entry.flags & FdFlags.NONBLOCK) !== 0 || (flags & MSG_DONTWAIT) !== 0;
}

/** Whether reading `entry` returns at once: bytes, the end, or an error. */
export function streamReadable(entry: StreamEntry): boolean {
	if (entry.server !== undefined) return entry.accepted.length > 0 || entry.error !== 0;
	return entry.receivedBytes > 0 || entry.ended || entry.readShut || entry.error !== 0;
}

/** Whether writing `entry` returns at once. */
export function streamWritable(entry: StreamEntry): boolean {
	if (entry.error !== 0 || entry.writeShut) return true;
	if (entry.socket === undefined || entry.connecting) return false;
	return entry.socket.writableLength < HELD;
}

/** Hears `socket`, which `entry` holds: what arrives, its end, and what fails. */
export function adopt(entry: StreamEntry, socket: NodeSocket): undefined {
	entry.socket = socket;
	socket.on("data", (data) => {
		if (entry.readShut) return;
		entry.received.push(Uint8Array.from(data));
		entry.receivedBytes += data.length;
		if (entry.receivedBytes >= HELD) socket.pause();
		entry.changed();
	});
	socket.on("end", () => {
		entry.ended = true;
		entry.changed();
	});
	socket.on("connect", () => {
		entry.connecting = false;
		entry.changed();
	});
	socket.on("drain", () => entry.changed());
	socket.on("error", (error) => {
		entry.error = errnoOf(error);
		entry.connecting = false;
		entry.changed();
	});
	socket.on("close", () => {
		entry.ended = true;
		entry.changed();
	});
	applyStreamOptions(entry);
	return undefined;
}

/** `connect`: started, and waited for unless the socket does not block. */
export async function connect(entry: StreamEntry, endpoint: Endpoint): Promise<Answer> {
	if (entry.server !== undefined) return refused(Errno.INVAL);
	if (entry.socket !== undefined) return refused(entry.connecting ? Errno.ALREADY : Errno.ISCONN);
	const socket = new (netModule().Socket)({ allowHalfOpen: true });
	entry.connecting = true;
	adopt(entry, socket);
	socket.connect({
		port: endpoint.port,
		host: endpoint.host,
		family: nodeFamily(entry.family),
		...(entry.bound === undefined ? {} : { localAddress: entry.bound.host, localPort: entry.bound.port }),
	});
	if (nonblocking(entry)) return refused(Errno.INPROGRESS);
	await until([entry], () => !entry.connecting);
	return takeError(entry) ?? SUCCESS;
}

/**
 * `connect` of a Unix socket to the listener of `name`. Node connects no socket with a name of its
 * own, which one that was bound has: that is unsupported.
 */
export async function connectUnix(entry: StreamEntry, name: UnixName): Promise<Answer> {
	if (entry.server !== undefined) return refused(Errno.INVAL);
	if (entry.socket !== undefined) return refused(entry.connecting ? Errno.ALREADY : Errno.ISCONN);
	if (entry.name !== undefined) return refused(Errno.NOTSUP);
	const socket = new (netModule().Socket)({ allowHalfOpen: true });
	entry.connecting = true;
	entry.peerName = name;
	adopt(entry, socket);
	socket.connect({ path: name.path });
	if (nonblocking(entry)) return refused(Errno.INPROGRESS);
	await until([entry], () => !entry.connecting);
	return takeError(entry) ?? SUCCESS;
}

/** The error the socket met, which reading it clears, as `SO_ERROR` does. */
export function takeError(entry: { error: number }): Answer | undefined {
	if (entry.error === 0) return undefined;
	const error = entry.error;
	entry.error = 0;
	return refused(error);
}

/** `bind`: the address held for the connection or the listener that takes it. */
export function bind(entry: StreamEntry, endpoint: Endpoint): Answer {
	if (entry.bound !== undefined || entry.name !== undefined || entry.socket !== undefined || entry.server !== undefined) return refused(Errno.INVAL);
	entry.bound = { host: endpoint.host, port: endpoint.port };
	return SUCCESS;
}

/** `bind` of a Unix socket: the name held for its listener, or one of Linux's own where it gives none. */
export function bindUnix(entry: StreamEntry, name: UnixName | undefined): Answer {
	if (entry.name !== undefined || entry.socket !== undefined || entry.server !== undefined) return refused(Errno.INVAL);
	entry.name = name ?? autobound();
	return SUCCESS;
}

/** `listen`: a server on the address or name bound, or on any, which is listening once this returns. */
export function listen(entry: StreamEntry, backlog: number): Answer | Promise<Answer> {
	if (entry.server !== undefined) return SUCCESS;
	if (entry.socket !== undefined) return refused(Errno.INVAL);
	const queued = Math.max(backlog, 1);
	if (entry.family === AF_UNIX) {
		const name = entry.name ?? autobound();
		entry.name = name;
		return listening(entry, (server) => server.listen({ path: name.path, backlog: queued, exclusive: true }));
	}
	const bound = entry.bound ?? { host: anyHost(entry.family), port: 0 };
	return listening(entry, (server) => server.listen({ port: bound.port, host: bound.host, backlog: queued, exclusive: true, ipv6Only: v6Only(entry) }));
}

/** A server of `entry`, listening once this returns, as `listen` starts it. */
async function listening(entry: StreamEntry, listen: (server: NodeServer) => NodeServer): Promise<Answer> {
	const server = netModule().createServer({ allowHalfOpen: true, pauseOnConnect: true });
	let listening = false;
	server.on("connection", (socket) => {
		entry.accepted.push(socket);
		entry.changed();
	});
	server.on("listening", () => {
		listening = true;
		entry.changed();
	});
	server.on("error", (error) => {
		entry.error = errnoOf(error);
		entry.changed();
	});
	entry.server = server;
	listen(server);
	await until([entry], () => listening || entry.error !== 0);
	const failed = takeError(entry);
	if (failed !== undefined) {
		entry.server = undefined;
		server.close();
		return failed;
	}
	return SUCCESS;
}

/** `accept4`: the next connection, waited for unless the listener does not block, and its peer. */
export async function accept(table: Table, entry: StreamEntry, flags: number): Promise<Answer> {
	if (entry.server === undefined) return refused(Errno.INVAL);
	if (entry.accepted.length === 0 && nonblocking(entry)) return refused(Errno.AGAIN);
	await until([entry], () => entry.accepted.length > 0 || entry.error !== 0);
	const failed = takeError(entry);
	if (failed !== undefined) return failed;
	const socket = entry.accepted.shift();
	if (socket === undefined) return refused(Errno.AGAIN);
	const accepted = new StreamEntry(entry.family, (flags & 0x4000) !== 0 ? FdFlags.NONBLOCK : 0);
	accepted.name = entry.name;
	for (const [key, value] of entry.options) accepted.options.set(key, value);
	adopt(accepted, socket);
	socket.resume();
	const fd = table.add(accepted);
	return gives([BigInt(fd)], peerBytes(accepted, socket));
}

/** The address of the peer of `socket`: a Unix socket's is the name it connected to, or none. */
function peerBytes(entry: StreamEntry, socket: NodeSocket): Uint8Array {
	if (entry.family === AF_UNIX) return entry.peerName?.bytes ?? unnamedBytes();
	const host = socket.remoteAddress;
	const port = socket.remotePort;
	return host === undefined || port === undefined ? unspecified(entry.family) : addressBytes(entry.family, host, port);
}

export function streamLocalAddress(entry: StreamEntry): Answer {
	if (entry.family === AF_UNIX) return gives([], entry.name?.bytes ?? unnamedBytes());
	if (entry.server !== undefined) return gives([], nodeAddressBytes(entry.family, entry.server.address()));
	if (entry.socket !== undefined && !entry.connecting) return gives([], nodeAddressBytes(entry.family, entry.socket.address()));
	if (entry.bound !== undefined) return gives([], addressBytes(entry.family, entry.bound.host, entry.bound.port));
	return gives([], unspecified(entry.family));
}

export function streamPeerAddress(entry: StreamEntry): Answer {
	if (entry.socket === undefined || entry.connecting || (entry.family !== AF_UNIX && entry.socket.remoteAddress === undefined)) return refused(Errno.NOTCONN);
	return gives([], peerBytes(entry, entry.socket));
}

/** Takes up to `capacity` bytes of what arrived, or looks at them where `peek`. */
function taken(entry: StreamEntry, capacity: number, peek: boolean): Uint8Array {
	const out = new Uint8Array(Math.min(capacity, entry.receivedBytes));
	let filled = 0;
	let index = 0;
	while (filled < out.length) {
		const chunk = entry.received[index];
		if (chunk === undefined) break;
		const used = Math.min(chunk.length, out.length - filled);
		out.set(chunk.subarray(0, used), filled);
		filled += used;
		if (peek) index += 1;
		else if (used === chunk.length) entry.received.shift();
		else entry.received[0] = chunk.subarray(used);
	}
	if (!peek) {
		entry.receivedBytes -= filled;
		if (entry.receivedBytes < HELD) entry.socket?.resume();
	}
	return out;
}

/**
 * `recv` of a stream: bytes once there are any, 0 at the end, or the error the socket met, waited
 * for unless it does not block, as long as its timeout of reading allows. Its length is given
 * twice, as a datagram's is, and no address, which a connected stream does not say.
 */
export async function receive(entry: StreamEntry, capacity: number, flags: number): Promise<Answer> {
	if (entry.server !== undefined || (entry.socket === undefined && !entry.readShut)) return refused(Errno.NOTCONN);
	if (capacity === 0) return gives([0n, 0n]);
	const wanted = (flags & MSG_WAITALL) !== 0 && (flags & MSG_PEEK) === 0 ? capacity : 1;
	const ready = (): boolean => entry.receivedBytes >= wanted || entry.ended || entry.readShut || entry.error !== 0;
	// A timeout of reading, or a socket that does not block, gives what arrived, or `EAGAIN`.
	if (!ready() && (nonblocking(entry, flags) || !(await until([entry], ready, timeout(entry, "receive")))) && entry.receivedBytes === 0) {
		return refused(Errno.AGAIN);
	}
	if (entry.receivedBytes > 0) {
		const data = taken(entry, capacity, (flags & MSG_PEEK) !== 0);
		return gives([BigInt(data.length), BigInt(data.length)], data);
	}
	return takeError(entry) ?? gives([0n, 0n]);
}

/** `send` of a stream: Node takes every byte, and a socket that blocks waits while it holds too many unsent. */
export async function send(entry: StreamEntry, data: Uint8Array, flags: number): Promise<Answer> {
	const failed = takeError(entry);
	if (failed !== undefined) return failed;
	if (entry.writeShut) return refused(Errno.PIPE);
	const socket = entry.socket;
	if (socket === undefined || entry.server !== undefined) return refused(Errno.NOTCONN);
	if (entry.connecting) return refused(Errno.AGAIN);
	if (socket.writableLength >= HELD) {
		if (nonblocking(entry, flags)) return refused(Errno.AGAIN);
		if (!(await until([entry], () => streamWritable(entry), timeout(entry, "send")))) return refused(Errno.AGAIN);
		const met = takeError(entry);
		if (met !== undefined) return met;
	}
	socket.write(Uint8Array.from(data));
	return gives([BigInt(data.length)]);
}

export function shutdown(entry: StreamEntry, how: number): Answer {
	if (how < SHUT_RD || how > (SHUT_RD | SHUT_WR)) return refused(Errno.INVAL);
	const socket = entry.socket;
	if (socket === undefined || entry.connecting) return refused(Errno.NOTCONN);
	if ((how & SHUT_RD) !== 0) {
		entry.readShut = true;
		entry.received.length = 0;
		entry.receivedBytes = 0;
		socket.resume();
	}
	if ((how & SHUT_WR) !== 0 && !entry.writeShut) {
		entry.writeShut = true;
		socket.end();
	}
	entry.changed();
	return SUCCESS;
}

export function closeStream(entry: StreamEntry): Answer {
	entry.socket?.destroy();
	if (entry.server !== undefined) closeServer(entry.server, entry.family === AF_UNIX ? entry.name : undefined);
	for (const socket of entry.accepted) socket.destroy();
	entry.accepted.length = 0;
	entry.changed();
	return SUCCESS;
}
