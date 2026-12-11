// The threads of an island compiled for threads, and what they and the spawner tell each other.
// Each thread runs in a worker of its own, an instance of the island over the memory they all
// share. A thread's worker is started by the spawner, a worker that never waits: a page starts a
// worker only while the thread that asked can go back to its event loop, and a thread that asks
// for one is about to wait for it to run. Where there is a process, a worker starts whatever its
// maker does, so the program's thread starts its threads' workers itself (`spawning.ts`). Nothing
// here starts a worker, so a thread's worker, which imports this, starts none of its own.

import { abort, ProcessAbort } from "../io/io.ts";

/** Where in `control` the id of the last thread started is. */
const NEXT = 0;
/** Where in `control` the count of threads asked for and not yet ended is, or `CLOSED`. */
export const LIVE = 1;
/** Where in `control` the bits of the standard streams that are open are. */
const STREAMS = 2;
/** Each standard stream open, as an island starts. */
export const OPEN_STREAMS = 0b111;
/** That no spawner runs: where there is a process, one runs only while a thread does. */
export const CLOSED = -1;
/** The largest id `wasi-threads` lets a thread have. */
const LAST_ID = 0x1fffffff;
/** The error number of a thread that cannot be started now. */
export const AGAIN = 6;

/** What every thread of an island shares, and the spawner hands each of them. */
export interface Shared {
	module: WebAssembly.Module;
	memory: WebAssembly.Memory;
	/** The id of the last thread started, and how many threads run, by `NEXT` and `LIVE`. */
	control: Int32Array;
	/** The name the worker that holds the island's descriptors is reached by, where there is one. */
	system: string | undefined;
}

/**
 * What the spawner is asked: to start, to start a thread, to hear a thread the program's thread
 * started, or that a thread ended or aborted.
 */
export type Request =
	| { kind: "start"; shared: Shared; persistent: boolean }
	| { kind: "spawn"; id: number; argument: bigint }
	| { kind: "adopt"; port: MessagePort }
	| { kind: "ended" }
	| { kind: "aborted" };

/** What the spawner tells whoever started it: that it runs, or that the program aborted. */
export type Report = { kind: "ready" } | { kind: "aborted" };

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === "object" && value !== null;
}

function isShared(value: unknown): value is Shared {
	return isRecord(value)
		&& value.module instanceof WebAssembly.Module
		&& value.memory instanceof WebAssembly.Memory
		&& value.control instanceof Int32Array
		&& (value.system === undefined || typeof value.system === "string");
}

/** The request a message to the spawner carries. */
export function request(data: unknown): Request {
	if (isRecord(data)) {
		if (data.kind === "start" && isShared(data.shared) && typeof data.persistent === "boolean") {
			return { kind: "start", shared: data.shared, persistent: data.persistent };
		}
		if (data.kind === "spawn" && typeof data.id === "number" && typeof data.argument === "bigint") {
			return { kind: "spawn", id: data.id, argument: data.argument };
		}
		if (data.kind === "adopt" && data.port instanceof MessagePort) return { kind: "adopt", port: data.port };
		if (data.kind === "ended" || data.kind === "aborted") return { kind: data.kind };
	}
	throw new Error("the spawner of an island's threads was sent something it was never meant to be");
}

/** The report a message from the spawner carries. */
export function report(data: unknown): Report {
	if (isRecord(data) && (data.kind === "ready" || data.kind === "aborted")) return { kind: data.kind };
	throw new Error("the spawner of an island's threads sent something it was never meant to");
}

/** What a thread's worker is handed to run the thread. */
export interface Start {
	shared: Shared;
	id: number;
	/** Where in the memory the thread's start is, which `thread-spawn` was given. */
	argument: bigint;
	/** Where the thread asks the spawner for threads of its own, and says it ended. */
	port: MessagePort;
}

/** The start a message to a thread's worker carries. */
export function start(data: unknown): Start {
	if (isRecord(data) && isShared(data.shared) && typeof data.id === "number" && typeof data.argument === "bigint" && data.port instanceof MessagePort) {
		return { shared: data.shared, id: data.id, argument: data.argument, port: data.port };
	}
	throw new Error("a thread's worker was sent something other than the thread to run");
}

/** The control of a new island's threads: no thread started, and no spawner running. */
export function control(): Int32Array {
	const words = new Int32Array(new SharedArrayBuffer(3 * Int32Array.BYTES_PER_ELEMENT));
	Atomics.store(words, LIVE, CLOSED);
	Atomics.store(words, STREAMS, OPEN_STREAMS);
	return words;
}

/** The bits of the standard streams that are open, which every thread of the island shares. */
export function streamsOf(words: Int32Array): Int32Array {
	return new Int32Array(words.buffer, STREAMS * Int32Array.BYTES_PER_ELEMENT, 1);
}

/** The id of a thread about to be started, or nothing when every id is taken. */
export function nextId(words: Int32Array): number | undefined {
	const id = Atomics.add(words, NEXT, 1) + 1;
	return id <= LAST_ID ? id : undefined;
}

/** Aborts the program: where there is no process to end, nothing of it runs after. */
export function aborted(): undefined {
	try {
		abort();
	} catch (error) {
		if (!(error instanceof ProcessAbort)) throw error;
	}
}

/**
 * Starts a thread at `argument` for a thread the island spawned, and gives its id. The thread
 * that asks runs, so the spawner does too.
 */
export function spawnFromThread(shared: Shared, port: MessagePort, argument: bigint): number {
	const id = nextId(shared.control);
	if (id === undefined) return -AGAIN;
	Atomics.add(shared.control, LIVE, 1);
	const message: Request = { kind: "spawn", id, argument };
	port.postMessage(message);
	return id;
}

/**
 * That a thread ended, as the spawner counts it: whether the spawner should close, which one
 * that need not run as long as the program does should once no thread runs, so that it keeps
 * no process alive.
 */
export function ended(spawner: { shared: Shared; persistent: boolean }): boolean {
	Atomics.sub(spawner.shared.control, LIVE, 1);
	return !spawner.persistent && Atomics.compareExchange(spawner.shared.control, LIVE, 0, CLOSED) === 0;
}
