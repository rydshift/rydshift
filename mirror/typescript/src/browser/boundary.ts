import { exit, ProcessAbort, ProcessExit, programEnded, writeStderr } from "../io/io.ts";
import { panic, panicReport, reportsPanics, RustPanic } from "../lang/panic.ts";

/** The status a program whose main thread panicked ends with. */
const PANIC_STATUS = 101;

/** Whether `thrown` is Rust's own: a panic, or the end of the program, which no handler stops. */
export function isRust(thrown: unknown): boolean {
	return thrown instanceof RustPanic || thrown instanceof ProcessExit || thrown instanceof ProcessAbort;
}

/** Panics with an exception of the platform's, where nothing in Rust gives it a meaning. */
export function raised(thrown: unknown): never {
	return panic(`the platform threw ${describe(thrown)}`);
}

/** `name: message` of an error, or what the value is written as. */
export function describe(thrown: unknown): string {
	if (thrown instanceof Error) return `${thrown.name}: ${thrown.message}`;
	if (typeof thrown === "object" && thrown !== null && "name" in thrown && "message" in thrown) {
		return `${String(thrown.name)}: ${String(thrown.message)}`;
	}
	return String(thrown);
}

/**
 * Runs `body` where the platform calls into the program, as its main thread: a panic that
 * reaches here is reported as the main thread reports one, and ends the program, after which
 * nothing calls into it.
 */
export function entry<T>(body: () => T): T {
	if (programEnded()) throw new ProcessAbort();
	try {
		return body();
	} catch (thrown) {
		if (thrown instanceof RustPanic) {
			if (!reportsPanics()) writeStderr(panicReport(thrown.message));
			return exit(PANIC_STATUS);
		}
		throw thrown;
	}
}
