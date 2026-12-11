// `poll_oneoff`: waits until the first of the clocks subscribed to is due, or until one of the
// descriptors subscribed to can be read or written. The standard streams are always ready; the
// other descriptors are the worker's, which waits for them.

import { buffer, place } from "../memory.ts";
import { ask, guarded, type Reach } from "./imports.ts";
import { Errno, type Readiness } from "./protocol.ts";
import { EVENT_BYTES } from "./poll.ts";

// A subscription, and the event it is answered with.
const SUBSCRIPTION_SIZE = 48;
const EVENT_SIZE = 32;
const TAG = 8;
const CLOCK = 0;
const FD_READ = 1;
const FD_WRITE = 2;
const CLOCK_ID = 16;
const CLOCK_TIMEOUT = 24;
const CLOCK_FLAGS = 40;
const FD = 16;
const ABSOLUTE_TIME = 1;
const EVENT_ERROR = 8;
const EVENT_TYPE = 10;
const EVENT_BYTES_AT = 16;
const EVENT_FLAGS = 24;
const SIZE_BYTES = 8;

/** What a thread's host gives `poll_oneoff`: the clocks it reads, its way of sleeping, and which
 * descriptors are the standard streams it holds. */
export interface Clocks {
	isStream(fd: number): boolean;
	/** What the clock `clock` reads, in nanoseconds, or nothing for one the host has not. */
	now(clock: number): bigint | undefined;
	/** Sleeps `nanoseconds`; false where the thread may not wait. */
	sleep(nanoseconds: bigint): boolean;
}

interface Answer {
	readonly index: number;
	readonly error: number;
	readonly bytes: bigint;
	readonly flags: number;
}

export function pollOneoff(reach: Reach, clocks: Clocks, subscriptionsAt: bigint, eventsAt: bigint, countGiven: bigint, eventCountAt: bigint): number {
	return guarded(reach, () => {
		const subscriptions = place(subscriptionsAt);
		const events = place(eventsAt);
		const count = place(countGiven);
		const eventCount = place(eventCountAt);
		if (count === 0) return Errno.INVAL;
		const view = (): DataView => new DataView(buffer(reach.memory(), Math.max(subscriptions + count * SUBSCRIPTION_SIZE, events + count * EVENT_SIZE, eventCount + SIZE_BYTES)));
		let memoryView = view();
		const due = new Map<number, bigint>();
		const descriptors: Readiness[] = [];
		const answered: Answer[] = [];
		for (let index = 0; index < count; index += 1) {
			const at = subscriptions + index * SUBSCRIPTION_SIZE;
			const tag = memoryView.getUint8(at + TAG);
			if (tag === CLOCK) {
				const current = clocks.now(memoryView.getUint32(at + CLOCK_ID, true));
				if (current === undefined) {
					answered.push({ index, error: Errno.INVAL, bytes: 0n, flags: 0 });
					continue;
				}
				const timeout = memoryView.getBigUint64(at + CLOCK_TIMEOUT, true);
				const absolute = (memoryView.getUint16(at + CLOCK_FLAGS, true) & ABSOLUTE_TIME) !== 0;
				due.set(index, absolute ? timeout - current : timeout);
			} else if (tag === FD_READ || tag === FD_WRITE) {
				const fd = memoryView.getUint32(at + FD, true);
				// A standard stream is the program's, which always takes a read or a write.
				if (clocks.isStream(fd)) answered.push({ index, error: Errno.SUCCESS, bytes: 0n, flags: 0 });
				else descriptors.push({ index, fd, write: tag === FD_WRITE });
			} else {
				answered.push({ index, error: Errno.INVAL, bytes: 0n, flags: 0 });
			}
		}
		const first = due.size === 0 ? undefined : [...due.values()].reduce((least, left) => (left < least ? left : least));
		if (answered.length === 0) {
			if (descriptors.length > 0) {
				const timeout = first === undefined ? null : first > 0n ? first : 0n;
				const polled = ask(reach, { op: "poll", fds: descriptors, timeout }, descriptors.length * EVENT_BYTES);
				if (polled.errno !== Errno.SUCCESS) return polled.errno;
				const read = new DataView(polled.bytes.buffer, polled.bytes.byteOffset, polled.bytes.byteLength);
				for (let at = 0; at < polled.bytes.length; at += EVENT_BYTES) {
					answered.push({ index: read.getUint32(at, true), error: read.getUint16(at + 4, true), flags: read.getUint16(at + 6, true), bytes: read.getBigUint64(at + 8, true) });
				}
			} else if (first !== undefined && first > 0n && !clocks.sleep(first)) {
				return Errno.NOTSUP;
			}
			// Where no descriptor was ready, the earliest clock is due.
			if (answered.length === 0 && first !== undefined) {
				for (const [index, left] of due) if (left <= first) answered.push({ index, error: Errno.SUCCESS, bytes: 0n, flags: 0 });
			}
		}
		memoryView = view();
		answered.forEach(({ index, error, bytes, flags }, written) => {
			const at = events + written * EVENT_SIZE;
			const subscription = subscriptions + index * SUBSCRIPTION_SIZE;
			memoryView.setBigUint64(at, memoryView.getBigUint64(subscription, true), true);
			memoryView.setUint16(at + EVENT_ERROR, error, true);
			memoryView.setUint8(at + EVENT_TYPE, memoryView.getUint8(subscription + TAG));
			memoryView.setBigUint64(at + EVENT_BYTES_AT, bytes, true);
			memoryView.setUint16(at + EVENT_FLAGS, flags, true);
		});
		memoryView.setBigUint64(eventCount, BigInt(answered.length), true);
		return Errno.SUCCESS;
	});
}
