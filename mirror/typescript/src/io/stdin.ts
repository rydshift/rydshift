// The process's standard input: one `BufReader` of `DEFAULT_BUF_SIZE` bytes over the raw stream,
// which every handle and lock reads, as Rust's `Mutex<BufReader<StdinRaw>>` is. A handle and a
// lock hold nothing of their own. Where there is no stream (a browser), it reads as a closed one:
// nothing, as Rust's `handle_ebadf` reads a closed descriptor.

import { ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import { length, type MutSlice, set } from "../vec/indexing.ts";
import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import type { Debug } from "../lang/traits.ts";
import { type BufReader, bufReaderBufRead, bufReaderRead, DEFAULT_BUF_SIZE, withCapacityBufReader } from "./buffered/reader.ts";
import { madeCount } from "./count.ts";
import { fromKind, type IoError } from "./error.ts";
import { heldReach } from "./read/adapters.ts";
import { lines as linesOf, type Lines } from "./read/iterators.ts";
import { type BufReadRecord, type IoReadRecord, readDefaults, type TextBuffer, type TextHolding } from "./read/defaults.ts";
import type { RustString } from "../string/rust-string.ts";

interface SyncReader { readSync(data: Uint8Array): number | null }
interface DenoInput { stdin: SyncReader }
interface FileSystem { readSync(descriptor: number, data: Uint8Array): number }
interface ProcessInput { getBuiltinModule?(name: "node:fs"): FileSystem }

declare const Deno: DenoInput;
declare const process: ProcessInput;

/** What a failed read of the raw stream reads as: nothing where it is closed, and its kind otherwise. */
function failed(error: unknown): Result<number, IoError> {
	const code = typeof error === "object" && error !== null && "code" in error ? error.code : undefined;
	if (code === "EBADF" || code === "BadResource") return ok(0);
	if (code === "EINTR") return { ok: false, error: fromKind("Interrupted") };
	if (code === "EAGAIN") return { ok: false, error: fromKind("WouldBlock") };
	return { ok: false, error: fromKind("Other") };
}

/** One read of the raw stream into `buf`. */
function readRaw(buf: MutSlice<number>): Result<number, IoError> {
	const bytes = new Uint8Array(length(buf));
	let read: number;
	try {
		if (typeof Deno !== "undefined") read = Deno.stdin.readSync(bytes) ?? 0;
		else if (typeof process !== "undefined" && process.getBuiltinModule !== undefined) {
			read = process.getBuiltinModule("node:fs").readSync(0, bytes);
		} else return ok(0);
	} catch (error) {
		return failed(error);
	}
	for (let index = 0; index < read; index += 1) set(buf, index, bytes[index] ?? 0);
	return ok(read);
}

/** `StdinRaw`: what reads the stream itself, by Rust's defaults of its `read`; its `read_buf`
 * reads into the cursor as it is, which leaves it as initialized as it was. */
const RAW: IoReadRecord<undefined> = { ...readDefaults<undefined>((_raw, buf) => readRaw(buf)), readBuf: (_raw, buf) => readRaw(buf) };

const BUFFER: BufReader<undefined> = withCapacityBufReader(DEFAULT_BUF_SIZE, undefined);
const BUFFERED_READ = bufReaderRead<undefined, undefined>(RAW, heldReach);
const BUFFERED_BUF_READ = bufReaderBufRead<undefined, undefined>(RAW, heldReach);

/**
 * Reads into `bytes` what standard input holds next, through the buffer the program reads it by,
 * so what the program has buffered reaches an island that reads the stream too.
 */
export function readStdinBytes(bytes: Uint8Array): Result<number, IoError> {
	const buf: number[] = new Array<number>(bytes.length).fill(0);
	const read = BUFFERED_READ.read(BUFFER, buf);
	if (!read.ok) return read;
	const count = madeCount(read.value);
	bytes.set(buf.slice(0, count));
	return ok(count);
}

/** `Read` of a handle of standard input, of a shared one and of its lock: the buffer's. */
export const StdinRead: IoReadRecord<unknown> = {
	read: (_handle, buf) => BUFFERED_READ.read(BUFFER, buf),
	readBuf: (_handle, buf, cursor) => BUFFERED_READ.readBuf(BUFFER, buf, cursor),
	readVectored: (_handle, buffers) => BUFFERED_READ.readVectored(BUFFER, buffers),
	isReadVectored: () => BUFFERED_READ.isReadVectored(BUFFER),
	readExact: (_handle, buf) => BUFFERED_READ.readExact(BUFFER, buf),
	readToEnd: (_handle, buf) => BUFFERED_READ.readToEnd(BUFFER, buf),
	readToString: (_handle, buf) => BUFFERED_READ.readToString(BUFFER, buf),
};

/** `BufRead` of standard input's lock: the buffer's. */
export const StdinBufRead: BufReadRecord<unknown> = {
	fillBuf: () => BUFFERED_BUF_READ.fillBuf(BUFFER),
	consume: (_lock, amount) => BUFFERED_BUF_READ.consume(BUFFER, amount),
	readUntil: (_lock, byte, buf) => BUFFERED_BUF_READ.readUntil(BUFFER, byte, buf),
	skipUntil: (_lock, byte) => BUFFERED_BUF_READ.skipUntil(BUFFER, byte),
	readLine: (_lock, buf) => BUFFERED_BUF_READ.readLine(BUFFER, buf),
};

/** `Stdin::read_line`: its lock's. */
export function stdinReadLine(_handle: unknown, buf: TextBuffer): Result<number, IoError> {
	const read = StdinBufRead.readLine(undefined, buf);
	return read.ok ? ok(madeCount(read.value)) : read;
}

/** `Stdin::lines`: the lines of its lock. */
export function stdinLines<T extends string | RustString>(_handle: unknown, text: TextHolding<T>): Lines<unknown, unknown, T> {
	return linesOf<unknown, unknown, T>(undefined, StdinBufRead, heldReach, text);
}

/** `Debug` of a handle and of a lock: their names, and nothing of what they share. */
export const DebugStdin: Debug<unknown> = {
	fmt: (_handle, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "Stdin")),
};

export const DebugStdinLock: Debug<unknown> = {
	fmt: (_lock, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "StdinLock")),
};
