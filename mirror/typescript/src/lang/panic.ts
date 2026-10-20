import { abort, writeStderr } from "../io/io.ts";

export class RustPanic extends Error {
	override readonly name = "RustPanic";

	constructor(message: string) {
		super(message);
	}
}

export function panic(message: string): never {
	throw new RustPanic(message);
}

/** Whether panics are reported as Rust's default hook reports them: in a program's main thread. */
let reporting = false;

/** A program's main thread reports its panics; a library's caller sees them thrown. */
export function reportPanics(): undefined {
	reporting = true;
}

/** The report of a panic, as the program's main thread writes it. */
export function panicReport(message: string): string {
	return `\nthread 'main' panicked:\n${message}\n`;
}

/**
 * Runs `body`, then `finalizer` however `body` ends: when it panics, `finalizer` runs as the
 * destructors of an unwinding scope do (`unwinding`).
 */
export function withCleanup<R>(body: () => R, finalizer: () => void): R {
	let result: R;
	try {
		result = body();
	} catch (error) {
		unwinding(error, finalizer);
		throw error;
	}
	finalizer();
	return result;
}

/** Aborts on `second`, a panic out of a destructor run while `first` unwinds. */
function abortInCleanup(first: RustPanic, second: RustPanic): never {
	if (reporting) {
		writeStderr(`${panicReport(first.message)}${panicReport(second.message)}${panicReport("panic in a destructor during cleanup")}`);
	}
	writeStderr("thread caused non-unwinding panic. aborting.\n");
	return abort();
}

/**
 * Runs `cleanup`, the destructors a scope runs while `thrown` unwinds through it. A panic out
 * of one of them ends the process, as Rust aborts on a panic in a destructor during cleanup.
 */
export function unwinding(thrown: unknown, cleanup: () => void): undefined {
	// What is not a panic, such as a suspended future being dropped, runs its cleanup normally.
	if (!(thrown instanceof RustPanic)) {
		cleanup();
		return;
	}
	try {
		cleanup();
	} catch (error) {
		if (!(error instanceof RustPanic)) throw error;
		abortInCleanup(thrown, error);
	}
}

/**
 * What a sequence of drops goes on with when one of them throws `error`: the first panic, which
 * the drops after it run beside as it unwinds. A second panic out of one of them aborts.
 */
export function continued(previous: unknown, error: unknown): unknown {
	if (previous === undefined) return error;
	if (previous instanceof RustPanic && error instanceof RustPanic) abortInCleanup(previous, error);
	throw error;
}
