import { describe, expect, it } from "vitest";
import { hostPosition } from "../src/fs/host.ts";

describe("hostPosition", () => {
	it("gives the kernel's offset as none", () => {
		expect(hostPosition(null)).toBe(null);
	});

	it("gives an offset a number holds exactly as that number", () => {
		expect(hostPosition(0n)).toBe(0);
		expect(hostPosition(8n)).toBe(8);
		expect(hostPosition(BigInt(Number.MAX_SAFE_INTEGER))).toBe(Number.MAX_SAFE_INTEGER);
	});

	it("keeps an offset past what a number holds exactly as the bigint", () => {
		const past = BigInt(Number.MAX_SAFE_INTEGER) + 1n;
		expect(hostPosition(past)).toBe(past);
		expect(hostPosition(2n ** 62n)).toBe(2n ** 62n);
	});
});
