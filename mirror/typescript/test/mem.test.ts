import { describe, expect, it } from "vitest";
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
