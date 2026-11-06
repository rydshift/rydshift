import { abort, ProcessAbort, ProcessExit, writeStderr } from "../io/io.ts";

/**
 * What a panic carries, as Rust's payload is chosen: the message of a `panic!` that formats
 * nothing is its `&'static str`, one that formats is a `String`, and `panic_any` and
 * `resume_unwind` carry the `Box<dyn Any + Send>` they are handed.
 */
export type PanicPayload =
	| { readonly kind: "literal" }
	| { readonly kind: "formatted" }
	| { readonly kind: "value"; readonly object: PayloadValue };

/** The `Box<dyn Any + Send>` a panic was handed: the value and the vtable of its type. */
export interface PayloadValue {
	readonly data: unknown;
	readonly vtable: { readonly typeId: string; readonly Any: { readonly typeId: string } };
}

/** Whether Rust's hook reports a panic as it begins: `resume_unwind` hands on one it reported. */
export type Hook = "report" | "silent";

/** The payload of a panic whose message is a `String`, as one that formats a value is. */
export const FORMATTED: PanicPayload = { kind: "formatted" };

/** The payload of a panic whose message is a `&'static str`, as one that formats nothing is. */
export const LITERAL: PanicPayload = { kind: "literal" };

export class RustPanic extends Error {
	override readonly name = "RustPanic";

	constructor(
		message: string,
		readonly payload: PanicPayload = FORMATTED,
	) {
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

/**
 * A panic of `message`, which Rust's hook reports as it begins, in a program's main thread, so a
 * panic `catch_unwind` stops is reported too.
 */
export function panic(message: string, payload: PanicPayload = FORMATTED, hook: Hook = "report"): never {
	const reports = hook === "report";
	switch (strategy) {
		case "unwind":
			if (reports && reporting) writeStderr(panicReport(message));
			throw new RustPanic(message, payload);
		case "abort":
			if (reports) writeStderr(panicReport(message));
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

/** Whether the hook reports each panic as it begins, as a program's main thread does. */
export function reportsPanics(): boolean {
	return reporting;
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

/**
 * Aborts on a panic out of a destructor run while another unwinds, both of which the hook
 * reported as they began.
 */
function abortInCleanup(): never {
	if (reporting) writeStderr(panicReport("panic in a destructor during cleanup"));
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
		abortInCleanup();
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
		if (error instanceof RustPanic) abortInCleanup();
	}
	throw error;
}

/** `failure`, the panic a sequence of drops kept (`continued`), to throw once all have run. */
export function continueUnwinding(failure: unknown): unknown {
	if (failure instanceof RustPanic) unwinds -= 1;
	return failure;
}
