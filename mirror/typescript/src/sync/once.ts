// `std::sync::Once`, which runs a closure the first time it is asked to and never again, and the
// `OnceState` its `call_once_force` lends its closure. A closure that panics poisons it. The
// runtime has one thread, so what would wait for another thread's closure waits forever.
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import {
	debugStruct,
	fieldDebugStruct,
	finishDebugStruct,
	finishNonExhaustiveDebugStruct,
} from "../fmt/builders.ts";
import { DebugBool } from "../bool/bool.ts";
import type { Glue } from "../lang/closure.ts";
import type { Location } from "../lang/location.ts";
import { LITERAL, panic, unwinding } from "../lang/panic.ts";
import { stdAt } from "../lang/std-site.ts";
import { ONCE_WAIT_POISONED } from "../lang/std-locations.ts";
import type { Debug, Default } from "../lang/traits.ts";
import { waitForever } from "../lang/wait-forever.ts";

/** Where a `Once` is: its closure not run, running, panicked, or returned. */
type OnceStatus = "incomplete" | "running" | "poisoned" | "complete";

/** `std::sync::Once`. */
export class Once {
	constructor(public status: OnceStatus) {}
}

/** `std::sync::OnceState`: whether the `Once` whose closure it is lent to was poisoned. */
export class OnceState {
	constructor(readonly poisoned: boolean) {}
}

const POISONED = "Once instance has previously been poisoned";

export function newOnce(): Once {
	return new Once("incomplete");
}

/** Drops a closure uncalled, as Rust drops it when `call_once` returns or unwinds without it. */
function dropUncalled<F>(closure: F, drop: Glue<F> | undefined): undefined {
	if (drop !== undefined) drop(closure);
	return undefined;
}

/**
 * Rust's `Once::call`: `run` handed whether the `Once` was poisoned, where it has not completed. A
 * poisoned `Once` panics at `at` unless poisoning is ignored, and one whose closure is running
 * waits for it.
 */
function called<F>(
	once: Once,
	closure: F,
	run: (closure: F, state: OnceState) => void,
	ignorePoisoning: boolean,
	at: Location | undefined,
	drop: Glue<F> | undefined,
): undefined {
	const status = once.status;
	if (status === "complete") return dropUncalled(closure, drop);
	if (status === "running") waitForever();
	if (status === "poisoned" && !ignorePoisoning) {
		try {
			panic(POISONED, LITERAL, "report", at);
		} catch (thrown) {
			unwinding(thrown, () => dropUncalled(closure, drop));
			throw thrown;
		}
	}
	once.status = "running";
	try {
		run(closure, new OnceState(status === "poisoned"));
	} catch (thrown) {
		unwinding(thrown, () => {
			once.status = "poisoned";
		});
		throw thrown;
	}
	once.status = "complete";
	return undefined;
}

/** `call_once`: `make` run where the `Once` has not completed; a poisoned one panics at `at`. */
export function callOnce(once: Once, make: () => void, at?: Location, drop?: Glue<() => void>): undefined {
	return called(once, make, (closure) => closure(), false, at, drop);
}

/** `call_once_force`: `make` run where the `Once` has not completed, told whether it was poisoned. */
export function callOnceForce(
	once: Once,
	make: (state: OnceState) => void,
	drop?: Glue<(state: OnceState) => void>,
): undefined {
	return called(once, make, (closure, state) => closure(state), true, undefined, drop);
}

export function isCompleted(once: Once): boolean {
	return once.status === "complete";
}

/** Rust's `Once::wait`: nothing to wait for where the `Once` has completed. */
function waited(once: Once, ignorePoisoning: boolean): undefined {
	if (once.status === "complete") return undefined;
	if (once.status === "poisoned" && !ignorePoisoning) {
		return panic(POISONED, LITERAL, "report", stdAt(ONCE_WAIT_POISONED));
	}
	return waitForever();
}

/** `wait`: a poisoned `Once` panics. */
export function wait(once: Once): undefined {
	return waited(once, false);
}

/** `wait_force`: a poisoned `Once` waits, as for one whose closure has not run. */
export function waitForce(once: Once): undefined {
	return waited(once, true);
}

export function isPoisoned(state: OnceState): boolean {
	return state.poisoned;
}

/** `Once { .. }`. */
export const DebugOnce: Debug<Once> = {
	fmt: (_value, formatter: Formatter): FmtResult => finishNonExhaustiveDebugStruct(debugStruct(formatter, "Once")),
};

/** `OnceState { poisoned: .. }`. */
export const DebugOnceState: Debug<OnceState> = {
	fmt: (value, formatter: Formatter): FmtResult =>
		finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "OnceState"), "poisoned", value.poisoned, DebugBool)),
};

export const DefaultOnce: Default<Once> = { default: newOnce };
