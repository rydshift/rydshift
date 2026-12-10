import { abort, ProcessAbort, ProcessExit, writeStderr } from "../io/io.ts";
import { drop as dropClosure } from "./closure.ts";
import type { Location } from "./location.ts";
import { stdAt } from "./std-site.ts";
import { PANIC_IN_CLEANUP, PANIC_SET_HOOK, PANIC_TAKE_HOOK } from "./std-locations.ts";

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
		/** Where the panic began, where it is known. */
		readonly location?: Location,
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
 * A panic of `message`, begun at `location`, which the panic hook is handed as it begins: Rust's
 * default hook reports it in a program's main thread, so a panic `catch_unwind` stops is
 * reported too, and a hook of the program's runs wherever it panics.
 */
export function panic(message: string, payload: PanicPayload = FORMATTED, hook: Hook = "report", location?: Location): never {
	const reports = hook === "report";
	switch (strategy) {
		case "unwind":
			if (reports) runHook(new PanicHookInfo(message, payload, location), reporting);
			throw new RustPanic(message, payload, location);
		case "abort":
			if (reports) runHook(new PanicHookInfo(message, payload, location), true);
			return abort();
		case "immediate-abort":
			return abort();
	}
}

/**
 * A panic that cannot unwind, as `panic_nounwind` begins one: the hook is handed `message`, a
 * `&'static str`, begun at `location`, and the process aborts.
 */
export function panicNounwind(message: string, location?: Location): never {
	if (strategy === "immediate-abort") return abort();
	runHook(new PanicHookInfo(message, LITERAL, location), reporting);
	writeStderr("thread caused non-unwinding panic. aborting.\n");
	return abort();
}

/** A panic of `message`, a `&'static str` that is its payload, begun at `location`. */
export function panicLiteral(message: string, location?: Location): never {
	return panic(message, LITERAL, "report", location);
}

/** A panic of `message`, a `String` that is its payload, begun at `location`. */
export function panicFormatted(message: string, location?: Location): never {
	return panic(message, FORMATTED, "report", location);
}

/** `std::panic::PanicHookInfo`: what a panic hook is handed of the panic that began. */
export class PanicHookInfo {
	constructor(
		readonly message: string,
		readonly payload: PanicPayload,
		readonly location: Location | undefined,
	) {}
}

/** A panic hook of the program's: what `set_hook` is handed. */
export type PanicHook = (info: PanicHookInfo) => undefined;

/** The hook `set_hook` installed, or none for Rust's default one. */
let installed: PanicHook | null = null;

/** Whether a hook runs, which a panic out of it aborts. */
let hooking = false;

/** Rust's default hook: the report of a panic, where the program's main thread reports them. */
const defaultHook: PanicHook = (info) => {
	if (reporting) writeStderr(panicReport(info.message, info.location));
	return undefined;
};

/** Runs the installed hook, or the default one where `reports`, handed `info`. */
function runHook(info: PanicHookInfo, reports: boolean): undefined {
	if (hooking) {
		writeStderr("thread panicked while processing panic. aborting.\n");
		abort();
	}
	if (installed === null) {
		if (reports) writeStderr(panicReport(info.message, info.location));
		return undefined;
	}
	hooking = true;
	try {
		installed(info);
	} finally {
		hooking = false;
	}
	return undefined;
}

/** `panic::set_hook`, which a thread that is panicking may not call: drops the hook it replaces. */
export function setHook(hook: PanicHook): undefined {
	if (panicking()) panic("cannot modify the panic hook from a panicking thread", LITERAL, "report", stdAt(PANIC_SET_HOOK));
	const replaced = installed;
	installed = hook === defaultHook ? null : hook;
	dropClosure(replaced);
	return undefined;
}

/** `panic::take_hook`: the installed hook, or the default one, leaving the default installed. */
export function takeHook(): PanicHook {
	if (panicking()) panic("cannot modify the panic hook from a panicking thread", LITERAL, "report", stdAt(PANIC_TAKE_HOOK));
	const taken = installed ?? defaultHook;
	installed = null;
	return taken;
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

/** The report of a panic, as the program's main thread writes it, at where it began. */
export function panicReport(message: string, location?: Location): string {
	const at = location === undefined ? "" : ` at ${location.file}:${location.line}:${location.column}`;
	return `\nthread 'main' panicked${at}:\n${message}\n`;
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
	if (reporting) writeStderr(panicReport("panic in a destructor during cleanup", stdAt(PANIC_IN_CLEANUP)));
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
