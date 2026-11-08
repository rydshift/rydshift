import { describe, expect, it } from "vitest";
import { id } from "../src/process/process.ts";

describe("process identity", () => {
	it("is nonzero and stable", () => {
		expect(id()).not.toBe(0);
		expect(id()).toBe(id());
	});
});
