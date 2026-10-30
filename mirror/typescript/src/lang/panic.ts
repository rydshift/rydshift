import { abort, ProcessAbort, ProcessExit, writeStderr } from "../io/io.ts";

export class RustPanic extends Error {
	override readonly name = "RustPanic";

	constructor(message: string) {
		super(message);
	}
}

/** What a panic does, as the program's `panic` strategy says: unwind, or end the process there. */
type Strategy = "unwind" | "abort" | "immediate-abort";

let strategy: Strategy = "unwind";

/** A panic is reported, as Rust's default hook reports one, and ends the process where it is. */
export function abortOnPanic(): undefined {
	strategy = "abort";
}

/** A panic ends the process where it is, and nothing reports it. */
export function abortImmediatelyOnPanic(): undefined {
	strategy = "immediate-abort";
}

export function panic(message: string): never {
	switch (strategy) {
		case "unwind":
			throw new RustPanic(message);
		case "abort":
			writeStderr(panicReport(message));
			return abort();
		case "immediate-abort":
			return abort();
	}
}

/** Whether panics are reported as Rust's default hook reports them: in a program's main thread. */
let reporting = false;

/** How many panics are unwinding through destructors. */
let unwinds = 0;

/**
 * `thread::panicking`: whether what runs is a destructor a panic unwinds through, which is all
 * a panic runs before it ends the thread, since nothing catches one.
 */
export function panicking(): boolean {
	return unwinds > 0;
}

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
	// The end of the program runs nothing more of it, as Rust's `exit` and `abort` run no
	// destructor.
	if (thrown instanceof ProcessExit || thrown instanceof ProcessAbort) return;
	// What is not a panic, such as a suspended future being dropped, runs its cleanup normally.
	if (!(thrown instanceof RustPanic)) {
		cleanup();
		return;
	}
	unwinds += 1;
	try {
		cleanup();
	} catch (error) {
		if (!(error instanceof RustPanic)) throw error;
		abortInCleanup(thrown, error);
	} finally {
		unwinds -= 1;
	}
}

/**
 * What a sequence of drops goes on with when one of them throws `error`: the first panic, which
 * the drops after it run beside as it unwinds (`continueUnwinding` ends that). A second panic
 * out of one of them aborts.
 */
export function continued(previous: unknown, error: unknown): unknown {
	if (previous === undefined) {
		if (error instanceof RustPanic) unwinds += 1;
		return error;
	}
	if (previous instanceof RustPanic) {
		unwinds -= 1;
		if (error instanceof RustPanic) abortInCleanup(previous, error);
	}
	throw error;
}

/** `failure`, the panic a sequence of drops kept (`continued`), to throw once all have run. */
export function continueUnwinding(failure: unknown): unknown {
	if (failure instanceof RustPanic) unwinds -= 1;
	return failure;
}
