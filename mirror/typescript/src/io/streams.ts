// Standard output and standard error as Rust writes them: standard output a `LineWriter` of a
// kibibyte over the raw stream, made at its first write, so a write counts and holds back what
// Rust's does; standard error the raw stream itself. A `write_fmt` of either writes each piece by
// `write_all`, failing where the standard library's own instance does.

import type { Arguments } from "../fmt/arguments.ts";
import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import { shown } from "../fmt/text.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import { stdAt } from "../lang/std-site.ts";
import { PRINT_FORMATTER_ERROR, PRINT_STDERR, PRINT_STDOUT } from "../lang/std-locations.ts";
import type { Location } from "../lang/location.ts";
import type { Debug } from "../lang/traits.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { arrayOf, length } from "../vec/indexing.ts";
import { Display as DisplayIoError, type IoError } from "./error.ts";
import { flushOnDropLineWriter, type LineWriter, LineWriterWrite, withCapacityLineWriter } from "./buffered/line-writer.ts";
import { heldReach } from "./read/adapters.ts";
import { OK } from "./read/defaults.ts";
import { defaultWriteAllVectored } from "./vectored.ts";
import { type IoWriteRecord, writeFmtPieces } from "./write.ts";
import { discardConsole, flushConsole, rawWrite } from "./io.ts";

/** How many buffers one `writev` takes, as Rust's `max_iov` has it. */
const MAX_IOV = 1024;

/** `StdoutRaw` and `StderrRaw`: the stream itself, which takes every byte it is handed. */
function rawRecord(error: boolean): IoWriteRecord<unknown> {
	const record: IoWriteRecord<unknown> = {
		write(_raw, bytes) {
			rawWrite(arrayOf(bytes), error);
			return ok(length(bytes));
		},
		// One `writev` of the first buffers it takes.
		writeVectored(_raw, buffers) {
			const bytes = arrayOf(buffers).slice(0, MAX_IOV).flatMap((buffer) => arrayOf(buffer));
			rawWrite(bytes, error);
			return ok(bytes.length);
		},
		isWriteVectored: () => true,
		flush: () => OK,
		writeAll(_raw, bytes) {
			rawWrite(arrayOf(bytes), error);
			return OK;
		},
		writeAllVectored: (raw, buffers) => defaultWriteAllVectored(record, raw, buffers),
		writeFmt: (raw, argumentsValue) => writeFmtPieces(record, raw, argumentsValue, stdAt(PRINT_FORMATTER_ERROR)),
	};
	return record;
}

const STDOUT_RAW = rawRecord(false);

/** Standard output's line writer, made at its first write. */
let line: LineWriter<undefined> | undefined;

function stdoutLine(): LineWriter<undefined> {
	line ??= withCapacityLineWriter(1024, undefined, STDOUT_RAW, heldReach);
	return line;
}

/** `io::Write` of standard output's handle and its lock: its line writer's. */
export const StdoutWrite: IoWriteRecord<unknown> = {
	write: (_handle, bytes) => LineWriterWrite.write(stdoutLine(), bytes),
	writeVectored: (_handle, buffers) => LineWriterWrite.writeVectored(stdoutLine(), buffers),
	isWriteVectored: () => LineWriterWrite.isWriteVectored(stdoutLine()),
	flush: () => LineWriterWrite.flush(stdoutLine()),
	writeAll: (_handle, bytes) => LineWriterWrite.writeAll(stdoutLine(), bytes),
	writeAllVectored: (_handle, buffers) => LineWriterWrite.writeAllVectored(stdoutLine(), buffers),
	writeFmt: (handle, argumentsValue) => writeFmtPieces(StdoutWrite, handle, argumentsValue, stdAt(PRINT_FORMATTER_ERROR)),
};

/** `io::Write` of standard error's handle and its lock: the raw stream's. */
export const StderrWrite: IoWriteRecord<unknown> = rawRecord(true);

/** Writes what standard output's line writer buffers, as Rust's cleanup does as the process ends:
 * nothing where a write of it panicked, and its failure ignored. */
export function flushStdout(): undefined {
	if (line !== undefined) flushOnDropLineWriter(line);
	flushConsole();
}

/** What standard output buffers lost with the process, as an abort loses Rust's. */
export function discardStdout(): undefined {
	line?.inner.buf.splice(0);
	discardConsole();
}

if (typeof globalThis.addEventListener === "function") globalThis.addEventListener("unload", flushStdout);
else if (typeof process !== "undefined") process.on("exit", flushStdout);

interface ProcessEvents { on(event: "exit", listener: () => void): undefined }
declare const process: ProcessEvents;

/** `print_to`'s panic: `failed printing to {label}: {error}`. */
function failedPrinting(label: string, error: IoError, location: Location): never {
	return panic(`failed printing to ${label}: ${shown(error, DisplayIoError.fmt)}`, FORMATTED, "report", location);
}

/** `print!`: `write_fmt` to standard output, a failure of the stream raised. */
export function print(argumentsValue: Arguments): undefined {
	const result = StdoutWrite.writeFmt(undefined, argumentsValue);
	if (!result.ok) failedPrinting("stdout", result.error, stdAt(PRINT_STDOUT));
}

/** `eprint!`: `write_fmt` to standard error, a failure of the stream raised. */
export function eprint(argumentsValue: Arguments): undefined {
	const result = StderrWrite.writeFmt(undefined, argumentsValue);
	if (!result.ok) failedPrinting("stderr", result.error, stdAt(PRINT_STDERR));
}

const encoder = new TextEncoder();

/** Writes text to standard output by `write_all`, behind what its line writer holds: what an
 * island writes there, which is the same program's output. */
export function writeStdout(text: string): Result<undefined, IoError> {
	return StdoutWrite.writeAll(undefined, Array.from(encoder.encode(text)));
}

/** `Debug` of a stream or its lock: its name, and nothing of what it shares or holds. */
function named(name: string): Debug<unknown> {
	return { fmt: (_stream, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, name)) };
}

export const DebugStdout: Debug<unknown> = named("Stdout");
export const DebugStdoutLock: Debug<unknown> = named("StdoutLock");
export const DebugStderr: Debug<unknown> = named("Stderr");
export const DebugStderrLock: Debug<unknown> = named("StderrLock");
