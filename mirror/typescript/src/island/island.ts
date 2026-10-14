import { RustPanic } from "../lang/panic.ts";
import { type Host, wasiHost } from "./wasi.ts";

// How a call into an island ended, as `__rydshift_outcome` of the island's support says it.
const RETURNED = 0;
const PANICKED = 1;
const FAILED = 2;

/** The exports every island has beside its own, from the support it is compiled with. */
const OUTCOME = "__rydshift_outcome";
const MESSAGE = "__rydshift_message";
const MESSAGE_LENGTH = "__rydshift_message_length";
/** What a WebAssembly module built as a library runs once before anything else in it. */
const INITIALIZE = "_initialize";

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
