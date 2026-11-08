import { describe, expect, it } from "vitest";
import { iterator } from "../src/num/integer/crossing.ts";
import { of, repeat } from "../src/iter/sources.ts";
import { collectVec } from "../src/iter/collect.ts";

const copy = { clone: (value: number) => value };

describe("an iterator whose items cross", () => {
	it("gives each item converted", () => {
		expect(collectVec(iterator(of([1, 2, 3]), (value: number) => BigInt(value)))).toEqual([1n, 2n, 3n]);
	});

	it("counts as the iterator it converts, which an endless repeat refuses at once", () => {
		expect(() => iterator(repeat(1, copy), (value: number) => BigInt(value)).count()).toThrow("iterator is infinite");
	});

	it("takes the nth as the iterator it converts", () => {
		const items = iterator(of([4, 5, 6]), (value: number) => BigInt(value));
		expect(items.nth(1)).toBe(5n);
		expect(items.next()).toBe(6n);
	});
});
