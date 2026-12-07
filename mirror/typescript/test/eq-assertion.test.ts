import { describe, expect, it } from "vitest";
import { Cmp } from "../src/index.ts";
import type { PartialEq } from "../src/lang/traits.ts";

describe("Eq::assert_receiver_is_total_eq", () => {
	const equal = (left: number, right: number): boolean => left === right;

	it("runs the method of a record whose impl of Eq writes its own", () => {
		const asserted: number[] = [];
		const record: PartialEq<number> = {
			eq: equal,
			ne: (left, right) => !equal(left, right),
			isEq: true,
			assertReceiverIsTotalEq: (value) => {
				asserted.push(value);
				return undefined;
			},
		};
		expect(Cmp.assertReceiverIsTotalEq(record, 3)).toBeUndefined();
		expect(asserted).toEqual([3]);
	});

	it("does nothing for a record whose impl leaves it to the trait", () => {
		const record: PartialEq<number> = { eq: equal, ne: (left, right) => !equal(left, right), isEq: true };
		expect(Cmp.assertReceiverIsTotalEq(record, 3)).toBeUndefined();
	});
});
