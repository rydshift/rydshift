import { describe, expect, it } from "vitest";
import { copySome, intoIter as intoIterOption, type Some, some, unwrapSome } from "../src/option/option.ts";
import { cell } from "../src/lang/ref.ts";
import { Option, type ResultType, type OptionType } from "../src/index.ts";
import { collectVec } from "../src/iter/collect.ts";
import { TEST_LOCATION } from "./std-locations-table.ts";
import type { Location } from "../src/lang/location.ts";

describe("Option", () => {
	it("hands its clone site to a tracked payload clone", () => {
		let received: Location | undefined;
		const cloned = Option.Clone<number>({
			clone: (value, at) => {
				received = at;
				return value;
			},
		}).clone(some(7));
		expect(cloned).toBe(7);
		expect(received).toBe(TEST_LOCATION);
	});

	it("preserves nested and unit payloads", () => {
		const nested = some<number | null>(null);
		expect(Option.isSome(nested)).toBe(true);
		expect(unwrapSome(nested)).toBeNull();
		const unit = some(undefined);
		expect(Option.isSome(unit)).toBe(true);
		expect(unwrapSome(unit)).toBeUndefined();
		expect(Option.flatten(some(nested))).toBe(nested);
		const maybeNumber: number | null = 3;
		const unwrapped: number = unwrapSome(maybeNumber);
		const maybeMaybeNumber: number | Some<null> | null = some(null);
		const inner: number | null = unwrapSome(maybeMaybeNumber);
		expect([unwrapped, inner]).toEqual([3, null]);
	});

	it("copies a payload without sharing it, keeping the boxing", () => {
		type Point = { x: number };
		const duplicate = (point: Point): Point => ({ x: point.x });
		const original = some<Point>({ x: 1 });
		const copy = copySome(original, duplicate);
		unwrapSome(copy).x = 2;
		expect(unwrapSome(original).x).toBe(1);
		expect(copySome<Point>(null, duplicate)).toBeNull();
		const nested = some<Point | null>(null);
		const nestedCopy = copySome<Point | null>(nested, (inner) => copySome(inner, duplicate));
		expect(Option.isSome(nestedCopy)).toBe(true);
		expect(unwrapSome(nestedCopy)).toBeNull();
	});

	it("keeps eager and lazy fallback evaluation distinct", () => {
		const events: string[] = [];
		const eager = (() => { events.push("eager"); return 7; })();
		expect(Option.unwrapOr(2, eager)).toBe(2);
		expect(Option.unwrapOrElse(2, () => { events.push("lazy"); return 8; })).toBe(2);
		expect(events).toEqual(["eager"]);
		expect(Option.mapOrElse(null, () => 9, (value: number) => value * 2)).toBe(9);
	});

	it("supports combinators and conversion helpers", () => {
		expect(Option.isNoneOr(null, (value: number) => value > 0)).toBe(true);
		expect(Option.isNoneOr(2, (value) => value > 0)).toBe(true);
		expect(Option.filter(2, (value) => value > 3)).toBeNull();
		expect(Option.andThen(2, (value) => some(value + 1))).toBe(3);
		expect(Option.okOr(null, "missing")).toEqual({ ok: false, error: "missing" });
		expect(Option.zip(1, "a")).toEqual([1, "a"]);
		const absentZip: OptionType<[number, string]> = Option.zip(1, null);
		expect(absentZip).toBeNull();
		const absentResult: ResultType<number, string> = Option.okOrElse(null, () => "missing");
		expect(absentResult).toEqual({ ok: false, error: "missing" });
		expect(Option.xor(1, null)).toBe(1);
		expect(Option.unzip(some<[number, number | null]>([1, null]), false, true)).toEqual([1, some(null)]);
		expect(Option.transpose(some({ ok: true, value: 3 }))).toEqual({ ok: true, value: 3 });
		expect(Option.transpose(some({ ok: false, error: "bad" }))).toEqual({ ok: false, error: "bad" });
	});

	it("returns live mutable references for value-like payloads", () => {
		const place = cell(some(2));
		const payload = unwrapSome(Option.asMut(place, true));
		payload.v += 3;
		expect(place.v).toBe(5);
		const inserted = Option.getOrInsert(cell<number | null>(null), 4, true);
		inserted.v += 1;
		expect(inserted.v).toBe(5);
		const iterated = Option.iterMut(place, true).next();
		unwrapSome(iterated).v += 1;
		expect(place.v).toBe(6);
	});

	it("drops the eager get-or-insert fallback when the option is occupied", () => {
		const dropped: string[] = [];
		const place = cell<string | null>("kept");
		expect(Option.getOrInsert<string>(place, "fallback", false, (value) => dropped.push(value))).toBe("kept");
		expect(dropped).toEqual(["fallback"]);
	});

	it("returns objects directly and implements mutators", () => {
		const object = { count: 1 };
		const place = cell(some(object));
		const payload = unwrapSome(Option.asMut(place, false));
		payload.count += 1;
		expect(unwrapSome(place.v).count).toBe(2);
		expect(Option.takeIf(place, (value) => value.count === 2, false)).toBe(object);
		expect(place.v).toBeNull();
		expect(Option.replace(place, { count: 7 })).toBeNull();
		expect(Option.take(place)).toEqual({ count: 7 });
	});

	it("iterates zero or one values and uses records", () => {
		expect(collectVec(Option.iter(3))).toEqual([3]);
		expect(collectVec(Option.iter<number | null>(null))).toEqual([]);
		expect(Option.cloned(2, { clone: (value) => value + 1 })).toBe(3);
		expect(Option.unwrapOrDefault(null, { default: () => 11 })).toBe(11);
		expect(() => Option.expect(null, "wanted a value")).toThrow("wanted a value");
	});
  it("iterates an option by value, dropping an unreached payload with the iterator", () => {
    const dropped: string[] = [];
    const held = intoIterOption(some("payload"), (value) => { dropped.push(value); });
    held.drop();
    expect(dropped).toEqual(["payload"]);
    const reached = intoIterOption(some("taken"), (value) => { dropped.push(value); });
    expect(unwrapSome(reached.next())).toBe("taken");
    reached.drop();
    expect(dropped).toEqual(["payload"]);
  });
});
