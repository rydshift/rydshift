import { describe, expect, it } from "vitest";
import { ThinPartialEq } from "../src/ptr/ptr.ts";
import { functionAddress, functionAddressNumber } from "../src/mem/mem.ts";

describe("function addresses", () => {
	it("assigns one stable nonzero address to a function object", () => {
		const functionValue = () => 3;
		const address = functionAddress(functionValue);
		expect(address).not.toBe(0n);
		expect(functionAddress(functionValue)).toBe(address);
		expect(functionAddressNumber(functionValue)).toBe(Number(address));
	});
});

describe("function pointer equality", () => {
	it("holds a function equal to itself and to no other", () => {
		const doubled = (value: number) => value * 2;
		const tripled = (value: number) => value * 3;
		expect(ThinPartialEq<(value: number) => number>().eq(doubled, doubled)).toBe(true);
		expect(ThinPartialEq<(value: number) => number>().eq(doubled, tripled)).toBe(false);
	});
});
