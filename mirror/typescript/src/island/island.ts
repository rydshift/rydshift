import { Releases } from "./releases.ts";
import { abort, inProcess, writeStderr } from "../io/io.ts";
import { flushStdout } from "../io/streams.ts";
import { atMainThreadEnd } from "../process/main-thread-end.ts";
import { FORMATTED, panic, panicReport, RustPanic } from "../lang/panic.ts";
import { at, type Location } from "../lang/location.ts";
import { CANNOT_BLOCK, canBlock } from "./blocking.ts";
import { buffer, bytes, bytesOf, importedMemory, type MemoryLimits, place, wideSharedMemory } from "./memory.ts";
import { persistentSpawner, Spawner, spawnFromProgram } from "./spawning.ts";
import { startSystem, type System } from "./system/client.ts";
import { control, streamsOf } from "./threads.ts";
import { type Host, refuseToWait, wasiHost } from "./wasi.ts";
import { thrownBy } from "./proxies.ts";
import { trackedSite } from "./tracked.ts";
import { readGivenReferences } from "./given-references.ts";
import { Reader, Writer, written } from "./wire.ts";

// How a call into an island ended, as the `outcome` of the island's support says it.
const RETURNED = 0;
const PANICKED = 1;
const FAILED = 2;
/** The program's code panicked in a method of a proxy, and the island unwound as it would. */
const PROGRAM = 3;

/** What every crate with island functions exports of its support, beside its own. */
const OUTCOME = "outcome";
const MESSAGE = "message";
const MESSAGE_LENGTH = "message_length";
const LOCATION_FILE = "location_file";
const LOCATION_FILE_LENGTH = "location_file_length";
const LOCATION_LINE = "location_line";
const LOCATION_COLUMN = "location_column";
const PROGRAM_PANIC = "program_panic";
const INPUT = "input";
const OUTPUT = "output";
const OUTPUT_LENGTH = "output_length";
const END_MAIN_THREAD = "end_main_thread";
/** The error number of a thread that cannot be started here. */
const NOT_SUPPORTED = 58;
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
	/** Reads what the island sent home of the cells it was lent, once any was (`cells.ts`). */
	settle?: () => undefined;

	constructor(
		readonly exports: WebAssembly.Exports,
		readonly memory: WebAssembly.Memory,
		readonly host: Host,
		/** Whether its threads share its memory, each in a worker of its own. */
		readonly threaded: boolean,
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

/** A generic function was called at types its island has no export for, which no translated code does. */
export function unmade(): never {
	throw new Error("the island has no export for the instance of a generic function that was called");
}

/** The name of the export of the support of `island`'s crate that is called `name`. */
export function entryName(island: Island, name: string): string {
	return `rydshift:${island.key}:${name}`;
}

/** The export of the support of `island`'s crate that is called `name`. */
function entry(island: Island, name: string): Function {
	return exported(island.instance.exports, entryName(island, name));
}

/** Runs what a module built as a library runs once before anything else in it. */
function initialized(exports: WebAssembly.Exports): undefined {
	const initialize = exports[INITIALIZE];
	if (typeof initialize === "function") initialize();
}

/** The calls of WASI that only an island with files, directories, sockets or pipes makes. */
const SYSTEM_CALLS = new Set(["fd_prestat_get", "path_open", "fd_readdir"]);
/** The calls of the module `rydshift` that reach the worker: a descriptor duplicated. */
const SYSTEM_HOST_CALLS = new Set(["duplicate"]);

/**
 * The worker that holds the descriptors of the island `module`, where the island makes any and
 * the program runs in a process.
 */
function systemOf(module: WebAssembly.Module): Promise<System | undefined> | undefined {
	const needed = WebAssembly.Module.imports(module).some((imported) =>
		imported.module === "rydshift_sockets"
		|| (imported.module === "rydshift_process" && (imported.name === "spawn" || imported.name === "wait" || imported.name === "signal"))
		|| (imported.module === "wasi_snapshot_preview1" && SYSTEM_CALLS.has(imported.name))
		|| (imported.module === "rydshift" && SYSTEM_HOST_CALLS.has(imported.name))
	);
	return needed ? startSystem() : undefined;
}

/** Instantiates the island in `bytes` and runs its initialisation. */
export async function instantiate(bytes: BufferSource): Promise<Instance> {
	const module = await WebAssembly.compile(bytes);
	const imported = importedMemory(bytesOf(bytes));
	if (imported !== undefined) return instantiateThreaded(module, imported);
	const system = await systemOf(module);
	let memory: WebAssembly.Memory | undefined;
	const host = wasiHost(() => {
		if (memory === undefined) throw new Error("the island reached its host before it had a memory");
		return memory;
	}, undefined, () => system?.client);
	const instance = await WebAssembly.instantiate(module, host.imports);
	if (!(instance.exports.memory instanceof WebAssembly.Memory)) {
		throw new Error("the island exports no memory");
	}
	memory = instance.exports.memory;
	initialized(instance.exports);
	return new Instance(instance.exports, memory, host, false);
}

/** The memory the threads of an island share, as large as `limits` asks, where they can run. */
function sharedMemory(limits: MemoryLimits): WebAssembly.Memory {
	if (!limits.shared || limits.maximum === undefined) throw new Error("the island imports a memory its threads cannot share");
	if (!limits.wide) throw new Error("the island addresses its memory by 32 bits, and an island is compiled to address it by 64");
	if (typeof SharedArrayBuffer === "undefined") {
		throw new Error("an island that runs threads needs memory its threads share, which a page has only when it is cross-origin isolated: serve it with `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`");
	}
	if (typeof Worker === "undefined") throw new Error("an island that runs threads runs each in a worker, and there are no workers here");
	return wideSharedMemory(limits.initial, limits.maximum);
}

/**
 * Instantiates the island `module` compiled for threads, over a memory made for it as large
 * as it asks. A thread's worker makes an instance of its own over the same memory, and only
 * this one, the program's, is initialised. On a page the spawner of its threads runs from now
 * on; where there is a process, it runs while threads do.
 */
async function instantiateThreaded(module: WebAssembly.Module, limits: MemoryLimits): Promise<Instance> {
	const memory = sharedMemory(limits);
	const system = await systemOf(module);
	const shared = { module, memory, control: control(), system: system?.name };
	// A thread that may not wait starts no thread: nothing of the island then waits on it.
	const waits = canBlock();
	const spawner = inProcess() || !waits ? new Spawner(shared, false) : await persistentSpawner(shared);
	const spawn = (argument: bigint): number => {
		if (waits) return spawnFromProgram(spawner, argument);
		refuseToWait(host);
		return -NOT_SUPPORTED;
	};
	const host: Host = wasiHost(() => memory, { memory, spawn, spawned: false, streams: streamsOf(shared.control) }, () => system?.client);
	const instance = await WebAssembly.instantiate(module, host.imports);
	initialized(instance.exports);
	return new Instance(instance.exports, memory, host, true);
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

/** The islands that hold the island functions of a crate published as a package, by its key. */
const held = new Map<string, Promise<Instance>>();

/** The islands loaded so far, by their address: the crates that load one at one address share it. */
const loaded = new Map<string, Promise<Instance>>();

/**
 * The island of the library crate `key`, at `location`. When a binary has claimed the
 * program's island, which holds the library's island functions too, it is that one: a
 * program has one of each static and of each thread's state, as it does natively. A
 * dependency's island functions are in its package's island, which it loads where the
 * package does. `holds` are the keys of the crates published as packages whose island functions
 * this island holds too: each package's module asks for its own after this has begun, and gets
 * this one.
 */
export async function load(location: URL, key: string, holds: string[] = []): Promise<Island> {
	const given = program ?? held.get(key);
	if (given !== undefined) return endingWithMainThread(new Island(await given, key));
	let instance = loaded.get(location.href);
	if (instance === undefined) {
		instance = fetched(location);
		loaded.set(location.href, instance);
	}
	for (const crate of holds) {
		if (!held.has(crate)) held.set(crate, instance);
	}
	return endingWithMainThread(new Island(await instance, key));
}

/** The instances whose main thread ends with the program's, each once. */
const ending = new WeakSet<Instance>();

/** The instances whose main thread has ended, which run nothing of the program's after. */
const ended = new WeakSet<Instance>();

/**
 * `island`, whose instance's main thread ends as the program's does: the island drops the
 * `thread_local!` values it made on it then, as a native program drops its main thread's.
 */
function endingWithMainThread(island: Island): Island {
	if (!ending.has(island.instance)) {
		ending.add(island.instance);
		atMainThreadEnd(() => {
			ended.add(island.instance);
			// The island's thread has no values left to keep an outcome in.
			run(island, entryName(island, END_MAIN_THREAD), []);
		});
	}
	return island;
}

/**
 * The island of the binary crate `key`, at `location`, which is the program's: whatever
 * library of it loads its island after this gets this one. A binary's root module loads it
 * before anything else, so no library has loaded its own first.
 */
export async function claim(location: URL, key: string): Promise<Island> {
	if (program !== undefined) throw new Error(`a program has one island, and \`${key}\` claimed it second`);
	program = fetched(location);
	return endingWithMainThread(new Island(await program, key));
}

/** The message the island left for its last call, which it keeps until the next one. */
function message(island: Island): string {
	const length: unknown = entry(island, MESSAGE_LENGTH)();
	const pointer: unknown = entry(island, MESSAGE)();
	if (typeof length !== "bigint" || typeof pointer !== "bigint") {
		throw new Error("the island gave no message for a call that did not return");
	}
	return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes(island.instance.memory, place(pointer), place(length)));
}

/**
 * Where the island's last panic began, as its hook kept it. It gives none for one located at its
 * call of a `#[track_caller]` function, which began where the program called that function.
 */
function panicLocation(island: Island): Location | undefined {
	const pointer: unknown = entry(island, LOCATION_FILE)();
	const length: unknown = entry(island, LOCATION_FILE_LENGTH)();
	const line: unknown = entry(island, LOCATION_LINE)();
	const column: unknown = entry(island, LOCATION_COLUMN)();
	if (typeof pointer !== "bigint" || typeof length !== "bigint" || typeof line !== "number" || typeof column !== "number") {
		throw new Error("the island gave no location for a call that panicked");
	}
	if (pointer === 0n) return trackedSite();
	const file = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes(island.instance.memory, place(pointer), place(length)));
	return at(file, line, column);
}

/**
 * Calls the export `name` of the island. A panic in it has unwound inside the island by the
 * time the export returns, and is thrown here as the panic it is.
 */
export function call(island: Island, name: string, ...values: Scalar[]): unknown {
	try {
		return called(island, name, values);
	} finally {
		island.instance.settle?.();
	}
}

/** The call, with what the island sends home of it left to be read. */
function called(island: Island, name: string, values: Scalar[]): unknown {
	const value = run(island, name, values);
	const outcome: unknown = entry(island, OUTCOME)();
	if (outcome === RETURNED) return value;
	if (outcome === PANICKED) panic(message(island), FORMATTED, "report", panicLocation(island));
	if (outcome === FAILED) throw new Error(message(island));
	if (outcome === PROGRAM) {
		const number: unknown = entry(island, PROGRAM_PANIC)();
		if (typeof number !== "bigint") throw new Error("the island gave no number for the program's panic it unwound through");
		throw thrownBy(island.instance.host.proxies, BigInt.asUintN(64, number));
	}
	throw new Error(`the island reported an outcome it has no name for: ${String(outcome)}`);
}

/**
 * Lets go of what the island keeps at `address` through its export `name`, once the program no
 * longer reaches it. Once the island's main thread has ended, the process is ending, and as a
 * Rust process frees nothing after `main`, nothing is let go of then.
 */
export function collected(island: Island, name: string, address: bigint): undefined {
	if (ended.has(island.instance)) return undefined;
	call(island, name, address);
	return undefined;
}

/** Runs the export `name` of the island, which stops the program where the island stops. */
function run(island: Island, name: string, values: Scalar[]): unknown {
	// The island's threads write to the process themselves, after whatever of a line the
	// program had waiting.
	if (island.instance.threaded) flushStdout();
	let value: unknown;
	try {
		value = exported(island.instance.exports, name)(...values);
	} catch (error) {
		// The island stopped where it stood. When its host had failed it, that is why.
		const failure = island.instance.host.failure;
		island.instance.host.failure = undefined;
		if (failure !== undefined) throw failure.cause;
		// A thread that may not wait stops the island where it would: nothing of the program
		// can go on from there, so it aborts.
		if (island.instance.threaded && error instanceof WebAssembly.RuntimeError && !canBlock()) {
			writeStderr(`rydshift: ${CANNOT_BLOCK}\n`);
			abort();
		}
		if (error instanceof WebAssembly.RuntimeError) stopped(island);
		throw error;
	}
	const failure = island.instance.host.failure;
	if (failure !== undefined) {
		island.instance.host.failure = undefined;
		throw failure.cause;
	}
	return value;
}

/**
 * Ends the program, which a trap in the island is: Rust aborts by trapping. An island compiled
 * to abort on a panic says first which panic ended it, and the program reports it as its own.
 */
function stopped(island: Island): never {
	if (entry(island, OUTCOME)() === PANICKED) writeStderr(panicReport(message(island), panicLocation(island)));
	return abort();
}

/** What the island gave for a place in its memory or a count of bytes there. */
function address(island: Island, name: string, ...values: Scalar[]): number {
	const answer: unknown = entry(island, name)(...values);
	if (typeof answer !== "bigint") throw new Error(`the island's \`${name}\` gave ${typeof answer} where a big integer is`);
	return place(answer);
}

/** What the arguments of a call that crosses as bytes are written into. */
export function begin(): Writer {
	return new Writer();
}

/** What each crate of an instance was lent of the program's allocations. */
const RELEASES = new WeakMap<Instance, Map<string, Releases>>();

/** What the arguments of a call of a function of `island` that reads addresses are written into: what it lends crosses with where it lies. */
export function beginPlacing(island: Island): Writer {
	const writer = new Writer();
	writer.placesText = true;
	const crates = RELEASES.get(island.instance) ?? new Map<string, Releases>();
	RELEASES.set(island.instance, crates);
	const releases = crates.get(island.key) ?? new Releases();
	crates.set(island.key, releases);
	writer.releases = releases;
	return writer;
}

/**
 * Calls the export `name` of the island with the bytes written into `writer` as its
 * arguments, and gives the bytes of its answer to read. They are the island's own, and stay
 * what they are until the next call into it.
 */
export function send(island: Island, name: string, writer: Writer): Reader {
	return sendChanging(island, name, writer, () => undefined);
}

/** A call of the support's, which runs no code of the program and sends nothing home. */
export function ask(island: Island, name: string, writer: Writer): Reader {
	hand(island, writer);
	called(island, name, []);
	return answer(island);
}

/** Writes the bytes of a call's arguments where the island makes room for them. */
function hand(island: Island, writer: Writer): undefined {
	const bytes = written(writer);
	const input = address(island, INPUT, BigInt(bytes.length));
	if (input === 0) throw new Error(`the island has no room for the ${bytes.length} bytes of a call's arguments`);
	// The island may have grown its memory to make the room: the buffer is asked for now.
	new Uint8Array(buffer(island.instance.memory, input + bytes.length), input, bytes.length).set(bytes);
}

/** The bytes the island left of its last call, to read. */
function answer(island: Island): Reader {
	const output = address(island, OUTPUT);
	const length = address(island, OUTPUT_LENGTH);
	return new Reader(bytes(island.instance.memory, output, length));
}

/**
 * The answer of the last call, read once what it sent home is. Reading that is a call of its own,
 * so the bytes of the answer are copied first.
 */
function settled(island: Island): Reader {
	const reader = answer(island);
	const settle = island.instance.settle;
	if (settle === undefined) return reader;
	const kept = new Reader(reader.bytes.slice());
	settle();
	return kept;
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
		called(island, name, []);
	} catch (error) {
		if (error instanceof RustPanic) changed(settled(island));
		throw error;
	}
	const reader = settled(island);
	reader.lentTexts = writer.lentTexts;
	reader.lentRuns = writer.lentRuns;
	reader.lentErrors = writer.lentErrors;
	if (writer.lentValues !== undefined) {
		readGivenReferences(reader, writer.lentValues, writer.lentLayouts, writer.sharedValues);
	}
	changed(reader);
	return reader;
}
