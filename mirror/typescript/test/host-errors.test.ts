import { describe, expect, it } from "vitest";
import { hostError } from "../src/env/host.ts";
import { kind, rawOsError } from "../src/io/error.ts";

describe("hostError", () => {
	it("reads the number of a failure Node reports by its errno", () => {
		const error = hostError({ code: "ENOENT", errno: -2 });
		expect(rawOsError(error)).toBe(2);
		expect(kind(error)).toBe("NotFound");
	});

	it("reads the number of a failure of Deno's own by the name of its code", () => {
		const error = hostError({ name: "NotFound", code: "ENOENT" });
		expect(rawOsError(error)).toBe(2);
		expect(kind(error)).toBe("NotFound");
	});

	it("throws again what names no error of the system", () => {
		const thrown = new TypeError("not a system error");
		expect(() => hostError(thrown)).toThrow(thrown);
		expect(() => hostError({ code: "NOT_AN_ERRNO" })).toThrow();
	});
});
