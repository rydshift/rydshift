import { describe, expect, it, vi } from "vitest";
import { fromKind, type IoError } from "../src/io/error.ts";
import { wideSharedMemory } from "../src/island/memory.ts";
import { wasiHost } from "../src/island/wasi.ts";
import type { Result } from "../src/result/result.ts";

/** What standard input holds, read from the front, and an error the next read gives instead. */
const input: { text: string; failure: IoError | undefined } = { text: "", failure: undefined };

vi.mock("../src/io/stdin.ts", async (importOriginal) => ({
	...(await importOriginal<typeof import("../src/io/stdin.ts")>()),
	readStdinBytes: (into: Uint8Array): Result<number, IoError> => {
		if (input.failure !== undefined) {
			const error = input.failure;
			input.failure = undefined;
			return { ok: false, error };
		}
		const given = new TextEncoder().encode(input.text).subarray(0, into.length);
		input.text = input.text.slice(given.length);
		into.set(given);
		return { ok: true, value: given.length };
	},
}));

const SUCCESS = 0;
const BAD_DESCRIPTOR = 8;
const INTERRUPTED = 27;
const NOT_A_DIRECTORY = 54;

/** Calls the host's `name` with `args`, as an island does. */
function called(host: ReturnType<typeof wasiHost>, name: string, ...args: unknown[]): unknown {
	const value = host.imports["wasi_snapshot_preview1"]?.[name];
	if (typeof value !== "function") throw new Error(`the host provides no \`${name}\``);
	return value(...args);
}

describe("standard input and files in an island", () => {
	it("reads standard input a byte at a time, into the first vector with room, until it ends", () => {
		const memory = wideSharedMemory(1, 1);
		const host = wasiHost(() => memory);
		const view = new DataView(memory.buffer);
		view.setBigUint64(1024, 2040n, true);
		view.setBigUint64(1032, 0n, true);
		view.setBigUint64(1040, 2048n, true);
		view.setBigUint64(1048, 8n, true);
		input.text = "hi";
		const read: number[] = [];
		for (let call = 0; call < 3; call += 1) {
			expect(called(host, "fd_read", 0, 1024n, 2n, 512n)).toBe(SUCCESS);
			read.push(Number(view.getBigUint64(512, true)));
			if (read.at(-1) === 1) read.push(new Uint8Array(memory.buffer, 2048, 1).slice()[0] ?? -1);
		}
		expect(read).toStrictEqual([1, 0x68, 1, 0x69, 0]);
	});

	it("says a read was interrupted where nothing was read, and reads no stream but standard input", () => {
		const memory = wideSharedMemory(1, 1);
		const host = wasiHost(() => memory);
		const view = new DataView(memory.buffer);
		view.setBigUint64(1024, 2048n, true);
		view.setBigUint64(1032, 3n, true);
		input.failure = fromKind("Interrupted");
		expect(called(host, "fd_read", 0, 1024n, 1n, 512n)).toBe(INTERRUPTED);
		expect(called(host, "fd_read", 1, 1024n, 1n, 512n)).toBe(BAD_DESCRIPTOR);
		called(host, "fd_close", 0);
		expect(called(host, "fd_read", 0, 1024n, 1n, 512n)).toBe(BAD_DESCRIPTOR);
	});

	it("says what a standard stream is as a file, and that none is a directory", () => {
		const memory = wideSharedMemory(1, 1);
		const host = wasiHost(() => memory);
		new Uint8Array(memory.buffer, 256, 64).fill(0xAB);
		expect(called(host, "fd_filestat_get", 1, 256n)).toBe(SUCCESS);
		expect(Array.from(new Uint8Array(memory.buffer, 256, 64).slice()).every((byte) => byte === 0)).toBe(true);
		expect(called(host, "fd_filestat_get", 9, 256n)).toBe(BAD_DESCRIPTOR);
		for (const name of ["fd_readdir", "path_open", "path_filestat_get", "path_create_directory", "path_remove_directory", "path_unlink_file"]) {
			expect(called(host, name, 1)).toBe(NOT_A_DIRECTORY);
			expect(called(host, name, 9)).toBe(BAD_DESCRIPTOR);
		}
		// A rename names a directory on each side, the first of which is looked at first.
		expect(called(host, "path_rename", 1, 0n, 0n, 2)).toBe(NOT_A_DIRECTORY);
		expect(called(host, "path_rename", 1, 0n, 0n, 9)).toBe(NOT_A_DIRECTORY);
		expect(called(host, "path_rename", 9, 0n, 0n, 1)).toBe(BAD_DESCRIPTOR);
	});
});
