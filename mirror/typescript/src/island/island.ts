import { RustPanic } from "../lang/panic.ts";
import { type Host, wasiHost } from "./wasi.ts";
import { Reader, Writer, written } from "./wire.ts";

// How a call into an island ended, as the `outcome` of the island's support says it.
const RETURNED = 0;
const PANICKED = 1;
const FAILED = 2;

/** What every crate with island functions exports of its support, beside its own. */
const OUTCOME = "outcome";
const MESSAGE = "message";
const MESSAGE_LENGTH = "message_length";
const INPUT = "input";
const OUTPUT = "output";
const OUTPUT_LENGTH = "output_length";
/** What a WebAssembly module built as a library runs once before anything else in it. */
const INITIALIZE = "_initialize";

/** What reads a file where there is a file system: the module of that name in Node. */
interface FileSystem { readFile(path: URL): Promise<Uint8Array<ArrayBuffer>> }
interface ProcessRuntime { getBuiltinModule?(name: "node:fs/promises"): FileSystem }

declare const process: ProcessRuntime;

/** A value a WebAssembly function takes or gives back. */
export type Scalar = number | bigint;

/** Code compiled by rustc to WebAssembly, instantiated, and what hosts it. */
export class Instance {
	constructor(
		readonly exports: WebAssembly.Exports,
		readonly memory: WebAssembly.Memory,
		readonly host: Host,
	) {}
}

/**
 * The island of one crate of a program: an instance, and the key the crate's exports are
 * named by in it. The crates of a program with a binary share the binary's instance.
 */
export class Island {
	constructor(
		readonly instance: Instance,
		readonly key: string,
	) {}
}

function exported(exports: WebAssembly.Exports, name: string): Function {
	const candidate = exports[name];
	if (typeof candidate !== "function") throw new Error(`the island has no function \`${name}\``);
	return candidate;
}

/** The export of the support of `island`'s crate that is called `name`. */
function entry(island: Island, name: string): Function {
	return exported(island.instance.exports, `rydshift:${island.key}:${name}`);
}

/** Instantiates the island in `bytes` and runs its initialisation. */
export async function instantiate(bytes: BufferSource): Promise<Instance> {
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
	return new Instance(instance.exports, memory, host);
}

/** Reads the island at `location`, which is a file beside the module that asks for it. */
async function fetched(location: URL): Promise<Instance> {
	// A runtime with a file system reads a file itself: its `fetch` may not take a file's address.
	if (location.protocol === "file:" && typeof process !== "undefined" && typeof process.getBuiltinModule === "function") {
		return instantiate(await process.getBuiltinModule("node:fs/promises").readFile(location));
	}
	const response = await fetch(location);
	if (!response.ok) throw new Error(`the island at ${location.href} could not be loaded: ${response.status}`);
	return instantiate(await response.arrayBuffer());
}

/** The instance of the program that is running, once a binary has claimed it. */
let program: Promise<Instance> | undefined;

/** The islands loaded so far, by their address: the crates that load one at one address share it. */
const loaded = new Map<string, Promise<Instance>>();

/**
 * The island of the library crate `key`, at `location`. When a binary has claimed the
 * program's island, which holds the library's island functions too, it is that one: a
 * program has one of each static and of each thread's state, as it does natively. A
 * dependency's island functions are in its package's island, which it loads where the
 * package does.
 */
export async function load(location: URL, key: string): Promise<Island> {
	if (program !== undefined) return new Island(await program, key);
	let instance = loaded.get(location.href);
	if (instance === undefined) {
		instance = fetched(location);
		loaded.set(location.href, instance);
	}
	return new Island(await instance, key);
}

/**
 * The island of the binary crate `key`, at `location`, which is the program's: whatever
 * library of it loads its island after this gets this one. A binary's root module loads it
 * before anything else, so no library has loaded its own first.
 */
export async function claim(location: URL, key: string): Promise<Island> {
	if (program !== undefined) throw new Error(`a program has one island, and \`${key}\` claimed it second`);
	program = fetched(location);
	return new Island(await program, key);
}

/** The message the island left for its last call, which it keeps until the next one. */
function message(island: Island): string {
	const length: unknown = entry(island, MESSAGE_LENGTH)();
	const pointer: unknown = entry(island, MESSAGE)();
	if (typeof length !== "number" || typeof pointer !== "number") {
		throw new Error("the island gave no message for a call that did not return");
	}
	return new TextDecoder("utf-8", { fatal: true }).decode(new Uint8Array(island.instance.memory.buffer, pointer, length));
}

/**
 * Calls the export `name` of the island. A panic in it has unwound inside the island by the
 * time the export returns, and is thrown here as the panic it is.
 */
export function call(island: Island, name: string, ...values: Scalar[]): unknown {
	let value: unknown;
	try {
		value = exported(island.instance.exports, name)(...values);
	} catch (error) {
		// The island stopped where it stood. When its host had failed it, that is why.
		const failure = island.instance.host.failure;
		island.instance.host.failure = undefined;
		throw failure === undefined ? error : failure.cause;
	}
	const failure = island.instance.host.failure;
	if (failure !== undefined) {
		island.instance.host.failure = undefined;
		throw failure.cause;
	}
	const outcome: unknown = entry(island, OUTCOME)();
	if (outcome === RETURNED) return value;
	if (outcome === PANICKED) throw new RustPanic(message(island));
	if (outcome === FAILED) throw new Error(message(island));
	throw new Error(`the island reported an outcome it has no name for: ${String(outcome)}`);
}

/** A number the island gave for a place in its memory or a count of bytes there. */
function address(island: Island, name: string, ...values: Scalar[]): number {
	const answer: unknown = entry(island, name)(...values);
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
	new Uint8Array(island.instance.memory.buffer, input, bytes.length).set(bytes);
}

/** The bytes the island left of its last call, to read. */
function answer(island: Island): Reader {
	return new Reader(new Uint8Array(island.instance.memory.buffer, address(island, OUTPUT), address(island, OUTPUT_LENGTH)));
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
