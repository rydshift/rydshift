import { describe, expect, it, vi } from "vitest";
import { RustPanic, panic } from "../src/lang/panic.ts";
import { asRef, cell, fieldRef, indexRef, isRef, ref } from "../src/lang/ref.ts";
import { some, unwrapSome } from "../src/option/option.ts";
import { err, ok } from "../src/result/result.ts";
import {
	Future,
	drive as driveFuture,
	drop as dropFuture,
	fromCoroutine as fromCoroutineFuture,
	poll as pollFuture,
	ready as readyFuture,
} from "../src/future/future.ts";
import { Context, Waker, fromWaker as fromWakerContext, noop as noopWaker } from "../src/future/waker.ts";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { ExitCode, Process, Option, Result, Str, Closure, RefRecord, I32, type ResultType } from "../src/index.ts";

describe("Closure", () => {
	it("drops what a closure owns once, through whoever holds it", () => {
		const dropped: string[] = [];
		const call = Closure.owning(() => 1, () => dropped.push("captured"));
		expect(call()).toBe(1);
		Closure.drop(call);
		Closure.drop(call);
		expect(dropped).toEqual(["captured"]);
	});
	it("has nothing to drop for a function that owns nothing", () => {
		expect(Closure.drop(() => 2)).toBe(undefined);
		expect(Closure.drop(3)).toBe(undefined);
	});
});

describe("core runtime contracts", () => {
	it("runs a binary's main to completion, and ends the process when it returns", () => {
		const steps: string[] = [];
		const ended = vi.spyOn(process, "exit").mockImplementation((code) => {
			throw new Error(`the process ended with ${String(code)}`);
		});
		expect(() => Process.run(() => {
			steps.push("unit");
			return undefined;
		})).toThrow("the process ended with 0");
		expect(() => Process.runReporting((): ResultType<undefined, number> => {
			steps.push("result");
			return ok(undefined);
		}, Process.reportResult(Process.reportUnit, I32.Debug))).toThrow("the process ended with 0");
		expect(() => Process.runReporting(() => {
			steps.push("exit code");
			return 0;
		}, Process.reportExitCode)).toThrow("the process ended with 0");
		expect(steps).toEqual(["unit", "result", "exit code"]);
		expect(ended).toHaveBeenCalledTimes(3);
		ended.mockRestore();
	});

	it("reports the status a main's value ends the process with", () => {
		expect(Process.reportUnit(undefined)).toBe(0);
		expect(Process.reportExitCode(42)).toBe(42);
		const nested = Process.reportResult(Process.reportExitCode, I32.Debug);
		expect(nested({ ok: true, value: 7 })).toBe(7);
		expect(ExitCode.PartialEq.eq(ExitCode.Default.default(), 0)).toBe(true);
		expect(ExitCode.Clone.clone(3)).toBe(3);
	});

	it("throws RustPanic and exposes mutable places", () => {
		expect(() => panic("boom")).toThrow(new RustPanic("boom"));
		const object = { value: 2 };
		const field = fieldRef(object, "value");
		field.v = 3;
		expect(object.value).toBe(3);
		const values = [1, 2];
		indexRef(values, 1).v = 4;
		expect(values).toEqual([1, 4]);
		expect(() => indexRef(values, 2)).toThrow("index out of bounds: the len is 2 but the index is 2");
		const boxed = cell(5);
		expect(asRef(boxed)).toBe(boxed);
		expect(() => asRef(5)).toThrow("rydshift: a mutable reference to a value-like type is not a Ref");
	});

	it("reads, writes, brands, and checks every reference kind", () => {
		let local = 1;
		const closure = ref(() => local, (value) => { local = value; });
		expect(closure.v).toBe(1);
		closure.v = 2;
		expect(local).toBe(2);

		const object = { value: 3 };
		const field = fieldRef(object, "value");
		expect(field.v).toBe(3);
		field.v = 4;
		expect(object.value).toBe(4);

		const values = [5, 6];
		const indexed = indexRef(values, 1);
		expect(indexed.v).toBe(6);
		indexed.v = 7;
		expect(values).toEqual([5, 7]);

		const stored = cell(8);
		expect(stored.v).toBe(8);
		stored.v = 9;
		expect(stored.v).toBe(9);
		expect([closure, field, indexed, stored].every((value) => isRef(value))).toBe(true);
		expect([closure, field, indexed, stored].every((value) => !Object.hasOwn(value, "v"))).toBe(true);
		expect(isRef({ v: 1 })).toBe(false);
		class ValueHolder { v = 1; }
		expect(isRef(new ValueHolder())).toBe(false);

		expect(() => indexRef(values, 2)).toThrow("index out of bounds: the len is 2 but the index is 2");
		values.length = 1;
		expect(() => indexed.v).toThrow("index out of bounds: the len is 1 but the index is 1");
	});

	it("preserves nested and nullish options", () => {
		const nested = some(null);
		expect(Option.isSome(nested)).toBe(true);
		expect(unwrapSome(nested)).toBeNull();
		expect(Option.map(some(2), (value) => value + 1)).toBe(3);
		expect(() => Option.unwrap(null)).toThrow("called `Option::unwrap()` on a `None` value");
		const place = cell(some(4));
		expect(Option.take(place)).toBe(4);
		expect(place.v).toBeNull();
	});

	it("maps results and renders unwrap failures", () => {
		expect(Result.map(ok(2), (value) => value + 3)).toEqual(ok(5));
		expect(Result.mapErr(err("bad"), (value) => value.toUpperCase())).toEqual(err("BAD"));
		expect(() => Result.unwrap(err("boom"), Str.Debug)).toThrow('called `Result::unwrap()` on an `Err` value: "boom"');
	});
});

describe("records of a reference object", () => {
	it("reads the value a mutable borrow of a value-like type holds", () => {
		const left = cell(3);
		const right = cell(5);
		expect(RefRecord.partialEq(I32.PartialEq).eq(left, right)).toBe(false);
		expect(RefRecord.partialOrd(I32.PartialOrd).partialCmp(left, right)).toBe("Less");
		expect(RefRecord.ord(I32.Ord).cmp(right, left)).toBe("Greater");
		right.v = 3;
		expect(RefRecord.partialEq(I32.PartialEq).eq(left, right)).toBe(true);
	});
	it("reads an object generic code holds a mutable borrow of as itself", () => {
		const point = { x: 1 };
		const record = RefRecord.partialEq<{ x: number }>({
			eq: (left, right) => left.x === right.x,
			ne: (left, right) => left.x !== right.x,
		});
		expect(record.eq(point, cell({ x: 1 }))).toBe(true);
		expect(record.eq(point, { x: 2 })).toBe(false);
	});
	it("formats what the reference holds", () => {
		const formatter = new Formatter();
		RefRecord.fmt(I32.Display).fmt(cell(42), formatter);
		expect(toStringFormatter(formatter)).toBe("42");
	});
	it("lends the descriptor of what the borrow reaches", () => {
		const record = RefRecord.asFd<{ fd: number }, number>({ asFd: (held) => held.fd });
		expect(record.asFd(cell({ fd: 4 }))).toBe(4);
		expect(record.asFd({ fd: 5 })).toBe(5);
	});
});

describe("dropping a future", () => {
	const context = fromWakerContext(noopWaker());
	const immediate = (step: () => number): (() => Generator<undefined, number, Context>) => () => {
		const generator: Generator<undefined, number, Context> = {
			next: () => ({ done: true, value: step() }),
			return: (returned) => ({ done: true, value: returned }),
			throw: (thrown) => {
				throw thrown;
			},
			[Symbol.iterator]: () => generator,
			[Symbol.dispose]: () => undefined,
		};
		return generator;
	};

	it("drops what a future took when it is dropped before its first poll", () => {
		const events: string[] = [];
		const future = fromCoroutineFuture(immediate(() => {
			events.push("body");
			return 1;
		}), () => events.push("unstarted"));
		dropFuture(future);
		dropFuture(future);
		expect(events).toEqual(["unstarted"]);
	});

	it("unwinds a suspended future from where it stopped", () => {
		const events: string[] = [];
		const future = fromCoroutineFuture(function* () {
			try {
				events.push("before");
				yield;
				events.push("after");
				return 1;
			} finally {
				events.push("local dropped");
			}
		}, () => events.push("unstarted"));
		expect(pollFuture(future, context)).toEqual({ tag: "Pending" });
		dropFuture(future);
		expect(events).toEqual(["before", "local dropped"]);
	});

	it("has nothing to drop once it has finished or panicked", () => {
		const events: string[] = [];
		const finished = fromCoroutineFuture(immediate(() => 2), () => events.push("unstarted"));
		expect(pollFuture(finished, context)).toEqual({ tag: "Ready", 0: 2 });
		dropFuture(finished);
		const panicked = fromCoroutineFuture<number>(immediate(() => {
			throw new Error("boom");
		}), () => events.push("unstarted"));
		expect(() => pollFuture(panicked, context)).toThrow("boom");
		dropFuture(panicked);
		expect(events).toEqual([]);
	});

	it("panics as Rust's poisoned coroutine does when polled after its body panicked, and drops nothing", () => {
		const events: string[] = [];
		const panicked = fromCoroutineFuture<number>(immediate(() => {
			try {
				return panic("boom");
			} finally {
				events.push("local dropped");
			}
		}), () => events.push("unstarted"));
		expect(() => pollFuture(panicked, context)).toThrow(RustPanic);
		expect(events).toEqual(["local dropped"]);
		expect(() => pollFuture(panicked, context)).toThrow("`async fn` resumed after panicking");
		expect(() => pollFuture(panicked, context)).toThrow("`async fn` resumed after panicking");
		dropFuture(panicked);
		expect(events).toEqual(["local dropped"]);
	});

	it("panics as Rust's does when polled after it was ready", () => {
		const finished = fromCoroutineFuture(immediate(() => 3));
		expect(pollFuture(finished, context)).toEqual({ tag: "Ready", 0: 3 });
		expect(() => pollFuture(finished, context)).toThrow("`async fn` resumed after completion");
		const ready = readyFuture(4);
		expect(pollFuture(ready, context)).toEqual({ tag: "Ready", 0: 4 });
		expect(() => pollFuture(ready, context)).toThrow("`Ready` polled after completion");
	});

	it("is driven by a host until it is ready, and anything else is itself", () => {
		let polls = 0;
		const future = fromCoroutineFuture(function* () {
			polls += 1;
			yield;
			polls += 1;
			yield;
			return "done";
		});
		expect(driveFuture(future)).toBe("done");
		expect(polls).toBe(2);
		expect(driveFuture(undefined)).toBe(undefined);
		expect(driveFuture(7)).toBe(7);
	});
});

describe("the runtime's namespaces", () => {
	it("export nothing named `then`, which would make a module a promise to whatever awaits it", async () => {
		const index: Record<string, unknown> = await import("../src/index.ts");
		const thenable = Object.entries(index)
			.filter(([, value]) => typeof value === "object" && value !== null && "then" in value)
			.map(([name]) => name);
		expect("then" in index).toBe(false);
		expect(thenable).toEqual([]);
	});
});
