import { describe, expect, it } from "vitest";
import { some, unwrapSome } from "../src/option/option.ts";
import { cell } from "../src/lang/ref.ts";
import { DebugControlFlow, err, intoIter as intoIterResult, ok } from "../src/result/result.ts";
import { arg, compose, type PlaceholderSpec } from "../src/fmt/arguments.ts";
import { format } from "../src/fmt/text.ts";
import { Debug as DebugU8 } from "../src/num/integer/namespaces/u8.ts";
import { Result, type ResultType, Str } from "../src/index.ts";
import { collectVec } from "../src/iter/collect.ts";

describe("Result", () => {
	it("maps the selected variant only", () => {
		expect(Result.map(ok(2), (value) => value + 1)).toEqual(ok(3));
		expect(Result.map(err("bad"), (value: number) => value + 1)).toEqual(err("bad"));
		expect(Result.mapErr(err("bad"), (error) => error.toUpperCase())).toEqual(err("BAD"));
		expect(Result.mapOrElse(err("bad"), (error) => error.length, (value: number) => value * 2)).toBe(3);
	});

	it("supports predicates, inspection, and chaining", () => {
		const events: string[] = [];
		expect(Result.isOkAnd(ok(4), (value) => value > 3)).toBe(true);
		expect(Result.isErrAnd(err("bad"), (error) => error.length === 3)).toBe(true);
		expect(Result.inspect(ok(2), (value) => events.push(`ok${value}`))).toEqual(ok(2));
		expect(Result.inspectErr(err("x"), (error) => events.push(`err${error}`))).toEqual(err("x"));
		expect(events).toEqual(["ok2", "errx"]);
		expect(Result.andThen(ok(2), (value) => ok(value + 1))).toEqual(ok(3));
		expect(Result.orElse(err("bad"), (error) => ok(error.length))).toEqual(ok(3));
	});

	it("converts to options, transposes, and flattens", () => {
		expect(Result.ok(ok(2))).toBe(2);
		expect(Result.ok(err("bad"))).toBeNull();
		expect(Result.err(err("bad"))).toBe("bad");
		expect(Result.transpose(ok(some<number | null>(null)))).toEqual(ok(null));
		expect(Result.transpose(ok<number | null>(null))).toBeNull();
		expect(Result.transpose(err("bad"))).toEqual(err("bad"));
		expect(Result.flatten(ok(ok(3)))).toEqual(ok(3));
		expect(Result.flatten(ok(err("bad")))).toEqual(err("bad"));
		const maybeOk: number | null = Result.ok(ok(2));
		const maybeError: string | null = Result.err(err("bad"));
		expect([maybeOk, maybeError]).toEqual([2, "bad"]);
	});

	it("returns live mutable references", () => {
		const place = cell<ResultType<number, string>>(ok(2));
		const borrowed = Result.asMut(place, true, true);
		if (borrowed.ok) borrowed.value.v += 3;
		expect(place.v).toEqual(ok(5));
		const iterated = Result.iterMut(place, true).next();
		unwrapSome(iterated).v += 1;
		expect(place.v).toEqual(ok(6));
		const errorPlace = cell<ResultType<string, number>>(err(7));
		const errorBorrow = Result.asMut(errorPlace, true, true);
		if (!errorBorrow.ok) errorBorrow.error.v += 1;
		expect(errorPlace.v).toEqual(err(8));
	});

	it("iterates, clones, and defaults", () => {
		expect(collectVec(Result.iter(ok(3)))).toEqual([3]);
		expect(collectVec(Result.iter(err("bad")))).toEqual([]);
		expect(Result.cloned(ok(2), { clone: (value) => value + 1 })).toEqual(ok(3));
		expect(Result.unwrapOrDefault(err("bad"), { default: () => 9 })).toBe(9);
	});

	it("uses exact Debug panic messages", () => {
		expect(() => Result.unwrap(err("boom"), Str.Debug)).toThrow('called `Result::unwrap()` on an `Err` value: "boom"');
		expect(() => Result.expect(err("boom"), "failed", Str.Debug)).toThrow('failed: "boom"');
		expect(() => Result.unwrapErr(ok("yes"), Str.Debug)).toThrow('called `Result::unwrap_err()` on an `Ok` value: "yes"');
		expect(() => Result.expectErr(ok("yes"), "wrong", Str.Debug)).toThrow('wrong: "yes"');
	});
  it("iterates a result by value, dropping an error at once and an unreached value with the iterator", () => {
    const dropped: string[] = [];
    const drop = (value: string) => { dropped.push(value); };
    const failed = intoIterResult<string, string>(err("e"), drop, drop);
    expect(dropped).toEqual(["e"]);
    expect(collectVec(failed)).toEqual([]);
    const held = intoIterResult<string, string>(ok("v"), drop, drop);
    held.drop();
    expect(dropped).toEqual(["e", "v"]);
  });
});

describe("ControlFlow", () => {
	const placeholder: PlaceholderSpec = {
		arg: 0, fill: " ", align: null, sign: null, alternate: false, zeroPad: false,
		width: null, precision: null, debugHex: null,
	};
	it("writes the variant it continues or breaks with, held as a result", () => {
		const record = DebugControlFlow(DebugU8, Str.Debug);
		expect(format(compose(["", ""], [arg(ok(5), record.fmt)], [placeholder]))).toBe("Continue(5)");
		expect(format(compose(["", ""], [arg(err("stop"), record.fmt)], [placeholder]))).toBe('Break("stop")');
	});
});
