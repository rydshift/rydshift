import type { Arguments } from "../fmt/arguments.ts";
import { STREAM_DID_NOT, written } from "../fmt/text.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import { stdLocations } from "../lang/std-locations.ts";

interface SyncWriter { writeSync(data: Uint8Array): number }
interface DenoRuntime { stdout: SyncWriter; stderr: SyncWriter; exit(code: number): never; pid: number; kill(pid: number, signal: "SIGABRT"): void }
interface ProcessStream { write(data: string): boolean }
interface ProcessRuntime { stdout: ProcessStream; stderr: ProcessStream; on(event: "exit", listener: () => void): undefined; exit(code: number): never; abort(): never }

declare const Deno: DenoRuntime;
declare const process: ProcessRuntime;

const encoder = new TextEncoder();
let stdoutBuffer = "";
let stderrBuffer = "";

function writeAll(writer: SyncWriter, text: string): undefined {
	const bytes = encoder.encode(text);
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
	let buffer = (error ? stderrBuffer : stdoutBuffer) + text;
	let newline = buffer.indexOf("\n");
	while (newline >= 0) {
		const line = buffer.slice(0, newline);
		if (error) console.error(line); else console.log(line);
		buffer = buffer.slice(newline + 1);
		newline = buffer.indexOf("\n");
	}
	if (error) stderrBuffer = buffer; else stdoutBuffer = buffer;
}

function output(text: string, error: boolean): undefined {
	if (typeof Deno === "undefined" && typeof process === "undefined") {
		consoleWrite(text, error);
		return;
	}
	if (!error) {
		if (stdoutBuffer.length === 0 && text.endsWith("\n")) {
			if (typeof Deno !== "undefined") { writeAll(Deno.stdout, text); return; }
			if (typeof process !== "undefined") { process.stdout.write(text); return; }
		}
		stdoutBuffer += text;
		const newline = stdoutBuffer.lastIndexOf("\n");
		if (newline < 0) return;
		text = stdoutBuffer.slice(0, newline + 1);
		stdoutBuffer = stdoutBuffer.slice(newline + 1);
	}
	if (typeof Deno !== "undefined") { writeAll(error ? Deno.stderr : Deno.stdout, text); return; }
	if (typeof process !== "undefined") { (error ? process.stderr : process.stdout).write(text); return; }
}

/** Writes whatever of a line is waiting on standard output. */
export function flushStdout(): undefined {
	if (stdoutBuffer.length === 0) return;
	const text = stdoutBuffer;
	stdoutBuffer = "";
	if (typeof Deno !== "undefined") { writeAll(Deno.stdout, text); return; }
	if (typeof process !== "undefined") { process.stdout.write(text); return; }
	consoleWrite(text, false);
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
	stdoutBuffer = "";
	stderrBuffer = "";
	if (typeof Deno !== "undefined") Deno.kill(Deno.pid, "SIGABRT");
	if (typeof process !== "undefined") process.abort();
	ended = true;
	throw new ProcessAbort();
}

/** Writes text to standard error, unbuffered like Rust's. */
export function writeStderr(text: string): undefined { output(text, true); }

/** Writes text to standard output, behind whatever of a line is already waiting there. */
export function writeStdout(text: string): undefined { output(text, false); }

export function print(argumentsValue: Arguments): undefined { printed(argumentsValue, false); }
export function eprint(argumentsValue: Arguments): undefined { printed(argumentsValue, true); }

/**
 * Writes `argumentsValue`. What an implementation that fails on its own wrote is written, then
 * the program panics, as Rust's printing does.
 */
function printed(argumentsValue: Arguments, error: boolean): undefined {
	const { text, failed } = written(argumentsValue);
	output(text, error);
	if (failed) panic(STREAM_DID_NOT, LITERAL, "report", stdLocations().text.printFormatterError);
}
export function stdout(): { write: (argumentsValue: Arguments) => void } { return { write: print }; }
export function stderr(): { write: (argumentsValue: Arguments) => void } { return { write: eprint }; }

