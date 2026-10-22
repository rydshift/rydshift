import { Formatter, toString as toStringFormatter } from "../fmt/fmt.ts";
import { exit, inProcess, ProcessExit, writeStderr } from "../io/io.ts";
import { panicReport, reportPanics, RustPanic } from "../lang/panic.ts";
import type { Result } from "../result/index.ts";
import type { Debug } from "../lang/traits.ts";

/** The exit status of a process whose main thread panicked. */
const PANIC_STATUS = 101;

/** Ends the process with `status`; where there is no process, the program is simply over. */
function terminate(status: number): undefined {
	try {
		exit(status);
	} catch (error: unknown) {
		if (!(error instanceof ProcessExit)) throw error;
	}
}

/**
 * Runs `body` as the main thread: a panic is reported on standard error and ends the process
 * with status 101, as in Rust. Rust also prints the panic's source location, which generated
 * code does not carry. A process ends when `main` returns, with whatever threads of its island
 * still run; a page goes on, since what `main` set up there runs when the page calls it.
 */
function mainThread(body: () => undefined): undefined {
	reportPanics();
	try {
		body();
	} catch (error: unknown) {
		if (error instanceof ProcessExit) return;
		if (!(error instanceof RustPanic)) throw error;
		writeStderr(panicReport(error.message));
		terminate(PANIC_STATUS);
		return;
	}
	if (inProcess()) terminate(0);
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
