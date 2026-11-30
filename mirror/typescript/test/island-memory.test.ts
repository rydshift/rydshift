import { describe, expect, it } from "vitest";
import { buffer, importedMemory, place, wideSharedMemory } from "../src/island/memory.ts";

const HEADER = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];

function name(text: string): number[] {
	const bytes = Array.from(new TextEncoder().encode(text));
	return [bytes.length, ...bytes];
}

/** A section of `id` holding `body`, whose size fits in one byte. */
function section(id: number, body: number[]): number[] {
	return [id, body.length, ...body];
}

/** A module whose import section holds `imports`, after a type section it steps over. */
function module(imports: number[][]): Uint8Array {
	const types = section(1, [1, 0x60, 0, 0]);
	return new Uint8Array([...HEADER, ...types, ...section(2, [imports.length, ...imports.flat()])]);
}

const FUNCTION_IMPORT = [...name("wasi_snapshot_preview1"), ...name("fd_write"), 0, 0];
const TABLE_IMPORT = [...name("env"), ...name("table"), 1, 0x70, 0, 1];
const GLOBAL_IMPORT = [...name("env"), ...name("stack"), 3, 0x7f, 1];
// 17 pages at first, at most 16384, shared and addressed by 64 bits: 16384 is three bytes of
// LEB128.
const SHARED_MEMORY = [...name("env"), ...name("memory"), 2, 7, 17, 0x80, 0x80, 0x01];
// The same, addressed by 32 bits.
const NARROW_MEMORY = [...name("env"), ...name("memory"), 2, 3, 17, 0x80, 0x80, 0x01];

describe("the memory an island compiled for threads imports", () => {
	it("is read from the import section, past the imports of every other kind", () => {
		expect(importedMemory(module([FUNCTION_IMPORT, TABLE_IMPORT, GLOBAL_IMPORT, SHARED_MEMORY]))).toStrictEqual({
			initial: 17,
			maximum: 16384,
			shared: true,
			wide: true,
		});
		expect(importedMemory(module([NARROW_MEMORY]))?.wide).toBe(false);
	});

	it("reads a limit of a memory addressed by 64 bits written in more bytes than it needs", () => {
		const padded = [...name("env"), ...name("memory"), 2, 7, 0x91, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00, 0x80, 0x80, 0x01];
		expect(importedMemory(module([padded]))).toStrictEqual({ initial: 17, maximum: 16384, shared: true, wide: true });
	});

	it("is nothing for an island that exports its memory", () => {
		expect(importedMemory(module([FUNCTION_IMPORT]))).toBeUndefined();
		expect(importedMemory(new Uint8Array(HEADER))).toBeUndefined();
	});

	it("is a memory of another name only when the island names it so", () => {
		const other = [...name("env"), ...name("scratch"), 2, 0, 1];
		expect(importedMemory(module([other]))).toBeUndefined();
	});

	it("refuses bytes that are not a module, or that end inside an import", () => {
		expect(() => importedMemory(new Uint8Array([0, 1, 2]))).toThrow("not a WebAssembly module");
		const whole = module([SHARED_MEMORY]);
		expect(() => importedMemory(whole.subarray(0, whole.length - 2))).toThrow("end inside");
		expect(() => importedMemory(module([[...name("env"), ...name("odd"), 9]]))).toThrow("of kind 9");
	});
});

describe("the buffer of a memory addressed by 64 bits", () => {
	it("holds every byte asked for", () => {
		const memory = wideSharedMemory(1, 2);
		expect(buffer(memory, 100).byteLength).toBe(65536);
		Reflect.apply(memory.grow, memory, [1n]);
		expect(buffer(memory, 65537).byteLength).toBe(131072);
	});
});

describe("a place in an island's memory", () => {
	it("is the number its big integer is", () => {
		expect(place(0n)).toBe(0);
		expect(place(BigInt(Number.MAX_SAFE_INTEGER))).toBe(Number.MAX_SAFE_INTEGER);
	});

	it("is refused past what a number holds exactly, or below nothing", () => {
		expect(() => place(BigInt(Number.MAX_SAFE_INTEGER) + 1n)).toThrow(RangeError);
		expect(() => place(-1n)).toThrow(RangeError);
	});
});
