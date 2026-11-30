import { describe, expect, it } from "vitest";
import { maxBy, maxByKey } from "../src/cmp/cmp.ts";
import { ordRecord, thenWith } from "../src/cmp/ordering.ts";
import { owning } from "../src/lang/closure.ts";
import { of } from "../src/iter/sources.ts";
import { optionInsert } from "../src/option/places.ts";
import { ref } from "../src/lang/ref.ts";
import { some } from "../src/option/option.ts";
import type { OrderingType } from "../src/cmp/index.ts";
import type { OptionType } from "../src/option/index.ts";

describe("closures a standard function takes by value", () => {
	it("drops max_by's comparison as its call ends, before the value it does not keep", () => {
		const seen: string[] = [];
		const compare = owning((left: number, right: number): OrderingType => (left < right ? "Less" : left > right ? "Greater" : "Equal"), () => seen.push("closure"));
		const kept = maxBy(1, 2, compare, (value) => seen.push(`drop ${value}`));
		expect(kept).toBe(2);
		expect(seen).toEqual(["closure", "drop 1"]);
	});

	it("drops max_by_key's key function before the value it does not keep", () => {
		const seen: string[] = [];
		const key = owning((value: OrderingType) => value, () => seen.push("closure"));
		maxByKey<OrderingType, OrderingType>("Less", "Greater", key, { partialCmp: (left, right) => ordRecord.cmp(left, right) }, (value) => seen.push(`drop ${value}`));
		expect(seen).toEqual(["closure", "drop Less"]);
	});

	it("drops then_with's closure whether it calls it or not", () => {
		const seen: string[] = [];
		expect(thenWith("Equal", owning((): OrderingType => "Less", () => seen.push("called")))).toBe("Less");
		expect(thenWith("Greater", owning((): OrderingType => "Less", () => seen.push("uncalled")))).toBe("Greater");
		expect(seen).toEqual(["called", "uncalled"]);
	});
});

describe("drops that panic", () => {
	it("drops the rest of a vector's iterator as one element's drop panics", () => {
		const seen: number[] = [];
		const iterator = of([1, 2, 3], (value: number) => {
			seen.push(value);
			if (value === 1) throw new Error("drop panics");
		});
		expect(() => iterator.drop()).toThrow("drop panics");
		expect(seen).toEqual([1, 2, 3]);
	});

	it("leaves an option holding what insert gave it where the old value's drop panics", () => {
		let held: OptionType<string> = some("old");
		const place = ref<OptionType<string>>(() => held, (value) => {
			held = value;
		});
		expect(() => optionInsert<string>(place, "new", false, () => {
			throw new Error("drop panics");
		})).toThrow("drop panics");
		expect(held).toEqual(some("new"));
	});
});
