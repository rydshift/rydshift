import { Closure } from "../lang/index.ts";
import { panic } from "../lang/panic.ts";
import { entry } from "./boundary.ts";
import type { HostFunction } from "./globals.ts";

/** How a callback may be called, by the `Fn` trait of the closure behind it. */
export type CallbackKind = "shared" | "exclusive" | "once";

/** What a callback holds: the closure, and whether it may be called now. */
type CallbackState = {
	readonly closure: object;
	readonly kind: CallbackKind;
	running: boolean;
	called: boolean;
	revoked: boolean;
};

const CALLBACKS = new WeakMap<HostFunction, CallbackState>();

/**
 * A function the platform calls, made from a Rust closure: `adapt` makes of the closure the
 * function that converts what the platform hands it. A call is an entry into the program, and
 * is refused as Rust would refuse it: an `FnMut` while it runs, an `FnOnce` a second time, any
 * closure after the callback let go of it.
 */
export function callback<F extends object>(closure: F, adapt: (closure: F) => (...args: never[]) => unknown, kind: CallbackKind): HostFunction {
	const call = adapt(closure);
	const state: CallbackState = { closure, kind, running: false, called: false, revoked: false };
	const callable = (...args: never[]): unknown =>
		entry(() => {
			if (state.revoked) return panic("a callback was called after the closure behind it was dropped");
			if (state.kind === "once" && state.called) return panic("an `FnOnce` callback was called a second time");
			if (state.kind !== "shared" && state.running) return panic("an `FnMut` callback was called while it ran");
			state.called = true;
			state.running = true;
			try {
				return call(...args);
			} finally {
				state.running = false;
			}
		});
	CALLBACKS.set(callable, state);
	return callable;
}

/** Lets go of the closure behind a callback, which drops it: a later call panics. */
export function revoke(callable: HostFunction): undefined {
	const state = CALLBACKS.get(callable);
	if (state === undefined || state.revoked) return;
	state.revoked = true;
	Closure.drop(state.closure);
}
