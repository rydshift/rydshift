import { describe, expect, it } from "vitest";
import { givenElements, givenFunction, givenParts, givenRemade, givenResult, givenSome } from "../src/borrow/kept-given.ts";
import { cloned, REMAKE, type Remade, remade } from "../src/lang/closure.ts";
import { type Option, Some, some } from "../src/option/option.ts";
import type { Result } from "../src/result/result.ts";
import { capacity, made } from "../src/vec/capacity.ts";

const doubled = (value: number) => value * 2;

/** `value` as an option of either variant. */
function optional(value: Option<number>): Option<number> {
	return value;
}

/** `value` as a result of either variant. */
function tried(value: Result<number, string>): Result<number, string> {
	return value;
}

describe("what a call gives back, made the caller's part by part", () => {
	it("makes an option's payload, and none stays none", () => {
		expect(givenSome(optional(some(4)), doubled)).toBe(8);
		expect(givenSome(optional(null), doubled)).toBe(null);
		const wrapped = givenSome(optional(some(4)), () => null);
		expect(wrapped).toBeInstanceOf(Some);
	});

	it("makes a result's value or error", () => {
		expect(givenResult(tried({ ok: true, value: 3 }), doubled, (error) => error.length)).toEqual({ ok: true, value: 6 });
		expect(givenResult(tried({ ok: false, error: "abc" }), doubled, (error) => error.length)).toEqual({ ok: false, error: 3 });
	});

	it("makes a vector's elements in place, which keeps its buffer", () => {
		const values = made([1, 2, 3], { size: 4, align: 4 }, 8);
		const given = givenElements(values, doubled);
		expect(given).toBe(values);
		expect(given).toEqual([2, 4, 6]);
		expect(capacity(given)).toBe(8);
	});

	it("writes a tuple's or an object's parts over its own", () => {
		const tuple: [number, string] = [1, "kept"];
		const remade = givenParts<[number, string], [string, string]>(tuple, { 0: "one" });
		expect(remade).toBe(tuple);
		expect(remade[0]).toBe("one");
		expect(remade[1]).toBe("kept");
		const object = { held: 1, other: true };
		const rewritten = givenParts<typeof object, { held: string; other: boolean }>(object, { held: "made" });
		expect(rewritten).toBe(object);
		expect(rewritten).toEqual({ held: "made", other: true });
	});

	it("makes what a function gives as each call gives it", () => {
		let calls = 0;
		const counted = givenFunction((added: number) => {
			calls += 1;
			return added + 1;
		}, doubled);
		expect(calls).toBe(0);
		expect(counted(2)).toBe(6);
		expect(counted(4)).toBe(10);
		expect(calls).toBe(2);
	});

	it("makes a closure a clone makes again, and its clone made the same", () => {
		let makings = 0;
		const make = (start: number): Remade<(added: number) => number> => {
			makings += 1;
			return remade((added: number) => start + added, () => make(start));
		};
		const given = givenRemade(make(1), doubled);
		expect(given(2)).toBe(6);
		const copy = cloned(given);
		expect(copy).not.toBe(given);
		expect(copy(3)).toBe(8);
		expect(makings).toBe(2);
		expect(REMAKE in copy).toBe(true);
	});
});
