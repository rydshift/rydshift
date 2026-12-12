import { afterEach, describe, expect, it, vi } from "vitest";
import { argsOs, environmentPairs } from "../src/env/env.ts";
import { wideSharedMemory } from "../src/island/memory.ts";
import { control, streamsOf } from "../src/island/threads.ts";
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

/** A host over a memory addressed by 64 bits, as an island has one. */
function hosted(): { host: Host; memory: WebAssembly.Memory } {
	const memory = wideSharedMemory(1, 1);
	return { host: wasiHost(() => memory), memory };
}

/** The host of a thread an island spawned, over the memory its threads share. */
function spawnedThread(): { host: Host; memory: WebAssembly.Memory } {
	const memory = wideSharedMemory(1, 1);
	return { host: wasiHost(() => memory, { memory, spawn: () => 1, spawned: true, streams: streamsOf(control()) }), memory };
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

/** Lays `chunks` out in `memory` with a vector of two 64-bit words for each, and gives where the vectors start. */
function vectors(memory: WebAssembly.Memory, chunks: number[][]): bigint {
	const view = new DataView(memory.buffer);
	const table = 1024;
	let at = 2048;
	chunks.forEach((chunk, index) => {
		new Uint8Array(memory.buffer, at, chunk.length).set(chunk);
		view.setBigUint64(table + index * 16, BigInt(at), true);
		view.setBigUint64(table + index * 16 + 8, BigInt(chunk.length), true);
		at += chunk.length;
	});
	return BigInt(table);
}

/** Writes `chunks` to `descriptor` as an island does, and gives the error number and the count. */
function write(target: { host: Host; memory: WebAssembly.Memory }, descriptor: number, chunks: number[][]): [number, number] {
	const written = 512;
	new DataView(target.memory.buffer).setBigUint64(written, 0xDEADn, true);
	const errno: unknown = imported(target.host, "fd_write")(descriptor, vectors(target.memory, chunks), BigInt(chunks.length), BigInt(written));
	if (typeof errno !== "number") throw new Error("fd_write gave no error number");
	return [errno, Number(new DataView(target.memory.buffer).getBigUint64(written, true))];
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

	it("has no descriptor but the standard ones and a root nothing reaches, and none of them to write to but two", () => {
		const target = hosted();
		streams();
		expect(write(target, 0, [bytes("to stdin")])[0]).toBe(BAD_DESCRIPTOR);
		expect(write(target, 3, [bytes("to the root")])[0]).toBe(NOT_SUPPORTED);
		expect(write(target, 4, [bytes("to nothing")])[0]).toBe(BAD_DESCRIPTOR);
		expect(imported(target.host, "fd_prestat_get")(3, 0n)).toBe(SUCCESS);
		expect(imported(target.host, "fd_prestat_get")(4, 0n)).toBe(BAD_DESCRIPTOR);
		expect(imported(target.host, "fd_prestat_dir_name")(4, 0n, 0n)).toBe(BAD_DESCRIPTOR);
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
		expect(seek(1, 0n, 0, 0n)).toBe(INVALID_SEEK);
		expect(seek(7, 0n, 0, 0n)).toBe(BAD_DESCRIPTOR);
		imported(target.host, "fd_close")(1);
		expect(seek(1, 0n, 0, 0n)).toBe(BAD_DESCRIPTOR);
	});

	it("says what each standard stream may do, and that none is a terminal", () => {
		const target = hosted();
		const view = new DataView(target.memory.buffer);
		const stat = imported(target.host, "fd_fdstat_get");
		const read = (descriptor: number): [unknown, number, number, bigint, bigint] => {
			new Uint8Array(target.memory.buffer, 96, 24).fill(0xAB);
			const errno: unknown = stat(descriptor, 96n);
			return [errno, view.getUint8(96), view.getUint16(98, true), view.getBigUint64(104, true), view.getBigUint64(112, true)];
		};
		expect(read(0)).toStrictEqual([SUCCESS, 0, 0, 2n, 0n]);
		expect(read(1)).toStrictEqual([SUCCESS, 0, 0, 64n, 0n]);
		expect(read(2)).toStrictEqual([SUCCESS, 0, 0, 64n, 0n]);
		expect(stat(7, 96n)).toBe(BAD_DESCRIPTOR);
		imported(target.host, "fd_close")(2);
		expect(stat(2, 96n)).toBe(BAD_DESCRIPTOR);
	});

	it.each([
		["args", argsOs().remaining],
		["environ", environmentPairs().map(([name, value]) => [...name, 0x3d, ...value])],
	])("hands the program's %s, each string after a NUL-ended one", (list, strings) => {
		const target = hosted();
		const view = new DataView(target.memory.buffer);
		expect(imported(target.host, `${list}_sizes_get`)(64n, 72n)).toBe(SUCCESS);
		const size = strings.reduce((total, string) => total + string.length + 1, 0);
		expect([view.getBigUint64(64, true), view.getBigUint64(72, true)]).toStrictEqual([BigInt(strings.length), BigInt(size)]);
		const vector = 128;
		const start = vector + strings.length * 8;
		expect(imported(target.host, `${list}_get`)(BigInt(vector), BigInt(start))).toBe(SUCCESS);
		const memory = new Uint8Array(target.memory.buffer);
		const read = strings.map((_, index) => {
			const at = Number(view.getBigUint64(vector + index * 8, true));
			return Array.from(memory.subarray(at, memory.indexOf(0, at)));
		});
		expect(read).toStrictEqual(strings.map((string) => [...string]));
		expect(memory[start + size - 1]).toBe(0);
	});

	it("tells the time of the two clocks it has, in nanoseconds", () => {
		const target = hosted();
		const clock = imported(target.host, "clock_time_get");
		const view = new DataView(target.memory.buffer);
		const before = BigInt(Date.now()) * 1_000_000n;
		expect(clock(0, 0n, 128n)).toBe(SUCCESS);
		const wall = view.getBigUint64(128, true);
		const after = BigInt(Date.now() + 1) * 1_000_000n;
		expect(wall >= before && wall <= after).toBe(true);
		expect(clock(1, 0n, 136n)).toBe(SUCCESS);
		const first = view.getBigUint64(136, true);
		expect(clock(1, 0n, 136n)).toBe(SUCCESS);
		expect(view.getBigUint64(136, true) >= first).toBe(true);
		view.setBigUint64(144, 99n, true);
		expect(clock(2, 0n, 144n)).toBe(INVALID);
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
		expect(imported(target.host, "poll_oneoff")(256n, 512n, 2n, 640n)).toBe(SUCCESS);
		expect(performance.now() - start).toBeGreaterThanOrEqual(30);
		expect(view.getBigUint64(640, true)).toBe(1n);
		expect(events(view, 512, 1)).toStrictEqual([[0x1234n, SUCCESS, 0]]);
	});

	it("answers at once a clock already past, and a standard stream, which is always ready", () => {
		const target = hosted();
		const view = new DataView(target.memory.buffer);
		subscribe(view, 256, 1n, { clock: 1, timeout: 0n, absolute: true });
		expect(imported(target.host, "poll_oneoff")(256n, 512n, 1n, 640n)).toBe(SUCCESS);
		expect(events(view, 512, Number(view.getBigUint64(640, true)))).toStrictEqual([[1n, SUCCESS, 0]]);
		subscribe(view, 256, 2n, { stream: 0 });
		subscribe(view, 304, 3n, { clock: 1, timeout: 10_000_000_000n, absolute: false });
		subscribe(view, 352, 4n, { clock: 9, timeout: 0n, absolute: false });
		expect(imported(target.host, "poll_oneoff")(256n, 512n, 3n, 640n)).toBe(SUCCESS);
		expect(events(view, 512, Number(view.getBigUint64(640, true)))).toStrictEqual([[2n, SUCCESS, 1], [4n, INVALID, 0]]);
		expect(imported(target.host, "poll_oneoff")(256n, 512n, 0n, 640n)).toBe(INVALID);
	});

	it("fills the bytes asked for with random ones, past what the platform makes at a time, and no others", () => {
		const memory = wideSharedMemory(3, 3);
		const host = wasiHost(() => memory);
		const bytes = new Uint8Array(memory.buffer);
		bytes.fill(7);
		const start = 100;
		const length = 70_000;
		expect(imported(host, "random_get")(BigInt(start), BigInt(length))).toBe(SUCCESS);
		expect([bytes[start - 1], bytes[start + length]]).toStrictEqual([7, 7]);
		// A thousand bytes that are all still what they were is a chance of one in 256 to the thousandth.
		const unchanged = (from: number) => bytes.subarray(from, from + 1000).every((byte) => byte === 7);
		expect([unchanged(start), unchanged(start + length - 1000)]).toStrictEqual([false, false]);
		expect(imported(host, "random_get")(BigInt(start), 0n)).toBe(SUCCESS);
		expect(host.failure).toBeUndefined();
	});

	it("has nothing to give way to when a thread yields", () => {
		expect(imported(hosted().host, "sched_yield")()).toBe(SUCCESS);
	});

	it("gives an island compiled for threads its memory and the start of a thread", () => {
		const target = spawnedThread();
		expect(target.host.imports.env?.memory).toBe(target.memory);
		const spawn = target.host.imports.wasi?.["thread-spawn"];
		expect(typeof spawn === "function" ? spawn(5n) : undefined).toBe(1);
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

/** What the host gives an island's standard library under `name`, of the module `rydshift`. */
function hostErrors(host: Host, name: string): Function {
	const value = host.imports["rydshift"]?.[name];
	if (typeof value !== "function") throw new Error(`the host provides no \`${name}\``);
	return value;
}

describe("the errors of the operating system an island reads as its host's", () => {
	it("gives the host's number of each of WASI's, and none for none", () => {
		const target = hosted();
		const code = hostErrors(target.host, "os_code");
		// EBADF and EINVAL are 9 and 22 on every platform the runtime has a table for.
		expect(code(BAD_DESCRIPTOR)).toBe(9);
		expect(code(INVALID)).toBe(22);
		expect(code(SUCCESS)).toBe(0);
		expect(target.host.failure).toBeUndefined();
	});

	it("keeps for the island's caller a number of WASI's that names nothing", () => {
		const target = hosted();
		expect(hostErrors(target.host, "os_code")(200)).toBe(200);
		expect(String(target.host.failure?.cause)).toContain("WASI's error 200");
	});

	it("gives where `ErrorKind` declares the kind of each of the host's", () => {
		const kind = hostErrors(hosted().host, "os_kind");
		// NotFound, then PermissionDenied, then Uncategorized for a number the host names nothing.
		expect(kind(2)).toBe(0);
		expect(kind(13)).toBe(1);
		expect(kind(100000)).toBe(43);
	});

	it("writes as much of the text as fits, and gives its whole length", () => {
		const target = hosted();
		const text = hostErrors(target.host, "os_text");
		const whole = new TextEncoder().encode("No such file or directory");
		expect(text(2, 64n, 256n)).toBe(BigInt(whole.length));
		expect([...new Uint8Array(target.memory.buffer, 64, whole.length)]).toStrictEqual([...whole]);
		new Uint8Array(target.memory.buffer).fill(0, 512, 600);
		expect(text(2, 512n, 5n)).toBe(BigInt(whole.length));
		expect([...new Uint8Array(target.memory.buffer, 512, 6)]).toStrictEqual([...whole.subarray(0, 5), 0]);
	});

	it("is read from a thread the island spawned too", () => {
		const target = spawnedThread();
		expect(hostErrors(target.host, "os_code")(BAD_DESCRIPTOR)).toBe(9);
		expect(target.host.failure).toBeUndefined();
	});
});
