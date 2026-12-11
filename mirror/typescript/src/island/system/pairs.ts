// The island's socket pairs, which the host keeps both ends of, as it keeps pipes: Node makes no
// pair of sockets. A stream pair moves bytes each way, a datagram pair whole datagrams, each end
// reads the end of what it is sent once its peer shut its writing or closed, and each holds as
// much as Linux's Unix sockets do.

import { type Answer, gives, refused, SUCCESS } from "./answer.ts";
import { AF_INET, AF_INET6, AF_UNIX, unnamedBytes } from "./addresses.ts";
import type { NodeReadable, NodeWritable } from "./node.ts";
import { timeout } from "./options.ts";
import { Errno } from "./protocol.ts";
import { MSG_PEEK, MSG_TRUNC, MSG_WAITALL, nonblocking, takeError } from "./streams.ts";
import { PairEnd, type PairQueue, type PairSide, SocketPair, type Table, until } from "./table.ts";

/** The bytes one end of a pair holds unread, Linux's buffer of a Unix socket. */
export const PAIR_CAPACITY = 212_992;
/** How `shutdown` is asked to shut a socket's reading and writing. */
const SHUT_RD = 1;
const SHUT_WR = 2;

function peerOf(side: PairSide): PairSide {
	return side === 0 ? 1 : 0;
}

/** What `end` is sent. */
function inbox(end: PairEnd): PairQueue {
	return end.pair.queues[end.side];
}

/** What `end` sends. */
function outbox(end: PairEnd): PairQueue {
	return end.pair.queues[peerOf(end.side)];
}

/** Whether the peer of `end` takes nothing more: it closed, or shut its reading. */
function peerGone(end: PairEnd): boolean {
	const peer = peerOf(end.side);
	return end.pair.holders[peer] === 0 || end.pair.readShut[peer];
}

/**
 * `socketpair`: the two ends of a new pair, each with `flags`. Only the Unix family has pairs, as
 * on Linux, whose internet families refuse to make one.
 */
export function makePair(table: Table, family: number, datagrams: boolean, flags: number): Answer {
	if (family === AF_INET || family === AF_INET6) return refused(Errno.NOTSUP);
	if (family !== AF_UNIX) return refused(Errno.AFNOSUPPORT);
	const pair = new SocketPair(datagrams);
	const first = table.add(new PairEnd(pair, 0, family, flags));
	const second = table.add(new PairEnd(pair, 1, family, flags));
	return gives([BigInt(first), BigInt(second)]);
}

/** Whether reading `end` returns at once: what it was sent, its end, or an error. */
export function pairReadable(end: PairEnd): boolean {
	const queue = inbox(end);
	return queue.chunks.length > 0 || queue.ended || end.pair.readShut[end.side] || end.error !== 0;
}

/** Whether writing `end` returns at once. */
export function pairWritable(end: PairEnd): boolean {
	const queue = outbox(end);
	return queue.ended || peerGone(end) || queue.size < PAIR_CAPACITY;
}

/** The bytes reading `end` gives at once: what a stream holds, or a datagram's whole. */
export function pairWaiting(end: PairEnd): number {
	const queue = inbox(end);
	return end.pair.datagrams ? (queue.chunks[0]?.length ?? 0) : queue.size;
}

/** Whether a poll of `end` hears that its peer is gone. */
export function pairHungUp(end: PairEnd): boolean {
	return end.pair.holders[peerOf(end.side)] === 0;
}

/** The bytes `end` was sent that `capacity` holds, of a stream, taken unless `peek`. */
function streamTaken(queue: PairQueue, capacity: number, peek: boolean): Uint8Array {
	const out = new Uint8Array(Math.min(capacity, queue.size));
	let filled = 0;
	let index = 0;
	while (filled < out.length) {
		const chunk = queue.chunks[peek ? index : 0];
		if (chunk === undefined) break;
		const used = Math.min(chunk.length, out.length - filled);
		out.set(chunk.subarray(0, used), filled);
		filled += used;
		if (peek) index += 1;
		else if (used === chunk.length) queue.chunks.shift();
		else queue.chunks[0] = chunk.subarray(used);
	}
	if (!peek) queue.size -= filled;
	return out;
}

/**
 * `recv` of a pair's end: what it was sent once there is any, a datagram cut to `capacity`, or
 * the end once its peer sent no more, waited for unless it does not block, as long as its timeout
 * of reading allows. Its sender is unnamed, as a pair's is.
 */
export async function receivePair(end: PairEnd, capacity: number, flags: number): Promise<Answer> {
	const queue = inbox(end);
	const wanted = !end.pair.datagrams && (flags & MSG_WAITALL) !== 0 && (flags & MSG_PEEK) === 0 ? Math.max(capacity, 1) : 1;
	const ready = (): boolean =>
		queue.size >= wanted || (end.pair.datagrams && queue.chunks.length > 0) || queue.ended || end.pair.readShut[end.side] || end.error !== 0;
	if (!ready() && (nonblocking(end, flags) || !(await until([end.pair], ready, timeout(end, "receive")))) && queue.chunks.length === 0) {
		return refused(Errno.AGAIN);
	}
	const failed = takeError(end);
	if (failed !== undefined) return failed;
	const peek = (flags & MSG_PEEK) !== 0;
	let data: Uint8Array;
	let reported: number;
	if (end.pair.datagrams) {
		const datagram = peek ? queue.chunks[0] : queue.chunks.shift();
		if (datagram === undefined) return gives([0n, 0n], unnamedBytes());
		if (!peek) queue.size -= datagram.length;
		data = datagram.subarray(0, capacity);
		reported = (flags & MSG_TRUNC) !== 0 ? datagram.length : data.length;
	} else {
		data = streamTaken(queue, capacity, peek);
		reported = data.length;
	}
	end.pair.changed();
	const address = unnamedBytes();
	const bytes = new Uint8Array(data.length + address.length);
	bytes.set(data);
	bytes.set(address, data.length);
	return gives([BigInt(reported), BigInt(data.length)], bytes);
}

/**
 * `send` of a pair's end: a stream's bytes as they fit, waited for where it blocks; a datagram
 * whole, once there is room for it. A peer that closed or shut its reading refuses it as Linux
 * does: a stream with `EPIPE`, a datagram with `ECONNREFUSED`. An address is refused, as a
 * connected socket refuses one.
 */
export async function sendPair(end: PairEnd, data: Uint8Array, flags: number, addressed: boolean): Promise<Answer> {
	if (addressed) return refused(Errno.ISCONN);
	const queue = outbox(end);
	if (queue.ended) return refused(Errno.PIPE);
	if (end.pair.datagrams && data.length > PAIR_CAPACITY) return refused(Errno.MSGSIZE);
	const gone = end.pair.datagrams ? Errno.CONNREFUSED : Errno.PIPE;
	let sent = 0;
	do {
		if (peerGone(end)) return sent > 0 ? gives([BigInt(sent)]) : refused(gone);
		const room = PAIR_CAPACITY - queue.size;
		if (end.pair.datagrams ? room < data.length : room === 0) {
			if (nonblocking(end, flags)) return sent > 0 ? gives([BigInt(sent)]) : refused(Errno.AGAIN);
			const roomy = (): boolean => peerGone(end) || PAIR_CAPACITY - queue.size >= (end.pair.datagrams ? data.length : 1);
			if (!(await until([end.pair], roomy, timeout(end, "send")))) return sent > 0 ? gives([BigInt(sent)]) : refused(Errno.AGAIN);
			continue;
		}
		const part = Uint8Array.from(end.pair.datagrams ? data : data.subarray(sent, sent + room));
		queue.chunks.push(part);
		queue.size += part.length;
		sent += part.length;
		end.pair.changed();
	} while (sent < data.length);
	return gives([BigInt(sent)]);
}

/** `shutdown` of a pair's end: its reading gives the end once it read what it was sent, and its
 * peer's reading gives the end where it shut its writing. */
export function shutdownPair(end: PairEnd, how: number): Answer {
	if (how < SHUT_RD || how > (SHUT_RD | SHUT_WR)) return refused(Errno.INVAL);
	if ((how & SHUT_RD) !== 0) end.pair.readShut[end.side] = true;
	if ((how & SHUT_WR) !== 0) outbox(end).ended = true;
	end.pair.changed();
	return SUCCESS;
}

/** Lets go of one holder of `end`; once none holds it, its peer reads its end. */
function released(end: PairEnd): undefined {
	end.pair.holders[end.side] -= 1;
	if (end.pair.holders[end.side] === 0) outbox(end).ended = true;
	end.pair.changed();
	return undefined;
}

/** Closes a pair's end. */
export function closePair(end: PairEnd): Answer {
	released(end);
	return SUCCESS;
}

/** The address of either end of a pair, and of its peer: unnamed. */
export function pairAddress(): Answer {
	return gives([], unnamedBytes());
}

/** Moves what `end` is sent into a child's standard input, which holds the end while it reads. */
export function pairIn(end: PairEnd, stdin: NodeWritable): undefined {
	const queue = inbox(end);
	end.pair.holders[end.side] += 1;
	let draining = false;
	let done = false;
	const finish = (): undefined => {
		if (done) return undefined;
		done = true;
		end.pair.watchers.delete(move);
		return released(end);
	};
	const move = (): undefined => {
		if (done || draining) return undefined;
		let moved = false;
		for (let chunk = queue.chunks.shift(); chunk !== undefined; chunk = queue.chunks.shift()) {
			queue.size -= chunk.length;
			moved = true;
			if (!stdin.write(chunk)) {
				draining = true;
				break;
			}
		}
		if (queue.ended && queue.chunks.length === 0 && !draining) {
			stdin.end();
			finish();
		} else if (moved) end.pair.changed();
		return undefined;
	};
	stdin.on("drain", () => {
		draining = false;
		move();
	});
	// The child closed its input: it reads no more of what the end is sent.
	stdin.on("error", () => finish());
	end.pair.watchers.add(move);
	move();
	return undefined;
}

/** Moves what a child writes to `stream` into what `end` sends, which the child holds while it writes. */
export function pairOut(end: PairEnd, stream: NodeReadable): undefined {
	const queue = outbox(end);
	end.pair.holders[end.side] += 1;
	let paused = false;
	let done = false;
	const finish = (): undefined => {
		if (done) return undefined;
		done = true;
		end.pair.watchers.delete(watch);
		return released(end);
	};
	const watch = (): undefined => {
		if (done) return undefined;
		// The peer takes nothing more: the child's next write fails, as one to a closed socket does.
		if (peerGone(end)) {
			stream.destroy();
			finish();
		} else if (paused && queue.size < PAIR_CAPACITY) {
			paused = false;
			stream.resume();
		}
		return undefined;
	};
	stream.on("data", (data) => {
		if (done) return;
		const chunk = Uint8Array.from(data);
		queue.chunks.push(chunk);
		queue.size += chunk.length;
		if (queue.size >= PAIR_CAPACITY) {
			paused = true;
			stream.pause();
		}
		end.pair.changed();
	});
	stream.on("end", finish);
	stream.on("close", finish);
	stream.on("error", () => finish());
	end.pair.watchers.add(watch);
	return undefined;
}
