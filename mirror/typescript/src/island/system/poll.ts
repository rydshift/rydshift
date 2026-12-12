// `poll_oneoff` of descriptors: the subscriptions that are ready, waited for until one is or
// until the earliest clock subscribed to is due.

import { type Answer, gives } from "./answer.ts";
import { datagramReadable } from "./datagrams.ts";
import { pairHungUp, pairReadable, pairWaiting, pairWritable } from "./pairs.ts";
import { pipeReadable, pipeWritable } from "./pipes.ts";
import { Errno } from "./protocol.ts";
import type { Readiness } from "./protocol.ts";
import { streamReadable, streamWritable } from "./streams.ts";
import { type Table, until, type Watched, watchedOf } from "./table.ts";

/** An event: the subscription's index, its error, its flags, then the bytes it has, 16 bytes. */
export const EVENT_BYTES = 16;
/** That the peer hung up: nothing more is read. */
const HANGUP = 1;
const NANOSECONDS_PER_MILLISECOND = 1_000_000n;

interface Event {
	readonly index: number;
	readonly errno: number;
	readonly flags: number;
	readonly bytes: bigint;
}

/** The event of `subscription`, where it is ready. */
function event(table: Table, subscription: Readiness): Event | undefined {
	const { index, write } = subscription;
	const entry = table.get(subscription.fd);
	if (entry === undefined) return { index, errno: Errno.BADF, flags: 0, bytes: 0n };
	switch (entry.kind) {
		case "file":
		case "directory":
		case "stdio":
			return { index, errno: Errno.SUCCESS, flags: 0, bytes: 0n };
		case "stream":
			// A socket that failed, as a connection that was refused, hung up as Linux has it.
			if (write) return streamWritable(entry) ? { index, errno: Errno.SUCCESS, flags: entry.error !== 0 ? HANGUP : 0, bytes: 0n } : undefined;
			return streamReadable(entry) ? { index, errno: Errno.SUCCESS, flags: entry.ended || entry.error !== 0 ? HANGUP : 0, bytes: BigInt(entry.receivedBytes) } : undefined;
		case "datagram":
			if (write) return { index, errno: Errno.SUCCESS, flags: 0, bytes: 0n };
			return datagramReadable(entry) ? { index, errno: Errno.SUCCESS, flags: 0, bytes: BigInt(entry.received[0]?.data.length ?? 0) } : undefined;
		case "pair":
			if (write) return pairWritable(entry) ? { index, errno: Errno.SUCCESS, flags: pairHungUp(entry) ? HANGUP : 0, bytes: 0n } : undefined;
			return pairReadable(entry) ? { index, errno: Errno.SUCCESS, flags: pairHungUp(entry) ? HANGUP : 0, bytes: BigInt(pairWaiting(entry)) } : undefined;
		case "pipe":
			if (write) return pipeWritable(entry) ? { index, errno: Errno.SUCCESS, flags: entry.pipe.readers === 0 ? HANGUP : 0, bytes: 0n } : undefined;
			return pipeReadable(entry) ? { index, errno: Errno.SUCCESS, flags: entry.pipe.writers === 0 ? HANGUP : 0, bytes: BigInt(entry.pipe.size) } : undefined;
	}
}

function events(table: Table, subscriptions: readonly Readiness[]): Event[] {
	const found: Event[] = [];
	for (const subscription of subscriptions) {
		const ready = event(table, subscription);
		if (ready !== undefined) found.push(ready);
	}
	return found;
}

/**
 * The events of `subscriptions` that are ready, waited for up to `timeout` nanoseconds, or for
 * ever where there is none: none ready means the clock is due.
 */
export async function poll(table: Table, subscriptions: readonly Readiness[], timeout: bigint | null): Promise<Answer> {
	let found = events(table, subscriptions);
	if (found.length === 0 && timeout !== 0n) {
		const watched: Watched[] = [];
		for (const subscription of subscriptions) {
			const entry = table.get(subscription.fd);
			if (entry !== undefined) watched.push(watchedOf(entry));
		}
		const milliseconds = timeout === null ? undefined : Number((timeout + NANOSECONDS_PER_MILLISECOND - 1n) / NANOSECONDS_PER_MILLISECOND);
		await until(watched, () => events(table, subscriptions).length > 0, milliseconds);
		found = events(table, subscriptions);
	}
	const bytes = new Uint8Array(found.length * EVENT_BYTES);
	const view = new DataView(bytes.buffer);
	found.forEach((ready, at) => {
		const base = at * EVENT_BYTES;
		view.setUint32(base, ready.index, true);
		view.setUint16(base + 4, ready.errno, true);
		view.setUint16(base + 6, ready.flags, true);
		view.setBigUint64(base + 8, ready.bytes, true);
	});
	return gives([BigInt(found.length)], bytes);
}
