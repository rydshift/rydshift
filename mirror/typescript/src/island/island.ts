import { RustPanic } from "../lang/panic.ts";
import { type Host, wasiHost } from "./wasi.ts";
import { Reader, Writer, written } from "./wire.ts";

// How a call into an island ended, as `__rydshift_outcome` of the island's support says it.
const RETURNED = 0;
const PANICKED = 1;
const FAILED = 2;

/** The exports every island has beside its own, from the support it is compiled with. */
const OUTCOME = "__rydshift_outcome";
const MESSAGE = "__rydshift_message";
const MESSAGE_LENGTH = "__rydshift_message_length";
const INPUT = "__rydshift_input";
const OUTPUT = "__rydshift_output";
const OUTPUT_LENGTH = "__rydshift_output_length";
/** What a WebAssembly module built as a library runs once before anything else in it. */
const INITIALIZE = "_initialize";

/** What reads a file where there is a file system: the module of that name in Node. */
interface FileSystem { readFile(path: URL): Promise<Uint8Array<ArrayBuffer>> }
interface ProcessRuntime { getBuiltinModule?(name: "node:fs/promises"): FileSystem }

declare const process: ProcessRuntime;

/** A value a WebAssembly function takes or gives back. */
export type Scalar = number | bigint;

/** Code compiled by rustc to WebAssembly, and what hosts it. */
export class Island {
	constructor(
		readonly exports: WebAssembly.Exports,
		readonly memory: WebAssembly.Memory,
		readonly host: Host,
	) {}
}

function exported(exports: WebAssembly.Exports, name: string): Function {
	const candidate = exports[name];
	if (typeof candidate !== "function") throw new Error(`the island has no function \`${name}\``);
	return candidate;
}

/** Instantiates the island in `bytes` and runs its initialisation. */
export async function instantiate(bytes: BufferSource): Promise<Island> {
	let memory: WebAssembly.Memory | undefined;
	const host = wasiHost(() => {
		if (memory === undefined) throw new Error("the island reached its host before it had a memory");
		return memory;
	});
	const { instance } = await WebAssembly.instantiate(bytes, host.imports);
	if (!(instance.exports.memory instanceof WebAssembly.Memory)) {
		throw new Error("the island exports no memory");
	}
	memory = instance.exports.memory;
	const initialize = instance.exports[INITIALIZE];
	if (typeof initialize === "function") initialize();
	return new Island(instance.exports, memory, host);
}

/** Loads the island at `location`, which is a file beside the module that asks for it. */
export async function load(location: URL): Promise<Island> {
	// A runtime with a file system reads a file itself: its `fetch` may not take a file's address.
	if (location.protocol === "file:" && typeof process !== "undefined" && typeof process.getBuiltinModule === "function") {
		return instantiate(await process.getBuiltinModule("node:fs/promises").readFile(location));
	}
	const response = await fetch(location);
	if (!response.ok) throw new Error(`the island at ${location.href} could not be loaded: ${response.status}`);
	return instantiate(await response.arrayBuffer());
}

/** The message the island left for its last call, which it keeps until the next one. */
function message(island: Island): string {
	const length: unknown = exported(island.exports, MESSAGE_LENGTH)();
	const pointer: unknown = exported(island.exports, MESSAGE)();
	if (typeof length !== "number" || typeof pointer !== "number") {
		throw new Error("the island gave no message for a call that did not return");
	}
	return new TextDecoder("utf-8", { fatal: true }).decode(new Uint8Array(island.memory.buffer, pointer, length));
}

/**
 * Calls the export `name` of the island. A panic in it has unwound inside the island by the
 * time the export returns, and is thrown here as the panic it is.
 */
export function call(island: Island, name: string, ...values: Scalar[]): unknown {
	let value: unknown;
	try {
		value = exported(island.exports, name)(...values);
	} catch (error) {
		// The island stopped where it stood. When its host had failed it, that is why.
		const failure = island.host.failure;
		island.host.failure = undefined;
		throw failure === undefined ? error : failure.cause;
	}
	const failure = island.host.failure;
	if (failure !== undefined) {
		island.host.failure = undefined;
		throw failure.cause;
	}
	const outcome: unknown = exported(island.exports, OUTCOME)();
	if (outcome === RETURNED) return value;
	if (outcome === PANICKED) throw new RustPanic(message(island));
	if (outcome === FAILED) throw new Error(message(island));
	throw new Error(`the island reported an outcome it has no name for: ${String(outcome)}`);
}

/** A number the island gave for a place in its memory or a count of bytes there. */
function address(island: Island, name: string, ...values: Scalar[]): number {
	const answer: unknown = exported(island.exports, name)(...values);
	if (typeof answer !== "number") throw new Error(`the island's \`${name}\` gave ${typeof answer} where a number is`);
	return answer >>> 0;
}

/** What the arguments of a call that crosses as bytes are written into. */
export function begin(): Writer {
	return new Writer();
}

/**
 * Calls the export `name` of the island with the bytes written into `writer` as its
 * arguments, and gives the bytes of its answer to read. They are the island's own, and stay
 * what they are until the next call into it.
 */
export function send(island: Island, name: string, writer: Writer): Reader {
	hand(island, writer);
	call(island, name);
	return answer(island);
}

/** Writes the bytes of a call's arguments where the island makes room for them. */
function hand(island: Island, writer: Writer): undefined {
	const bytes = written(writer);
	const input = address(island, INPUT, bytes.length);
	if (input === 0) throw new Error(`the island has no room for the ${bytes.length} bytes of a call's arguments`);
	// The island may have grown its memory to make the room: the buffer is asked for now.
	new Uint8Array(island.memory.buffer, input, bytes.length).set(bytes);
}

/** The bytes the island left of its last call, to read. */
function answer(island: Island): Reader {
	return new Reader(new Uint8Array(island.memory.buffer, address(island, OUTPUT), address(island, OUTPUT_LENGTH)));
}

/**
 * A call whose function is lent values to change. The island writes those back before its
 * answer, and `changed` reads them into whatever lent them. It does so when the call
 * panicked too: what a function changed before it panicked stays changed, and the panic
 * goes on once it is.
 */
export function sendChanging(island: Island, name: string, writer: Writer, changed: (reader: Reader) => undefined): Reader {
	hand(island, writer);
	try {
		call(island, name);
	} catch (error) {
		if (error instanceof RustPanic) changed(answer(island));
		throw error;
	}
	const reader = answer(island);
	changed(reader);
	return reader;
}
