import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { at } from "../src/lang/location.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { ONCE_WAIT_POISONED } from "../src/lang/std-locations.ts";
import { stdAt } from "../src/lang/std-site.ts";
import {
	callOnce,
	callOnceForce,
	DebugOnce,
	DebugOnceState,
	DefaultOnce,
	isCompleted,
	isPoisoned,
	newOnce,
	type Once,
	OnceState,
	wait,
	waitForce,
} from "../src/sync/once.ts";

const HERE = at("src/lib.rs", 4, 10);

function thrown(body: () => unknown): RustPanic {
	try {
		body();
	} catch (error) {
		if (error instanceof RustPanic) return error;
		throw error;
	}
	throw new Error("the call returned where it should have panicked");
}

/** A `Once` whose closure panicked. */
function poisoned(): Once {
	const once = newOnce();
	thrown(() => callOnce(once, () => { throw new RustPanic("boom"); }, HERE));
	return once;
}

describe("Once", () => {
	it("runs its closure the first time only, and drops each later one uncalled", () => {
		const once = newOnce();
		const ran: string[] = [];
		const dropped: string[] = [];
		callOnce(once, () => ran.push("first"), HERE, () => dropped.push("first"));
		callOnce(once, () => ran.push("second"), HERE, () => dropped.push("second"));
		callOnceForce(once, () => ran.push("forced"), () => dropped.push("forced"));
		expect(ran).toEqual(["first"]);
		expect(dropped).toEqual(["second", "forced"]);
		expect(isCompleted(once)).toBe(true);
	});

	it("is poisoned by a closure that panics, which `call_once` refuses where it is called", () => {
		const once = poisoned();
		expect(isCompleted(once)).toBe(false);
		const dropped: string[] = [];
		const refused = thrown(() => callOnce(once, () => undefined, HERE, () => dropped.push("refused")));
		expect(refused.message).toBe("Once instance has previously been poisoned");
		expect(refused.location).toBe(HERE);
		expect(dropped).toEqual(["refused"]);
	});

	it("runs a forced closure on a poisoned `Once`, telling it so, and completes", () => {
		const once = poisoned();
		const states: boolean[] = [];
		callOnceForce(once, (state) => states.push(isPoisoned(state)));
		expect(states).toEqual([true]);
		expect(isCompleted(once)).toBe(true);
		const fresh = newOnce();
		callOnceForce(fresh, (state) => states.push(isPoisoned(state)));
		expect(states).toEqual([true, false]);
	});

	it("stays poisoned where a forced closure panics too", () => {
		const once = poisoned();
		thrown(() => callOnceForce(once, () => { throw new RustPanic("again"); }));
		expect(isCompleted(once)).toBe(false);
		expect(thrown(() => callOnce(once, () => undefined, HERE)).message).toBe("Once instance has previously been poisoned");
	});

	it("waits for nothing once complete, and a poisoned one panics in the library's `wait`", () => {
		const once = newOnce();
		callOnce(once, () => undefined, HERE);
		expect(wait(once)).toBeUndefined();
		expect(waitForce(once)).toBeUndefined();
		const refused = thrown(() => wait(poisoned()));
		expect(refused.message).toBe("Once instance has previously been poisoned");
		expect(refused.location).toEqual(stdAt(ONCE_WAIT_POISONED));
	});

	it("is written as Rust writes it, and its default has not run", () => {
		const formatter = new Formatter();
		DebugOnce.fmt(newOnce(), formatter);
		DebugOnceState.fmt(new OnceState(true), formatter);
		expect(toStringFormatter(formatter)).toBe("Once { .. }OnceState { poisoned: true }");
		expect(isCompleted(DefaultOnce.default())).toBe(false);
	});
});
