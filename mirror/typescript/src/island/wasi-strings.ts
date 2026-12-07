// What an island is handed as its arguments and environment: the program's own, as WASI hands a
// list of strings, each ended by a NUL byte, behind a vector of the place of each.

import { argsOs, environmentPairs } from "../env/env.ts";
import { buffer, place } from "./memory.ts";

/** The 8 bytes of a place an island's memory is addressed by. */
const PLACE_BYTES = 8;
const EQUALS = 0x3d;

/** The program's arguments, its own name first, as Rust's `args` reads them. */
export function argumentStrings(): readonly (readonly number[])[] {
	return argsOs().remaining;
}

/** The program's environment, each variable as `NAME=value`, in its order. */
export function environmentStrings(): readonly (readonly number[])[] {
	return environmentPairs().map(([name, value]) => [...name, EQUALS, ...value]);
}

/** `args_sizes_get` and `environ_sizes_get`: how many strings, and the bytes they take with their NULs. */
export function stringSizes(memory: WebAssembly.Memory, strings: readonly (readonly number[])[], countAt: bigint, sizeAt: bigint): undefined {
	const count = place(countAt);
	const size = place(sizeAt);
	const view = new DataView(buffer(memory, Math.max(count, size) + PLACE_BYTES));
	view.setBigUint64(count, BigInt(strings.length), true);
	view.setBigUint64(size, BigInt(strings.reduce((total, string) => total + string.length + 1, 0)), true);
	return undefined;
}

/** `args_get` and `environ_get`: the place of each string at `vectorAt`, and the strings at `bytesAt`. */
export function writeStrings(memory: WebAssembly.Memory, strings: readonly (readonly number[])[], vectorAt: bigint, bytesAt: bigint): undefined {
	const vector = place(vectorAt);
	let at = place(bytesAt);
	const total = strings.reduce((sum, string) => sum + string.length + 1, 0);
	const room = buffer(memory, Math.max(vector + strings.length * PLACE_BYTES, at + total));
	const view = new DataView(room);
	const target = new Uint8Array(room);
	strings.forEach((string, index) => {
		view.setBigUint64(vector + index * PLACE_BYTES, BigInt(at), true);
		target.set(string, at);
		target[at + string.length] = 0;
		at += string.length + 1;
	});
	return undefined;
}
