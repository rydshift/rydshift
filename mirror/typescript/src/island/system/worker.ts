// The worker that holds an island's descriptors. It never waits: each call it is sent is answered
// into the channel of the thread that sent it, which waits on that channel, at once or once the
// event the call needs has come. The program's thread sends to it directly and each thread of
// the island through the broadcast channel it is named for.

import { type Answer, refused } from "./answer.ts";
import { closeDatagram, connectDatagram, bindDatagram, datagramLocalAddress, datagramPeerAddress, receiveDatagram, sendDatagram } from "./datagrams.ts";
import { AF_INET, AF_INET6, AF_UNIX, endpointOf, unixNameOf } from "./addresses.ts";
import {
	adopt, allocate, changeMode, changeOwner, changePathMode, changePathOwner, closeFile, fdstat, fileFilestat, link, makeDirectory, open, pathFilestat, pathSetTimes, prestat, readdir, readFile, readlink,
	readUnseekable, removeDirectory, rename, rootDirectory, seek, setSize, setTimes, symlink, sync, unlink, writeFile, writeUnseekable,
} from "./files.ts";
import { lockEntry } from "./locks.ts";
import { workerThreads } from "./node.ts";
import { getOption, setOption } from "./options.ts";
import { closePair, makePair, pairAddress, receivePair, sendPair, shutdownPair } from "./pairs.ts";
import { closePipe, makePipe, readPipe, writePipe } from "./pipes.ts";
import { signal, spawn, wait } from "./processes.ts";
import { settle } from "./pumps.ts";
import { poll } from "./poll.ts";
import { ANSWERED, asked, type Call, Channel, ERRNO, Errno, FAILED, FdFlags, LENGTH, STATE } from "./protocol.ts";
import { resolve } from "./resolve.ts";
import { accept, bind, bindUnix, closeStream, connect, connectUnix, listen, receive, send, shutdown, streamLocalAddress, streamPeerAddress } from "./streams.ts";
import { DatagramEntry, type Entry, FIRST, type PairEnd, StreamEntry, Table } from "./table.ts";

const SOCK_DGRAM = 5;
const SOCK_STREAM = 6;
const SOCK_NONBLOCK = 0x4000;
const SOCK_CLOEXEC = 0x2000;
const TCP = 6;
const UDP = 17;
const decoder = new TextDecoder();

const table = new Table();
table.entries.set(FIRST, rootDirectory());

function closeEntry(entry: Entry): Answer {
	switch (entry.kind) {
		case "file":
		case "directory":
			return closeFile(entry);
		case "stream":
			return closeStream(entry);
		case "datagram":
			return closeDatagram(entry);
		case "pipe":
			return closePipe(entry);
		case "pair":
			return closePair(entry);
		case "stdio":
			return { errno: Errno.SUCCESS };
	}
}

/**
 * `socket`: a stream or datagram socket of version four or six, or a stream socket of the Unix
 * family, its descriptor. Node has no datagram socket of the Unix family but the ends of a pair.
 */
function socket(family: number, type: number, protocol: number): Answer {
	const kind = type & ~(SOCK_NONBLOCK | SOCK_CLOEXEC);
	const flags = (type & SOCK_NONBLOCK) !== 0 ? FdFlags.NONBLOCK : 0;
	if (family === AF_UNIX) {
		if (kind !== SOCK_STREAM && kind !== SOCK_DGRAM) return refused(Errno.PROTOTYPE);
		if (protocol !== 0 && protocol !== AF_UNIX) return refused(Errno.PROTONOSUPPORT);
		if (kind === SOCK_DGRAM) return refused(Errno.NOTSUP);
		return { errno: Errno.SUCCESS, numbers: [BigInt(table.add(new StreamEntry(family, flags)))] };
	}
	if (family !== AF_INET && family !== AF_INET6) return refused(Errno.AFNOSUPPORT);
	if (kind === SOCK_STREAM && (protocol === 0 || protocol === TCP)) return { errno: Errno.SUCCESS, numbers: [BigInt(table.add(new StreamEntry(family, flags)))] };
	if (kind === SOCK_DGRAM && (protocol === 0 || protocol === UDP)) return { errno: Errno.SUCCESS, numbers: [BigInt(table.add(new DatagramEntry(family, flags)))] };
	if (kind !== SOCK_STREAM && kind !== SOCK_DGRAM) return refused(Errno.PROTOTYPE);
	return refused(Errno.PROTONOSUPPORT);
}

/** `socketpair`: the ends of a connected pair of stream or datagram sockets of the Unix family. */
function pair(family: number, type: number, protocol: number): Answer {
	const kind = type & ~(SOCK_NONBLOCK | SOCK_CLOEXEC);
	if (kind !== SOCK_STREAM && kind !== SOCK_DGRAM) return refused(Errno.PROTOTYPE);
	if (family === AF_UNIX && protocol !== 0 && protocol !== AF_UNIX) return refused(Errno.PROTONOSUPPORT);
	return makePair(table, family, kind === SOCK_DGRAM, (type & SOCK_NONBLOCK) !== 0 ? FdFlags.NONBLOCK : 0);
}

/** What a read of a socket gives: the bytes received, without the sender `recv` gives beside them. */
function received(answer: Answer): Answer {
	if (answer.bytes === undefined) return answer;
	const copied = Number(answer.numbers?.[1] ?? 0n);
	return { ...answer, bytes: answer.bytes.subarray(0, copied) };
}

/** The text a name crosses as, where it is given. */
function textOf(bytes: Uint8Array | null): string | undefined {
	return bytes === null ? undefined : decoder.decode(bytes);
}

function handle(call: Call): Answer | Promise<Answer> {
	switch (call.op) {
		case "prestat":
			return prestat(table.get(call.fd));
		case "open":
			return open(table, call.at, call.path, call.lookup, call.oflags, call.rights, call.fdflags, call.mode);
		case "path_filestat":
			return pathFilestat(table, call.at, call.path, call.lookup);
		case "path_set_times":
			return pathSetTimes(table, call.at, call.path, call.lookup, call.access, call.modify, call.flags);
		case "mkdir":
			return makeDirectory(table, call.at, call.path, call.mode);
		case "chmod":
			return changePathMode(table, call.at, call.path, call.mode, call.follow);
		case "chown":
			return changePathOwner(table, call.at, call.path, call.owner, call.group, call.follow);
		case "rmdir":
			return removeDirectory(table, call.at, call.path);
		case "unlink":
			return unlink(table, call.at, call.path);
		case "rename":
			return rename(table, call.at, call.path, call.to, call.toPath);
		case "link":
			return link(table, call.at, call.path, call.to, call.toPath);
		case "symlink":
			return symlink(table, call.target, call.at, call.path);
		case "readlink":
			return readlink(table, call.at, call.path, call.capacity);
		case "poll":
			return poll(table, call.fds, call.timeout);
		case "socket":
			return socket(call.family, call.type, call.protocol);
		case "resolve":
			return resolve(textOf(call.node), textOf(call.service), call.family, call.type, call.flags, call.capacity);
		case "pipe":
			return makePipe(table, call.flags);
		case "pair":
			return pair(call.family, call.type, call.protocol);
		case "duplicate": {
			const entry = table.get(call.fd);
			return entry === undefined ? refused(Errno.BADF) : { errno: Errno.SUCCESS, numbers: [BigInt(table.add(entry, call.lowest))] };
		}
		case "adopt":
			return adopt(table, call.fd, call.offset, call.reads, call.writes, call.append);
		case "release":
			table.released.add(call.fd);
			return { errno: Errno.SUCCESS };
		case "spawn":
			return spawn(table, call.request, call.streams);
		case "wait":
			return wait(call.id, call.block);
		case "settle":
			return settle();
		case "signal":
			return signal(call.id, call.signal, call.group);
		case "renumber": {
			const moved = table.entries.get(call.from);
			if (moved === undefined || !table.entries.has(call.to)) return refused(Errno.BADF);
			if (call.from === call.to) return { errno: Errno.SUCCESS };
			const replaced = table.remove(call.to);
			if (replaced !== undefined) closeEntry(replaced);
			table.entries.set(call.to, moved);
			table.entries.delete(call.from);
			return { errno: Errno.SUCCESS };
		}
		default:
			return onDescriptor(call);
	}
}

/** A call on one descriptor, by what the descriptor is. */
async function onDescriptor(call: Exclude<Call, { op: "prestat" | "open" | "path_filestat" | "path_set_times" | "mkdir" | "chmod" | "chown" | "rmdir" | "unlink" | "rename" | "link" | "symlink" | "readlink" | "poll" | "socket" | "resolve" | "pipe" | "pair" | "renumber" | "duplicate" | "adopt" | "release" | "spawn" | "wait" | "settle" | "signal" }>): Promise<Answer> {
	const entry = table.get(call.fd);
	if (entry === undefined) return refused(Errno.BADF);
	switch (call.op) {
		case "close": {
			const last = table.remove(call.fd);
			return last === undefined ? { errno: Errno.SUCCESS } : closeEntry(last);
		}
		case "fdstat":
			return fdstat(entry);
		case "set_flags":
			entry.flags = call.flags;
			return { errno: Errno.SUCCESS };
		case "filestat":
			return fileFilestat(entry);
		case "seek":
			return seek(entry, call.offset, call.whence);
		case "tell":
			return seek(entry, 0n, 1);
		case "read":
			if (entry.kind === "file") return entry.seekable || call.at !== null ? readFile(entry, call.capacity, call.at) : readUnseekable(entry.fd, call.capacity);
			if (entry.kind === "stdio" && call.at === null) return readUnseekable(entry.stream, call.capacity);
			if (call.at !== null) return refused(entry.kind === "directory" ? Errno.ISDIR : Errno.SPIPE);
			if (entry.kind === "stream") return receive(entry, call.capacity, 0);
			if (entry.kind === "datagram") return received(await receiveDatagram(entry, call.capacity, 0));
			if (entry.kind === "pipe") return readPipe(entry, call.capacity);
			if (entry.kind === "pair") return received(await receivePair(entry, call.capacity, 0));
			return refused(Errno.ISDIR);
		case "write":
			if (entry.kind === "file") return entry.seekable || call.at !== null ? writeFile(entry, call.data, call.at) : writeUnseekable(entry.fd, call.data);
			if (entry.kind === "stdio" && call.at === null) return writeUnseekable(entry.stream, call.data);
			if (call.at !== null) return refused(entry.kind === "directory" ? Errno.ISDIR : Errno.SPIPE);
			if (entry.kind === "stream") return send(entry, call.data, 0);
			if (entry.kind === "datagram") return sendDatagram(entry, call.data, undefined);
			if (entry.kind === "pipe") return writePipe(entry, call.data);
			if (entry.kind === "pair") return sendPair(entry, call.data, 0, false);
			return refused(Errno.ISDIR);
		case "readdir":
			return entry.kind === "directory" ? readdir(entry, call.capacity, call.cookie) : refused(Errno.NOTDIR);
		case "set_size":
			return entry.kind === "file" ? setSize(entry, call.size) : refused(Errno.INVAL);
		case "fchmod":
			return entry.kind === "file" || entry.kind === "directory" ? changeMode(entry, call.mode) : refused(Errno.INVAL);
		case "fchown":
			return entry.kind === "file" || entry.kind === "directory" ? changeOwner(entry, call.owner, call.group) : refused(Errno.INVAL);
		case "lock":
			return lockEntry(entry, call.operation);
		case "set_times":
			return entry.kind === "file" || entry.kind === "directory" ? setTimes(entry, call.access, call.modify, call.flags) : refused(Errno.INVAL);
		case "allocate":
			return entry.kind === "file" ? allocate(entry, call.offset, call.length) : refused(Errno.SPIPE);
		case "sync":
			return entry.kind === "file" || entry.kind === "directory" ? sync(entry, call.data) : refused(Errno.INVAL);
		default:
			return onSocket(entry, call);
	}
}

/** The calls on a socket. */
type SocketOp = "connect" | "bind" | "listen" | "accept" | "local_address" | "peer_address" | "send" | "receive" | "shutdown" | "get_option" | "set_option";

/** A call on a socket. */
function onSocket(entry: Entry, call: Extract<Call, { op: SocketOp }>): Answer | Promise<Answer> {
	if (entry.kind === "pair") return onPair(entry, call);
	if (entry.kind !== "stream" && entry.kind !== "datagram") return refused(Errno.NOTSOCK);
	switch (call.op) {
		case "connect":
		case "bind": {
			if (entry.family === AF_UNIX && entry.kind === "stream") {
				const name = unixNameOf(call.address);
				if (typeof name === "number") return refused(name);
				if (call.op === "bind") return bindUnix(entry, name);
				return name === undefined ? refused(Errno.INVAL) : connectUnix(entry, name);
			}
			const endpoint = endpointOf(call.address);
			if (typeof endpoint === "number") return refused(endpoint);
			if (endpoint.family !== entry.family) return refused(Errno.AFNOSUPPORT);
			if (call.op === "connect") return entry.kind === "stream" ? connect(entry, endpoint) : connectDatagram(entry, endpoint);
			return entry.kind === "stream" ? bind(entry, endpoint) : bindDatagram(entry, endpoint);
		}
		case "listen":
			return entry.kind === "stream" ? listen(entry, call.backlog) : refused(Errno.NOTSUP);
		case "accept":
			return entry.kind === "stream" ? accept(table, entry, call.flags) : refused(Errno.NOTSUP);
		case "local_address":
			return entry.kind === "stream" ? streamLocalAddress(entry) : datagramLocalAddress(entry);
		case "peer_address":
			return entry.kind === "stream" ? streamPeerAddress(entry) : datagramPeerAddress(entry);
		case "send": {
			if (entry.kind === "stream") return send(entry, call.data, call.flags);
			if (call.address === null) return sendDatagram(entry, call.data, undefined);
			const endpoint = endpointOf(call.address);
			return typeof endpoint === "number" ? refused(endpoint) : sendDatagram(entry, call.data, endpoint);
		}
		case "receive":
			return entry.kind === "stream" ? receive(entry, call.capacity, call.flags) : receiveDatagram(entry, call.capacity, call.flags);
		case "shutdown":
			return entry.kind === "stream" ? shutdown(entry, call.how) : refused(Errno.NOTCONN);
		case "get_option":
			return getOption(entry, call.level, call.name, Number.MAX_SAFE_INTEGER);
		case "set_option":
			return setOption(entry, call.level, call.name, call.value);
	}
}

/**
 * A call on an end of a socket pair, which is connected and stays so: it takes no address of its
 * own, connects to no other, and listens for none.
 */
function onPair(entry: PairEnd, call: Extract<Call, { op: SocketOp }>): Answer | Promise<Answer> {
	switch (call.op) {
		case "connect":
			return refused(Errno.ISCONN);
		case "bind":
			return refused(Errno.NOTSUP);
		case "listen":
		case "accept":
			return refused(Errno.INVAL);
		case "local_address":
		case "peer_address":
			return pairAddress();
		case "send":
			return sendPair(entry, call.data, call.flags, call.address !== null);
		case "receive":
			return receivePair(entry, call.capacity, call.flags);
		case "shutdown":
			return shutdownPair(entry, call.how);
		case "get_option":
			return getOption(entry, call.level, call.name, Number.MAX_SAFE_INTEGER);
		case "set_option":
			return setOption(entry, call.level, call.name, call.value);
	}
}

/** Writes `answer` into the channel at `buffer`, and wakes the thread waiting on it. */
function respond(buffer: SharedArrayBuffer, answer: Answer): undefined {
	const channel = new Channel(buffer);
	const bytes = answer.bytes ?? new Uint8Array();
	if (bytes.length > channel.bytes.length) throw new Error(`an answer of ${bytes.length} bytes does not fit the channel's ${channel.bytes.length}`);
	const numbers = answer.numbers ?? [];
	if (numbers.length > channel.numbers.length) throw new Error(`an answer of ${numbers.length} numbers does not fit the channel's ${channel.numbers.length}`);
	channel.bytes.set(bytes);
	channel.numbers.set(numbers);
	channel.words[ERRNO] = answer.errno;
	channel.words[LENGTH] = bytes.length;
	Atomics.store(channel.words, STATE, ANSWERED);
	Atomics.notify(channel.words, STATE);
	return undefined;
}

/** Tells the thread at `buffer` that the host failed, and why, which it reports as the host's failure. */
function fail(buffer: SharedArrayBuffer, error: unknown): undefined {
	const channel = new Channel(buffer);
	const text = new TextEncoder().encode(error instanceof Error ? (error.stack ?? error.message) : String(error)).subarray(0, channel.bytes.length);
	channel.bytes.set(text);
	channel.words[LENGTH] = text.length;
	Atomics.store(channel.words, STATE, FAILED);
	Atomics.notify(channel.words, STATE);
	return undefined;
}

function serve(data: unknown): undefined {
	const question = asked(data);
	// A call that throws as it starts fails as one that rejects does.
	Promise.resolve(question.call)
		.then(handle)
		.then((answer) => respond(question.channel, answer))
		.catch((error: unknown) => fail(question.channel, error));
	return undefined;
}

const parent = workerThreads()?.parentPort;
if (parent === undefined || parent === null) throw new Error("the worker of an island's descriptors runs as a worker of Node's `worker_threads`");
parent.on("message", (data) => {
	// The first message names the broadcast channel the island's threads send to, and is
	// answered once the worker hears it.
	if (typeof data === "string") {
		new BroadcastChannel(data).onmessage = (event: MessageEvent) => serve(event.data);
		parent.postMessage("listening");
		return;
	}
	serve(data);
});
