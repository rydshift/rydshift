import { afterEach, describe, expect, it, vi } from "vitest";
import { type Host, wasiHost } from "../src/island/wasi.ts";
import { decoded } from "./island-probe.ts";

const MODULE = "wasi_snapshot_preview1";
// The error numbers of WASI the host answers with.
const SUCCESS = 0;
const BAD_DESCRIPTOR = 8;
const ILLEGAL_SEQUENCE = 25;
const INVALID = 28;
const IO = 29;
const NOT_SUPPORTED = 58;
const INVALID_SEEK = 70;

/** A host over a memory of its own, as an island would have one. */
function hosted(): { host: Host; memory: WebAssembly.Memory } {
	const memory = new WebAssembly.Memory({ initial: 1 });
	return { host: wasiHost(() => memory), memory };
}

/** The host of a thread an island spawned, over the memory its threads share. */
function spawnedThread(): { host: Host; memory: WebAssembly.Memory } {
	const memory = new WebAssembly.Memory({ initial: 1, maximum: 1, shared: true });
	return { host: wasiHost(() => memory, { memory, spawn: () => 1, spawned: true }), memory };
}

/** Lays out a subscription of `poll_oneoff` at `at`: to a clock, or to a stream. */
function subscribe(view: DataView, at: number, userdata: bigint, subscription: { clock: number; timeout: bigint; absolute: boolean } | { stream: number }): undefined {
	view.setBigUint64(at, userdata, true);
	if ("clock" in subscription) {
		view.setUint8(at + 8, 0);
		view.setUint32(at + 16, subscription.clock, true);
		view.setBigUint64(at + 24, subscription.timeout, true);
		view.setUint16(at + 40, subscription.absolute ? 1 : 0, true);
	} else {
		view.setUint8(at + 8, 1);
		view.setUint32(at + 16, subscription.stream, true);
	}
}

/** The events `poll_oneoff` wrote at `at`, `count` of them: each one's userdata, error and type. */
function events(view: DataView, at: number, count: number): [bigint, number, number][] {
	return Array.from({ length: count }, (_, index) => {
		const event = at + index * 32;
		return [view.getBigUint64(event, true), view.getUint16(event + 8, true), view.getUint8(event + 10)];
	});
}

/** What the host gives an island under `name`. */
function imported(host: Host, name: string): Function {
	const value = host.imports[MODULE]?.[name];
	if (typeof value !== "function") throw new Error(`the host provides no \`${name}\``);
	return value;
}

/** Lays `chunks` out in `memory` with a vector for each, and gives where the vectors start. */
function vectors(memory: WebAssembly.Memory, chunks: number[][]): number {
	const view = new DataView(memory.buffer);
	const table = 1024;
	let at = 2048;
	chunks.forEach((chunk, index) => {
		new Uint8Array(memory.buffer, at, chunk.length).set(chunk);
		view.setUint32(table + index * 8, at, true);
		view.setUint32(table + index * 8 + 4, chunk.length, true);
		at += chunk.length;
	});
	return table;
}

/** Writes `chunks` to `descriptor` as an island does, and gives the error number and the count. */
function write(target: { host: Host; memory: WebAssembly.Memory }, descriptor: number, chunks: number[][]): [number, number] {
	const written = 512;
	new DataView(target.memory.buffer).setUint32(written, 0xDEAD, true);
	const errno: unknown = imported(target.host, "fd_write")(descriptor, vectors(target.memory, chunks), chunks.length, written);
	if (typeof errno !== "number") throw new Error("fd_write gave no error number");
	return [errno, new DataView(target.memory.buffer).getUint32(written, true)];
}

function bytes(text: string): number[] {
	return Array.from(new TextEncoder().encode(text));
}

/** What reaches the process's two streams from here on. */
function streams(): { output: () => string; errors: () => string } {
	let output = "";
	let errors = "";
	vi.spyOn(process.stdout, "write").mockImplementation((text) => {
		output += decoded(text);
		return true;
	});
	vi.spyOn(process.stderr, "write").mockImplementation((text) => {
		errors += decoded(text);
		return true;
	});
	return { output: () => output, errors: () => errors };
}

afterEach(() => {
	vi.restoreAllMocks();
});

describe("what an island is given in place of an operating system", () => {
	it("writes each vector of a write, in order, and says how much it wrote", () => {
		const target = hosted();
		const written = streams();
		expect(write(target, 1, [bytes("one "), [], bytes("two\n")])).toStrictEqual([SUCCESS, 8]);
		expect(write(target, 2, [bytes("to the other stream\n")])).toStrictEqual([SUCCESS, 20]);
		expect(written.output()).toBe("one two\n");
		expect(written.errors()).toBe("to the other stream\n");
	});

	it("holds the start of a character until its end is written", () => {
		const target = hosted();
		const written = streams();
		expect(write(target, 2, [[0xE2, 0x82]])).toStrictEqual([SUCCESS, 2]);
		expect(written.errors()).toBe("");
		expect(write(target, 2, [[0xAC, 0x0A]])).toStrictEqual([SUCCESS, 2]);
		expect(written.errors()).toBe("\u{20AC}\n");
	});

	it("refuses bytes that are not text, and writes what follows them", () => {
		const target = hosted();
		const written = streams();
		expect(write(target, 2, [[0xFF, 0x41]])).toStrictEqual([ILLEGAL_SEQUENCE, 0xDEAD]);
		expect(write(target, 2, [bytes("after\n")])).toStrictEqual([SUCCESS, 6]);
		expect(written.errors()).toBe("after\n");
		expect(target.host.failure).toBeUndefined();
	});

	it("has no descriptor but the standard ones, and none of them to write to but two", () => {
		const target = hosted();
		streams();
		expect(write(target, 0, [bytes("to stdin")])[0]).toBe(BAD_DESCRIPTOR);
		expect(write(target, 3, [bytes("to nothing")])[0]).toBe(BAD_DESCRIPTOR);
		expect(imported(target.host, "fd_prestat_get")(3, 0)).toBe(BAD_DESCRIPTOR);
		expect(imported(target.host, "fd_prestat_dir_name")(3, 0, 0)).toBe(BAD_DESCRIPTOR);
	});

	it("closes a descriptor once, and nothing is written to it after", () => {
		const target = hosted();
		const written = streams();
		const close = imported(target.host, "fd_close");
		expect(close(1)).toBe(SUCCESS);
		expect(close(1)).toBe(BAD_DESCRIPTOR);
		expect(close(9)).toBe(BAD_DESCRIPTOR);
		expect(write(target, 1, [bytes("too late\n")])[0]).toBe(BAD_DESCRIPTOR);
		expect(written.output()).toBe("");
		expect(write(target, 2, [bytes("still open\n")])[0]).toBe(SUCCESS);
	});

	it("says a stream has no position to move", () => {
		const target = hosted();
		const seek = imported(target.host, "fd_seek");
		expect(seek(1, 0n, 0, 0)).toBe(INVALID_SEEK);
		expect(seek(7, 0n, 0, 0)).toBe(BAD_DESCRIPTOR);
		imported(target.host, "fd_close")(1);
		expect(seek(1, 0n, 0, 0)).toBe(BAD_DESCRIPTOR);
	});

	it("has no environment", () => {
		const target = hosted();
		const view = new DataView(target.memory.buffer);
		view.setUint32(64, 7, true);
		view.setUint32(68, 7, true);
		expect(imported(target.host, "environ_sizes_get")(64, 68)).toBe(SUCCESS);
		expect([view.getUint32(64, true), view.getUint32(68, true)]).toStrictEqual([0, 0]);
		expect(imported(target.host, "environ_get")(64, 68)).toBe(SUCCESS);
	});

	it("tells the time of the two clocks it has, in nanoseconds", () => {
		const target = hosted();
		const clock = imported(target.host, "clock_time_get");
		const view = new DataView(target.memory.buffer);
		const before = BigInt(Date.now()) * 1_000_000n;
		expect(clock(0, 0n, 128)).toBe(SUCCESS);
		const wall = view.getBigUint64(128, true);
		const after = BigInt(Date.now() + 1) * 1_000_000n;
		expect(wall >= before && wall <= after).toBe(true);
		expect(clock(1, 0n, 136)).toBe(SUCCESS);
		const first = view.getBigUint64(136, true);
		expect(clock(1, 0n, 136)).toBe(SUCCESS);
		expect(view.getBigUint64(136, true) >= first).toBe(true);
		view.setBigUint64(144, 99n, true);
		expect(clock(2, 0n, 144)).toBe(INVALID);
		expect(view.getBigUint64(144, true)).toBe(99n);
	});

	it("never throws into the island: what it could not do is kept for the island's caller", () => {
		const target = hosted();
		const broken = new Error("the pipe is closed");
		vi.spyOn(process.stderr, "write").mockImplementation(() => {
			throw broken;
		});
		expect(write(target, 2, [bytes("lost\n")])).toStrictEqual([IO, 0xDEAD]);
		expect(target.host.failure).toStrictEqual({ cause: broken });
	});

	it("ends the process where the island says to, with what was written before it", () => {
		const target = hosted();
		const written = streams();
		const ended = vi.spyOn(process, "exit").mockImplementation((code) => {
			throw new Error(`the process ended with ${String(code)}`);
		});
		expect(write(target, 1, [bytes("a line left open")])[0]).toBe(SUCCESS);
		expect(written.output()).toBe("");
		expect(() => imported(target.host, "proc_exit")(3)).toThrow("the process ended with 3");
		expect(ended).toHaveBeenCalledWith(3);
		expect(written.output()).toBe("a line left open");
	});

	it("sleeps until the first clock it waits on is due, and answers that one", () => {
		const target = hosted();
		const view = new DataView(target.memory.buffer);
		subscribe(view, 256, 0x1234n, { clock: 1, timeout: 30_000_000n, absolute: false });
		subscribe(view, 304, 0x5678n, { clock: 1, timeout: 10_000_000_000n, absolute: false });
		const start = performance.now();
		expect(imported(target.host, "poll_oneoff")(256, 512, 2, 640)).toBe(SUCCESS);
		expect(performance.now() - start).toBeGreaterThanOrEqual(30);
		expect(view.getUint32(640, true)).toBe(1);
		expect(events(view, 512, 1)).toStrictEqual([[0x1234n, SUCCESS, 0]]);
	});

	it("answers at once a clock already past, and a stream it cannot wait on", () => {
		const target = hosted();
		const view = new DataView(target.memory.buffer);
		subscribe(view, 256, 1n, { clock: 1, timeout: 0n, absolute: true });
		expect(imported(target.host, "poll_oneoff")(256, 512, 1, 640)).toBe(SUCCESS);
		expect(events(view, 512, view.getUint32(640, true))).toStrictEqual([[1n, SUCCESS, 0]]);
		subscribe(view, 256, 2n, { stream: 0 });
		subscribe(view, 304, 3n, { clock: 1, timeout: 10_000_000_000n, absolute: false });
		subscribe(view, 352, 4n, { clock: 9, timeout: 0n, absolute: false });
		expect(imported(target.host, "poll_oneoff")(256, 512, 3, 640)).toBe(SUCCESS);
		expect(events(view, 512, view.getUint32(640, true))).toStrictEqual([[2n, NOT_SUPPORTED, 1], [4n, INVALID, 0]]);
		expect(imported(target.host, "poll_oneoff")(256, 512, 0, 640)).toBe(INVALID);
	});

	it("has nothing to give way to when a thread yields", () => {
		expect(imported(hosted().host, "sched_yield")()).toBe(SUCCESS);
	});

	it("gives an island compiled for threads its memory and the start of a thread", () => {
		const target = spawnedThread();
		expect(target.host.imports.env?.memory).toBe(target.memory);
		const spawn = target.host.imports.wasi?.["thread-spawn"];
		expect(typeof spawn === "function" ? spawn(5) : undefined).toBe(1);
		expect(hosted().host.imports.wasi).toBeUndefined();
	});

	it("writes what a spawned thread writes at once, a line left open too", () => {
		const target = spawnedThread();
		const written = streams();
		expect(write(target, 1, [bytes("half a line")])).toStrictEqual([SUCCESS, 11]);
		expect(written.output()).toBe("half a line");
	});

	it("aborts where a spawned thread asks to end the process, which only the program's thread can", () => {
		const target = spawnedThread();
		const written = streams();
		vi.spyOn(process, "abort").mockImplementation(() => {
			throw new Error("the process aborted");
		});
		expect(() => imported(target.host, "proc_exit")(4)).toThrow("the process aborted");
		expect(written.errors()).toContain("`std::process::exit(4)` on a thread the island spawned");
	});
});
