import type { Arguments } from "../fmt/arguments.ts";
import { STREAM_DID_NOT, written } from "../fmt/text.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Result } from "../result/index.ts";
import { ok } from "../result/result.ts";
import type { IoError } from "./error.ts";
import type { Slice } from "../vec/indexing.ts";

interface SyncWriter { writeSync(data: Uint8Array): number }
interface DenoRuntime { stdout: SyncWriter; stderr: SyncWriter; exit(code: number): never; pid: number; kill(pid: number, signal: "SIGABRT"): void }
interface ProcessStream { write(data: string | Uint8Array): boolean }
interface ProcessRuntime { stdout: ProcessStream; stderr: ProcessStream; on(event: "exit", listener: () => void): undefined; exit(code: number): never; abort(): never }

declare const Deno: DenoRuntime;
declare const process: ProcessRuntime;

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });
/** What of a line waits on standard output, as bytes: a program may write any. */
let stdoutBuffer: Uint8Array = new Uint8Array(0);
/** What of a line waits on a console that has no process behind it, as text. */
let consoleOutBuffer = "";
let stderrBuffer = "";

function joined(first: Uint8Array, second: Uint8Array): Uint8Array {
	const bytes = new Uint8Array(first.length + second.length);
	bytes.set(first);
	bytes.set(second, first.length);
	return bytes;
}

function writeAll(writer: SyncWriter, bytes: Uint8Array): undefined {
	if (bytes.length === 0) return;
	let offset = writer.writeSync(bytes);
	if (offset <= 0) throw new Error("synchronous output writer made no progress");
	while (offset < bytes.length) {
		const written = writer.writeSync(bytes.subarray(offset));
		if (written <= 0) throw new Error("synchronous output writer made no progress");
		offset += written;
	}
}

function consoleWrite(text: string, error: boolean): undefined {
	let buffer = (error ? stderrBuffer : consoleOutBuffer) + text;
	let newline = buffer.indexOf("\n");
	while (newline >= 0) {
		const line = buffer.slice(0, newline);
		if (error) console.error(line); else console.log(line);
		buffer = buffer.slice(newline + 1);
		newline = buffer.indexOf("\n");
	}
	if (error) stderrBuffer = buffer; else consoleOutBuffer = buffer;
}

function emitted(bytes: Uint8Array, error: boolean): undefined {
	if (typeof Deno !== "undefined") { writeAll(error ? Deno.stderr : Deno.stdout, bytes); return; }
	if (typeof process !== "undefined") (error ? process.stderr : process.stdout).write(bytes);
}

function output(bytes: Uint8Array, error: boolean): undefined {
	if (typeof Deno === "undefined" && typeof process === "undefined") {
		consoleWrite(decoder.decode(bytes), error);
		return;
	}
	if (!error) {
		const newline = bytes.lastIndexOf(0x0a);
		if (newline < 0) {
			stdoutBuffer = joined(stdoutBuffer, bytes);
			return;
		}
		const lines = stdoutBuffer.length === 0 ? bytes.subarray(0, newline + 1) : joined(stdoutBuffer, bytes.subarray(0, newline + 1));
		stdoutBuffer = bytes.slice(newline + 1);
		bytes = lines;
	}
	emitted(bytes, error);
}

/** Writes whatever of a line is waiting on standard output. */
export function flushStdout(): undefined {
	if (typeof Deno === "undefined" && typeof process === "undefined") {
		if (consoleOutBuffer.length === 0) return;
		const text = consoleOutBuffer;
		consoleOutBuffer = "";
		console.log(text);
		return;
	}
	if (stdoutBuffer.length === 0) return;
	const bytes = stdoutBuffer;
	stdoutBuffer = new Uint8Array(0);
	emitted(bytes, false);
}

if (typeof globalThis.addEventListener === "function") globalThis.addEventListener("unload", flushStdout);
else if (typeof process !== "undefined") process.on("exit", flushStdout);

/** Thrown by `exit` where there is no process to end (a browser), to unwind the program. */
export class ProcessExit extends Error {
	override readonly name = "ProcessExit";
	readonly code: number;

	constructor(code: number) {
		super(`process exited with status ${code}`);
		this.code = code;
	}
}

/**
 * Whether the program has ended where there is no process to end (a browser): nothing of it
 * runs after, whatever calls into it.
 */
let ended = false;

export function programEnded(): boolean {
	return ended;
}

/** Whether the program runs as a process, which ends when its `main` returns. */
export function inProcess(): boolean {
	return typeof Deno !== "undefined" || typeof process !== "undefined";
}

/** `std::process::exit`: flushes standard output and ends the process with `code`. */
export function exit(code: number): never {
	flushStdout();
	if (typeof Deno !== "undefined") Deno.exit(code);
	if (typeof process !== "undefined") process.exit(code);
	ended = true;
	throw new ProcessExit(code);
}

/** Thrown by `abort` where there is no process to end (a browser): nothing can stop the program there. */
export class ProcessAbort extends Error {
	override readonly name = "ProcessAbort";

	constructor() {
		super("process aborted");
	}
}

/**
 * Ends the process at once by `SIGABRT`, as Rust aborts: nothing more of the program runs, and
 * whatever of a line was waiting on standard output is lost with the process, as Rust's line
 * buffer is.
 */
export function abort(): never {
	stdoutBuffer = new Uint8Array(0);
	consoleOutBuffer = "";
	stderrBuffer = "";
	if (typeof Deno !== "undefined") Deno.kill(Deno.pid, "SIGABRT");
	if (typeof process !== "undefined") process.abort();
	ended = true;
	throw new ProcessAbort();
}

/** Writes text to standard error, unbuffered like Rust's. */
export function writeStderr(text: string): undefined { output(encoder.encode(text), true); }

/** Writes text to standard output, behind whatever of a line is already waiting there. */
export function writeStdout(text: string): undefined { output(encoder.encode(text), false); }

export function print(argumentsValue: Arguments): undefined { printed(argumentsValue, false); }
export function eprint(argumentsValue: Arguments): undefined { printed(argumentsValue, true); }

/**
 * Writes `argumentsValue`. What an implementation that fails on its own wrote is written, then
 * the program panics, as Rust's printing does.
 */
function printed(argumentsValue: Arguments, error: boolean): undefined {
	const { text, failed } = written(argumentsValue);
	output(encoder.encode(text), error);
	if (failed) panic(STREAM_DID_NOT, LITERAL, "report", stdLocations().text.printFormatterError);
}

/**
 * `io::Write::write_fmt` on a standard stream, or its lock: what `print!` writes, given back as
 * the write's result. The writer is evaluated by the caller and stands for the stream alone.
 */
export function writeFmt<Writer>(_writer: Writer, argumentsValue: Arguments, error: boolean): Result<undefined, IoError> {
	printed(argumentsValue, error);
	return ok(undefined);
}

/** `io::Write::write_all` on a standard stream, or its lock: every byte, as they are. */
export function writeBytes<Writer>(_writer: Writer, bytes: Slice<number>, error: boolean): Result<undefined, IoError> {
	output(Uint8Array.from(bytes), error);
	return ok(undefined);
}

/** `io::Write::write` on a standard stream, or its lock: every byte taken, and their count. */
export function writeCount<Writer>(_writer: Writer, bytes: Slice<number>, error: boolean): Result<number, IoError> {
	output(Uint8Array.from(bytes), error);
	return ok(bytes.length);
}

/** `io::Write::flush` on a standard stream, or its lock: standard error holds nothing back. */
export function flush<Writer>(_writer: Writer, error: boolean): Result<undefined, IoError> {
	if (!error) flushStdout();
	return ok(undefined);
}

