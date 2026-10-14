// Calls into Rust's own standard library, exported for `wasm32` by the kernel, for the oracles
// that compare the runtime against it.
import { type FormatSpec, Formatter, toString as toStringFormatter } from "../typescript/src/fmt/fmt.ts";

const wasmUrl = new URL("../../target/wasm32-unknown-unknown/release/mirror_kernel.wasm", import.meta.url);
const compiled = await WebAssembly.compile(await Deno.readFile(wasmUrl));

/** A trap leaves the instance's stack where it stopped, so the next call gets a fresh one. */
let instance = await WebAssembly.instantiate(compiled);

function exported(name: string): (...arguments_: (number | bigint)[]) => unknown {
	const candidate = instance.exports[name];
	if (typeof candidate !== "function") throw new Error(`the kernel has no export ${name}`);
	return (...arguments_) => candidate(...arguments_);
}

function memory(): WebAssembly.Memory {
	const exportedMemory = instance.exports.memory;
	if (!(exportedMemory instanceof WebAssembly.Memory)) throw new Error("the kernel has no memory");
	return exportedMemory;
}

/**
 * What Rust wrote for the call of `name` with `arguments_`, or `panic`. `input`, when given, is
 * the text the export reads.
 */
export async function kernel(name: string, arguments_: (number | bigint)[], input?: string): Promise<string> {
	if (input !== undefined) {
		const bytes = new TextEncoder().encode(input);
		const pointer = exported("kernel_input")(bytes.length);
		if (typeof pointer !== "number") throw new Error("the kernel gave no place for input");
		new Uint8Array(memory().buffer, pointer, bytes.length).set(bytes);
	}
	let length: unknown;
	try {
		length = exported(name)(...arguments_);
	} catch (error) {
		if (!(error instanceof WebAssembly.RuntimeError)) throw error;
		instance = await WebAssembly.instantiate(compiled);
		return "panic";
	}
	const pointer = exported("kernel_output")();
	if (typeof pointer !== "number" || typeof length !== "number") throw new Error(`the kernel answered ${name} with no text`);
	// A byte order mark Rust wrote is part of the answer.
	return new TextDecoder("utf-8", { ignoreBOM: true }).decode(new Uint8Array(memory().buffer, pointer, length));
}

const DEFAULT_SPEC: FormatSpec = {
	fill: " ",
	align: null,
	sign: null,
	alternate: false,
	zeroPad: false,
	width: null,
	precision: null,
	debugHex: null,
};

/** `value` formatted by the runtime's `record` with `spec`. */
export function rendered<T>(value: T, record: { fmt(value: T, formatter: Formatter): unknown }, spec: Partial<FormatSpec> = {}): string {
	const formatter = new Formatter({ ...DEFAULT_SPEC, ...spec });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

let mismatches = 0;
let compared = 0;
/** How many results of each kind disagree, by the first word of their label. */
const kinds = new Map<string, number>();

/** Counts one result, and reports the first few that disagree. */
export function compare(label: string, expected: string, actual: string): void {
	compared += 1;
	if (expected === actual) return;
	mismatches += 1;
	const kind = label.split(" ")[0] ?? label;
	kinds.set(kind, (kinds.get(kind) ?? 0) + 1);
	if ((kinds.get(kind) ?? 0) <= 6) console.error(`${label}\n  rust:    ${expected}\n  runtime: ${actual}`);
}

/** Says how many results agreed, and fails the run when any did not. */
export function finish(what: string): void {
	console.log(`${compared - mismatches} of ${compared} ${what} results agree with Rust's`);
	if (mismatches > 0) {
		console.error(`${mismatches} disagree: ${[...kinds].map(([kind, count]) => `${kind} ${count}`).join(", ")}`);
		Deno.exit(1);
	}
}
