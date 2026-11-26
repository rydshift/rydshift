import { describe, expect, it } from "vitest";
import { FunctionPartialEq, functionAddress, functionAddressNumber } from "../src/mem/mem.ts";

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
		expect(FunctionPartialEq.eq(doubled, doubled)).toBe(true);
		expect(FunctionPartialEq.eq(doubled, tripled)).toBe(false);
		expect(FunctionPartialEq.isEq).toBe(true);
	});
});
