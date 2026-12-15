// The process's raw standard streams, its end and its abort. What standard output buffers is its
// line writer's (`streams.ts`); a console with no process behind it shows each line whole.
import { discardStdout, flushStdout } from "./streams.ts";

interface SyncWriter { writeSync(data: Uint8Array): number }
interface DenoRuntime { stdout: SyncWriter; stderr: SyncWriter; exit(code: number): never; pid: number; kill(pid: number, signal: "SIGABRT"): void }
interface ProcessStream { write(data: string | Uint8Array): boolean }
interface ProcessRuntime {
	stdout: ProcessStream;
	stderr: ProcessStream;
	pid: number;
	exit(code: number): never;
	abort(): never;
	kill(pid: number, signal: number): boolean;
}

declare const Deno: DenoRuntime;
declare const process: ProcessRuntime;

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });
/** What of a line waits on a console that has no process behind it, as text. */
let consoleOutBuffer = "";
let stderrBuffer = "";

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

/** Writes `bytes` to the raw stream, standard error's where `error`: the process's, or a
 * console's a line at a time. */
export function rawWrite(bytes: readonly number[], error: boolean): undefined {
	if (typeof Deno === "undefined" && typeof process === "undefined") {
		consoleWrite(decoder.decode(Uint8Array.from(bytes)), error);
		return;
	}
	emitted(Uint8Array.from(bytes), error);
}

/** Shows what of a line waits on a console. */
export function flushConsole(): undefined {
	if (consoleOutBuffer.length === 0) return;
	const text = consoleOutBuffer;
	consoleOutBuffer = "";
	console.log(text);
}

/** What of a line waits on a console, lost with the program. */
export function discardConsole(): undefined {
	consoleOutBuffer = "";
	stderrBuffer = "";
}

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

const endings: (() => void)[] = [];

/** Runs `ending` as the process ends, however it does: what the system would hold past it, as
 * what a pipe holds, is handed over then. */
export function beforeProcessEnds(ending: () => void): undefined {
	endings.push(ending);
}

function endProcess(): undefined {
	for (let ending = endings.pop(); ending !== undefined; ending = endings.pop()) ending();
}

/** `std::process::exit`: flushes standard output and ends the process with `code`. */
export function exit(code: number): never {
	flushStdout();
	endProcess();
	if (typeof Deno !== "undefined") Deno.exit(code);
	if (typeof process !== "undefined") process.exit(code);
	ended = true;
	throw new ProcessExit(code);
}

/**
 * Ends the process at once as the wait status `status` says another did: with its exit code, or by
 * the signal that ended it. What of a line was waiting on standard output is lost.
 */
export function exitAs(status: number): never {
	discardStdout();
	endProcess();
	const signal = status & 0x7f;
	const code = signal === 0 ? (status >> 8) & 0xff : 128 + signal;
	if (typeof process !== "undefined" && signal !== 0) process.kill(process.pid, signal);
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
	discardStdout();
	endProcess();
	if (typeof Deno !== "undefined") Deno.kill(Deno.pid, "SIGABRT");
	if (typeof process !== "undefined") process.abort();
	ended = true;
	throw new ProcessAbort();
}

/** Writes text to standard error, unbuffered like Rust's. */
export function writeStderr(text: string): undefined {
	rawWrite(Array.from(encoder.encode(text)), true);
}
