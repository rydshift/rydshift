import { describe, expect, it } from "vitest";
import { describe as describeThrown } from "../src/browser/boundary.ts";
import { callback, revoke } from "../src/browser/callback.ts";
import { fromBigint, fromBytes, fromChar, fromEnumeration, fromRecord, fromSequence, isBuffer, isSequence, optional, toBigint, toBytes, toNumber, toRecord } from "../src/browser/convert.ts";
import { detectGlobal, detectMember, detectStatic } from "../src/browser/detect.ts";
import { detectArguments, type ProbedCall, type ProbeLevel } from "../src/browser/probe.ts";
import { attempt, isDomException, isInstance } from "../src/browser/exceptions.ts";
import { spawnLocal } from "../src/browser/executor.ts";
import type {
	Document as BoundDocument,
	Element as BoundElement,
	Event as BoundEvent,
	HTMLElement as BoundHtmlElement,
	InputEvent as BoundInputEvent,
	KeyboardEvent as BoundKeyboardEvent,
	MouseEvent as BoundMouseEvent,
	Node as BoundNode,
	PointerEvent as BoundPointerEvent,
	Request as BoundRequest,
	Response as BoundResponse,
	Text as BoundText,
	Window as BoundWindow,
} from "../src/browser/globals.ts";
import { pollPromise, promise, promiseResult } from "../src/browser/promise.ts";
import type { Poll } from "../src/future/future.ts";
import { Context, noop, wake, Waker } from "../src/future/waker.ts";
import { owning } from "../src/lang/closure.ts";
import { RustPanic } from "../src/lang/panic.ts";

/** What the platform's nullable number is as `Option<i32>`, one more. */
function fromOptional(value: number | null | undefined): number | null {
	return optional(value, (held) => held + 1);
}

/** What `run` throws, or `undefined`. */
function thrownBy(run: () => unknown): unknown {
	try {
		run();
		return undefined;
	} catch (thrown) {
		return thrown;
	}
}

/** Lets every promise reaction and microtask queued so far run. */
function settled(): Promise<void> {
	return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("optional", () => {
	it("reads the platform's null and undefined as nothing", () => {
		expect(fromOptional(null)).toBeNull();
		expect(fromOptional(undefined)).toBeNull();
		expect(fromOptional(0)).toBe(1);
	});
});

describe("isBuffer", () => {
	it("tells a buffer and each view of one from any other value", () => {
		const buffer = new ArrayBuffer(4);
		expect(isBuffer(buffer)).toBe(true);
		expect(isBuffer(new Uint8Array(buffer))).toBe(true);
		expect(isBuffer(new DataView(buffer))).toBe(true);
		expect(isBuffer([1, 2])).toBe(false);
		expect(isBuffer({ byteLength: 4 })).toBe(false);
		expect(isBuffer(null)).toBe(false);
	});
});

describe("isSequence", () => {
	it("tells an object a sequence is read from, and no primitive", () => {
		expect(isSequence([1, 2])).toBe(true);
		expect(isSequence(new Set([1]))).toBe(true);
		expect(isSequence({ label: "a" })).toBe(false);
		expect(isSequence("text")).toBe(false);
		expect(isSequence(null)).toBe(false);
	});
});

describe("attempt", () => {
	it("gives what the operation gives, or the error made of what it threw", () => {
		expect(attempt(() => 7)).toEqual({ ok: true, value: 7 });
		const caught = attempt(
			() => {
				throw new DOMException("bad name", "InvalidCharacterError");
			},
			(thrown) => (isDomException(thrown, "InvalidCharacterError") ? "invalid" : undefined),
		);
		expect(caught).toEqual({ ok: false, error: "invalid" });
	});

	it("panics on an exception the specification does not give the operation", () => {
		const thrown = thrownBy(() =>
			attempt(
				() => {
					throw new TypeError("boom");
				},
				() => undefined,
			),
		);
		expect(thrown).toBeInstanceOf(RustPanic);
		expect(thrown).toMatchObject({ message: "the platform threw TypeError: boom" });
	});

	it("lets a panic through, which no handler stops", () => {
		const panic = new RustPanic("inner");
		expect(thrownBy(() => attempt(() => {
			throw panic;
		}))).toBe(panic);
	});
});

describe("isInstance and isDomException", () => {
	it("tell an object by the scope's constructor, and an exception by its name", () => {
		const exception = new DOMException("gone", "NotFoundError");
		expect(isInstance(exception, "DOMException")).toBe(true);
		expect(isInstance({}, "DOMException")).toBe(false);
		expect(isDomException(exception, "NotFoundError")).toBe(true);
		expect(isDomException(exception, "SyntaxError")).toBe(false);
	});
});

describe("describe", () => {
	it("writes an error as `name: message`, and anything else as it is", () => {
		expect(describeThrown(new RangeError("too far"))).toBe("RangeError: too far");
		expect(describeThrown({ name: "Custom", message: "thrown" })).toBe("Custom: thrown");
		expect(describeThrown("text")).toBe("text");
	});
});

describe("conversions", () => {
	it("reads exactly one Unicode scalar as a Rust char", () => {
		expect(fromChar("A")).toBe("A");
		expect(fromChar("😀")).toBe("😀");
		for (const value of ["", "ab", "e\u0301", "\ud800", 65]) {
			expect(thrownBy(() => fromChar(value))).toMatchObject({ message: `the platform gave ${String(value)}, which is no Rust \`char\`` });
		}
	});

	it("gives a 64-bit integer to the platform exactly, or panics", () => {
		expect(toNumber(9_007_199_254_740_991n)).toBe(9_007_199_254_740_991);
		expect(thrownBy(() => toNumber(9_007_199_254_740_993n))).toMatchObject({ message: "9007199254740993 is past what the platform holds exactly" });
		expect(toBigint(42)).toBe(42n);
		expect(fromBigint(-(2n ** 127n), true)).toBe(-(2n ** 127n));
		expect(fromBigint(2n ** 128n - 1n, false)).toBe(2n ** 128n - 1n);
		expect(thrownBy(() => fromBigint(2n ** 127n, true))).toMatchObject({ message: "the platform gave 170141183460469231731687303715884105728, which is past what a i128 holds" });
		expect(thrownBy(() => fromBigint(-1n, false))).toMatchObject({ message: "the platform gave -1, which is past what a u128 holds" });
		expect(thrownBy(() => toBigint(1.5))).toMatchObject({ message: "the platform gave 1.5, which is no integer" });
	});

	it("reads an enumeration's string, and panics on one it does not have", () => {
		const table: Record<string, "Light" | "Dark"> = { light: "Light", dark: "Dark" };
		expect(fromEnumeration("dark", table, "ColorScheme")).toBe("Dark");
		expect(thrownBy(() => fromEnumeration("dim", table, "ColorScheme"))).toMatchObject({ message: "the platform gave dim, which is no value of `ColorScheme`" });
	});

	it("hands bytes over as a copy in a Uint8Array, and copies what a buffer or a view holds", () => {
		const values = [1, 2, 255];
		const handed = toBytes(values);
		values[0] = 9;
		expect(handed).toBeInstanceOf(Uint8Array);
		expect(Array.from(handed)).toEqual([1, 2, 255]);
		const buffer = new Uint8Array([7, 8, 9, 10]).buffer;
		expect(fromBytes(buffer)).toEqual([7, 8, 9, 10]);
		expect(fromBytes(new Uint8Array(buffer, 1, 2))).toEqual([8, 9]);
		expect(fromBytes(new DataView(buffer, 2))).toEqual([9, 10]);
	});

	it("makes a record of pairs, and pairs of a record, in order", () => {
		expect(toRecord([["b", 1], ["a", 2]], (value) => value * 10)).toEqual({ b: 10, a: 20 });
		expect(Object.keys(toRecord([["b", 1], ["a", 2]]))).toEqual(["b", "a"]);
		expect(fromRecord({ b: "x", a: "y" })).toEqual([["b", "x"], ["a", "y"]]);
		expect(fromRecord({ n: 2 }, (value) => value + 1)).toEqual([["n", 3]]);
		expect(fromRecord(new Map([["k", "v"]]).entries())).toEqual([["k", "v"]]);
	});

	it("copies a sequence the platform gives", () => {
		const given = [1, 2, 3];
		const copied = fromSequence(given, (value) => value * 2);
		given.push(4);
		expect(copied).toEqual([2, 4, 6]);
	});
});

describe("detection", () => {
	class Picker {
		static supported = true;
		open(): undefined {
			return undefined;
		}
	}
	const scope = { Picker };

	it("finds a global, a member and a static where the scope has them", () => {
		expect(detectGlobal(scope, "Picker")).toBe(true);
		expect(detectGlobal(scope, "Absent")).toBe(false);
		expect(detectMember(scope, "Picker", "open")).toBe(true);
		expect(detectMember(scope, "Picker", "close")).toBe(false);
		expect(detectMember(scope, "Absent", "open")).toBe(false);
		expect(detectStatic(scope, "Picker", "supported")).toBe(true);
	});

});

/** One probe's answer, as `detectArguments` gives it for a feature it alone finds. */
function probe(target: object, call: ProbedCall, leading: readonly unknown[], route: readonly ProbeLevel[], value: string | undefined, trailing: number): boolean {
	return detectArguments(target, [{ call, leading, route, value, trailing }]);
}

/** A member a fake operation converts: text, a nested dictionary, or an enumeration's values. */
type Converted = readonly [string, readonly string[] | "dictionary" | "text"];

describe("detectArgument", () => {
	/** What the fake operations ran: none of them may, once a probe has called it. */
	let ran: string[] = [];
	/**
	 * Converts a dictionary as the platform does: each member it knows, in order, an enumeration
	 * checked against its values, a nested dictionary converted where it is read.
	 */
	const convert = (value: unknown, members: readonly Converted[]): void => {
		if (typeof value !== "object" || value === null) return;
		for (const [name, kind] of members) {
			const held: unknown = Reflect.get(value, name);
			if (held === undefined) continue;
			if (kind === "dictionary") convert(held, [["depth", "text"], ["width", "text"]]);
			else if (kind === "text") String(held);
			else if (typeof held !== "string" || !kind.includes(held)) throw new TypeError(`${String(held)} is no value of the enumeration`);
		}
	};
	const OPTIONS: readonly Converted[] = [
		["alpha", "text"],
		["mode", ["fast", "steady"]],
		["shape", "dictionary"],
		["zeta", "text"],
	];
	class Reader {
		constructor(name: unknown, options: unknown) {
			String(name);
			convert(options, OPTIONS);
			ran.push("constructor");
		}
		read(options: unknown, label: unknown): Promise<undefined> {
			convert(options, [["mode", ["fast"]]]);
			String(label);
			ran.push("read");
			return Promise.resolve(undefined);
		}
		static open(options: unknown): undefined {
			convert(options, OPTIONS);
			ran.push("open");
		}
	}
	const scope = { Reader };
	const reader = Reflect.construct(Reader, ["", undefined]);
	const before = (...names: string[]): ProbeLevel["before"] => names.map((name) => [name, undefined]);

	it("finds a member by whether the operation reads it, and stops the call either way", () => {
		ran = [];
		expect(probe(scope, { kind: "constructor", interface: "Reader" }, [""], [{ member: "mode", before: before("alpha") }], undefined, 0)).toBe(true);
		expect(probe(scope, { kind: "constructor", interface: "Reader" }, [""], [{ member: "beta", before: before("alpha") }], undefined, 0)).toBe(false);
		expect(probe(scope, { kind: "static", interface: "Reader", member: "open" }, [], [{ member: "mode", before: before("alpha") }], undefined, 0)).toBe(true);
		expect(ran).toEqual([]);
	});

	it("finds a value by whether the operation goes on past it", () => {
		ran = [];
		expect(probe(scope, { kind: "constructor", interface: "Reader" }, [""], [{ member: "mode", before: before("alpha") }], "steady", 0)).toBe(true);
		expect(probe(scope, { kind: "constructor", interface: "Reader" }, [""], [{ member: "mode", before: before("alpha") }], "slow", 0)).toBe(false);
		expect(ran).toEqual([]);
	});

	it("goes down a route of dictionaries", () => {
		ran = [];
		const shape = { member: "shape", before: before("alpha", "mode") };
		expect(probe(scope, { kind: "constructor", interface: "Reader" }, [""], [shape, { member: "width", before: before("depth") }], undefined, 0)).toBe(true);
		expect(probe(scope, { kind: "constructor", interface: "Reader" }, [""], [shape, { member: "height", before: before("depth") }], undefined, 0)).toBe(false);
		expect(ran).toEqual([]);
	});

	it("stops a method at a later argument, and leaves nothing of a promise rejected", () => {
		ran = [];
		const call: ProbedCall = { kind: "method", member: "read" };
		expect(probe(reader, call, [], [{ member: "mode", before: [] }], "fast", 1)).toBe(true);
		expect(probe(reader, call, [], [{ member: "mode", before: [] }], "steady", 1)).toBe(false);
		expect(ran).toEqual([]);
	});

	it("finds a feature only where every operation that takes it does", () => {
		ran = [];
		const opened: ProbedCall = { kind: "static", interface: "Reader", member: "open" };
		const read: ProbedCall = { kind: "constructor", interface: "Reader" };
		const mode = [{ member: "mode", before: before("alpha") }];
		expect(detectArguments(scope, [{ call: read, leading: [""], route: mode, value: undefined, trailing: 0 }, { call: opened, leading: [], route: mode, value: undefined, trailing: 0 }])).toBe(true);
		expect(detectArguments(scope, [{ call: read, leading: [""], route: mode, value: "steady", trailing: 0 }, { call: opened, leading: [], route: [{ member: "beta", before: before("alpha") }], value: undefined, trailing: 0 }])).toBe(false);
		expect(ran).toEqual([]);
	});

	it("is false where the scope has no such operation", () => {
		expect(probe({}, { kind: "constructor", interface: "Reader" }, [], [{ member: "mode", before: [] }], undefined, 0)).toBe(false);
		expect(probe(reader, { kind: "method", member: "write" }, [], [{ member: "mode", before: [] }], undefined, 0)).toBe(false);
	});

	it("panics where the platform throws what conversion never does", () => {
		const scope = {
			Broken: class {
				constructor() {
					throw new RangeError("not a conversion");
				}
			},
		};
		expect(() => probe(scope, { kind: "constructor", interface: "Broken" }, [], [{ member: "mode", before: [] }], undefined, 0)).toThrow(RustPanic);
	});
});

describe("promise futures", () => {
	it("are pending until the promise settles, wake their waker, and are ready once", async () => {
		let resolve: (value: string) => void = () => undefined;
		const future = promise(() => new Promise<string>((settle) => (resolve = settle)), (value) => value.length);
		let woken = 0;
		const context = new Context(new Waker(() => (woken += 1)));
		expect(pollPromise(future, context)).toEqual({ tag: "Pending" });
		resolve("four");
		await settled();
		expect(woken).toBe(1);
		expect(pollPromise(future, context)).toEqual({ tag: "Ready", 0: 4 });
		expect(thrownBy(() => pollPromise(future, context))).toMatchObject({ message: "a promise's future was polled after it was ready" });
	});

	it("give a rejection as the error made of it, or panic where the poll is", async () => {
		const rejected = () => Promise.reject(new DOMException("cancelled", "AbortError"));
		const caught = promiseResult(rejected, (value) => value, (thrown) => (isDomException(thrown, "AbortError") ? "aborted" : undefined));
		const unexpected = promiseResult(rejected, (value) => value, () => undefined);
		const plain = promise(rejected, (value) => value);
		await settled();
		const context = new Context(noop());
		expect(pollPromise(caught, context)).toEqual({ tag: "Ready", 0: { ok: false, error: "aborted" } });
		expect(thrownBy(() => pollPromise(unexpected, context))).toMatchObject({ message: "the platform threw AbortError: cancelled" });
		expect(thrownBy(() => pollPromise(plain, context))).toBeInstanceOf(RustPanic);
	});
});

describe("spawnLocal", () => {
	it("polls on a microtask, again when woken, and drops the future once it is ready", async () => {
		const events: string[] = [];
		let waker: Waker | null = null;
		let polls = 0;
		const record = {
			poll(_future: string, context: Context): Poll<undefined> {
				polls += 1;
				events.push(`poll ${polls}`);
				if (polls === 1) {
					waker = context.waker;
					return { tag: "Pending" };
				}
				return { tag: "Ready", 0: undefined };
			},
		};
		spawnLocal({ queueMicrotask: (task: () => void): undefined => {
			queueMicrotask(task);
		} }, "task", record, (future) => events.push(`drop ${future}`));
		expect(events).toEqual([]);
		await settled();
		expect(events).toEqual(["poll 1"]);
		const pending: Waker | null = waker;
		if (pending === null) throw new Error("the task's first poll gave no waker");
		wake(pending);
		wake(pending);
		await settled();
		expect(events).toEqual(["poll 1", "poll 2", "drop task"]);
	});
});

describe("callback", () => {
	it("calls the closure through what adapts the platform's arguments, and revoking drops it", () => {
		let dropped = 0;
		const closure = owning((left: number, right: number) => left + right, () => (dropped += 1));
		const callable = callback(closure, (made) => (left: never, right: never) => made(left, right), "shared");
		expect(Reflect.apply(callable, undefined, [2, 3])).toBe(5);
		expect(Reflect.apply(callable, undefined, [4, 5])).toBe(9);
		revoke(callable);
		revoke(callable);
		expect(dropped).toBe(1);
	});
});

describe("Waker", () => {
	it("wakes through its callback, and a no-op waker does nothing", () => {
		let woken = false;
		wake(new Waker(() => (woken = true)));
		expect(woken).toBe(true);
		expect(wake(noop())).toBeUndefined();
	});
});

describe("declarations", () => {
	it("take what TypeScript's own library declares of the platform", () => {
		// A program that mixes code typed by `lib.dom` with generated code hands one to the other.
		const nodes = (element: HTMLElement, text: Text, document: Document): [BoundHtmlElement, BoundElement, BoundNode, BoundText, BoundDocument] => [element, element, text, text, document];
		const events = (event: Event, mouse: MouseEvent, pointer: PointerEvent, keyboard: KeyboardEvent, input: InputEvent): [BoundEvent, BoundMouseEvent, BoundPointerEvent, BoundKeyboardEvent, BoundInputEvent] => [event, mouse, pointer, keyboard, input];
		const scopes = (window: Window, request: Request, response: Response): [BoundWindow, BoundRequest, BoundResponse] => [window, request, response];
		expect([nodes, events, scopes]).toHaveLength(3);
	});
});
