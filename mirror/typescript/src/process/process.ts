import { Formatter, toString as toStringFormatter } from "../fmt/fmt.ts";
import { exit, inProcess, ProcessExit, writeStderr } from "../io/io.ts";
import { reportPanics, RustPanic } from "../lang/panic.ts";
import type { Result } from "../result/result.ts";
import type { Debug } from "../lang/traits.ts";
import { endMainThread, endPanickedMainThread } from "./main-thread-end.ts";

interface DenoRuntime { pid: number }

declare const Deno: DenoRuntime;

/** The exit status of a process whose main thread panicked. */
const PANIC_STATUS = 101;

/** The host process identity, or the one process identity of a page. */
export function id(): number {
	if (typeof Deno !== "undefined") return Deno.pid;
	const host: unknown = Reflect.get(globalThis, "process");
	if (typeof host !== "object" || host === null) return 1;
	const pid: unknown = Reflect.get(host, "pid");
	return typeof pid === "number" ? pid : 1;
}

/** Ends the process with `status`; where there is no process, the program is simply over. */
function terminate(status: number): undefined {
	try {
		exit(status);
	} catch (error: unknown) {
		if (!(error instanceof ProcessExit)) throw error;
	}
}

/**
 * Runs `body` as the main thread: each panic is reported on standard error as it begins, and one
 * that reaches here ends the process with status 101, as in Rust. A process ends when `main` returns, with whatever threads of its island
 * still run; a page goes on, since what `main` set up there runs when the page calls it.
 */
function mainThread(body: () => undefined): undefined {
	reportPanics();
	try {
		body();
	} catch (error: unknown) {
		if (error instanceof ProcessExit) return;
		if (!(error instanceof RustPanic)) throw error;
		// A page goes on after its `main`, and may call into its island again.
		if (inProcess()) endPanickedMainThread(error);
		terminate(PANIC_STATUS);
		return;
	}
	if (inProcess()) {
		endMainThread();
		terminate(0);
	}
}

/** A binary's `fn main()`. */
export function run(main: () => undefined): undefined {
	mainThread(main);
}

/**
 * A binary's `main` that returns a value `report` gives the process's status for, as
 * `Termination` does: a status other than 0 ends the process with it.
 */
export function runReporting<T>(main: () => T, report: (value: T) => number): undefined {
	mainThread(() => {
		const status = report(main());
		if (status !== 0) terminate(status);
	});
}

/** The status `()` ends the process with. */
export function reportUnit(_value: undefined): number {
	return 0;
}

/** The status an `ExitCode` ends the process with: the one it holds. */
export function reportExitCode(code: number): number {
	return code;
}

/**
 * The status a `Result` ends the process with: what `ok` gives for its value, or 1 after the
 * error is printed as `Error: {error:?}`.
 */
export function reportResult<T, E>(ok: (value: T) => number, debug: Debug<E>): (result: Result<T, E>) => number {
	return (result) => {
		if (result.ok) return ok(result.value);
		const formatter = new Formatter();
		debug.fmt(result.error, formatter);
		writeStderr(`Error: ${toStringFormatter(formatter)}\n`);
		return 1;
	};
}

/** A record of `Termination`: the status the value ends the process with, its `ExitCode`. */
export interface Termination<T> {
	report(value: T): number;
}

/** `Termination` of `()`: success. */
export const TerminationUnit: Termination<undefined> = { report: reportUnit };

/** `Termination` of an `ExitCode`: the status it holds. */
export const TerminationExitCode: Termination<number> = { report: reportExitCode };

/** `Termination` of `!` and `Infallible`, which no value has. */
export const TerminationNever: Termination<never> = { report: (value) => value };

/** `Termination` of a `Result`: what `ok` reports of its value, or 1 after the error is printed. */
export function terminationResult<T, E>(ok: Termination<T>, debug: Debug<E>): Termination<Result<T, E>> {
	return { report: reportResult((value: T) => ok.report(value), debug) };
}
