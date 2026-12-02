import { describe, expect, it } from "vitest";
import { capacity } from "../src/vec/capacity.ts";
import { tryReserve, tryReserveExact, withCapacity } from "../src/vec/room.ts";
import { checkedBuckets } from "../src/collections/hash-map/raw/capacity.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";

const LAYOUT = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: "0" };

describe("a vector's try_reserve", () => {
	it("grows as reserve grows where the room fits", () => {
		const values = withCapacity<number>(3, LAYOUT);
		values.push(1, 2, 3);
		expect(tryReserve(values, 10, LAYOUT).ok).toBe(true);
		expect(capacity(values)).toBe(13);
		expect(tryReserveExact(values, 2, LAYOUT).ok).toBe(true);
		expect(capacity(values)).toBe(13);
	});

	it("reports a capacity overflow and keeps its room where the bytes pass an isize", () => {
		const values = withCapacity<number>(3, LAYOUT);
		const result = tryReserve(values, 2n ** 62n, LAYOUT);
		expect(result.ok).toBe(false);
		expect(capacity(values)).toBe(3);
	});
});

describe("a hash table's buckets", () => {
	it("are refused where eight times the capacity passes a usize, or the table's bytes an isize", () => {
		expect(checkedBuckets(2n ** 61n, WIDE, 8)).toBe(undefined);
		expect(checkedBuckets(2n ** 59n, WIDE, 8)).toBe(undefined);
		expect(checkedBuckets(100n, WIDE, 8)).toBe(128);
		expect(checkedBuckets(3n, WIDE, 1)).toBe(16);
	});
});
