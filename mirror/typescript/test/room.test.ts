import { describe, expect, it } from "vitest";
import { reserve as reserveText, withCapacity as textWithCapacity } from "../src/str/room.ts";
import { reserve, reserveRing, withCapacity } from "../src/vec/room.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";
import { TEST_LOCATION } from "./std-locations-table.ts";

const WORD = { size: 8, align: 8, copy: true, freeze: true, dropFree: true, name: "u64", identity: UNREAD_IDENTITY };
const UNIT = { size: 0, align: 1, copy: true, freeze: true, dropFree: true, name: "()", identity: UNREAD_IDENTITY };
/** `usize::MAX` as the runtime takes it: the power of two nearest it. */
const USIZE_MAX = 2 ** 64;

describe("room asked of a vector or a string", () => {
	it("is granted where it fits an isize", () => {
		expect(withCapacity(4, WORD)).toEqual([]);
		expect(textWithCapacity(16)).toBe("");
		expect(reserve([1, 2], 8, WORD)).toBeUndefined();
		expect(reserveText("caf\u{e9}", 4)).toBeUndefined();
	});

	it("overflows past an isize, and for zero-sized elements only past a usize", () => {
		expect(() => withCapacity(USIZE_MAX, WORD)).toThrow("capacity overflow");
		expect(() => textWithCapacity(USIZE_MAX)).toThrow("capacity overflow");
		expect(withCapacity(USIZE_MAX, UNIT)).toEqual([]);
		expect(() => reserve([undefined], USIZE_MAX, UNIT)).toThrow("capacity overflow");
		expect(() => reserveText("ab", USIZE_MAX)).toThrow("capacity overflow");
	});

	it("of a deque overflows by its own check before its buffer's", () => {
		expect(() => reserveRing(2, USIZE_MAX, UNIT, TEST_LOCATION)).toThrow("capacity overflow");
		expect(reserveRing(1, 2 ** 53, UNIT, TEST_LOCATION)).toBeUndefined();
	});
});
