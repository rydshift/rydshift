// How a thread of an island asks the worker that holds its descriptors: it sends the call with
// its channel and waits on the channel for the answer. The program's thread starts the worker as
// the island is made, and the island's threads reach it by the name it is given.

import { workerThreads } from "./node.ts";
import { ASKED, type Asked, type Call, channel, ERRNO, FAILED, LENGTH, STATE } from "./protocol.ts";

/** The room a channel starts with, which a call that needs more replaces with a larger one. */
const INITIAL_ROOM = 65_536;

/** What a call is answered with: its error number, the numbers it gives and its bytes. */
export interface Answered {
	readonly errno: number;
	readonly numbers: readonly bigint[];
	readonly bytes: Uint8Array;
}

const decoder = new TextDecoder();

/** One thread's way to the worker. */
export class SystemClient {
	private held = channel(INITIAL_ROOM);

	constructor(private readonly post: (asked: Asked) => void) {}

	/** Asks `call`, whose answer has at most `room` bytes, and waits for the answer. */
	call(call: Call, room = 0): Answered {
		if (this.held.bytes.length < room) this.held = channel(room);
		const held = this.held;
		Atomics.store(held.words, STATE, ASKED);
		this.post({ channel: held.buffer, call });
		while (Atomics.load(held.words, STATE) === ASKED) Atomics.wait(held.words, STATE, ASKED);
		const bytes = held.bytes.slice(0, Atomics.load(held.words, LENGTH));
		if (Atomics.load(held.words, STATE) === FAILED) throw new Error(`the worker of the island's descriptors failed: ${decoder.decode(bytes)}`);
		return { errno: Atomics.load(held.words, ERRNO), numbers: Array.from(held.numbers), bytes };
	}
}

/** The worker of an island's descriptors: the name its threads reach it by, and the program's thread's way to it. */
export class System {
	constructor(
		readonly name: string,
		readonly client: SystemClient,
	) {}
}

/**
 * Starts the worker of an island's descriptors, where the program runs in a process: once it
 * listens for the island's threads. It keeps no process alive: a process ends as its program does.
 */
export async function startSystem(): Promise<System | undefined> {
	const threads = workerThreads();
	if (threads === undefined) return undefined;
	const worker = new threads.Worker(new URL("./worker.js", import.meta.url));
	worker.unref();
	const name = `rydshift-system-${crypto.randomUUID()}`;
	await new Promise<void>((resolve, reject) => {
		worker.on("error", reject);
		worker.on("message", () => resolve());
		worker.postMessage(name);
	});
	return new System(name, new SystemClient((asked) => worker.postMessage(asked)));
}

/** The way of a thread the island spawned to the worker named `name`. */
export function threadClient(name: string): SystemClient {
	const broadcast = new BroadcastChannel(name);
	return new SystemClient((asked) => broadcast.postMessage(asked));
}
