import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { I32, ManuallyDrop, Str, Vec } from "../src/index.ts";

describe("ManuallyDrop", () => {
	it("writes its Debug as the struct that holds the value", () => {
		const compact = new Formatter();
		ManuallyDrop.Debug(I32.Debug).fmt(16, compact);
		expect(toStringFormatter(compact)).toBe("ManuallyDrop { value: 16 }");
	});

	it("passes the formatter's options to the value", () => {
		const pretty = new Formatter({ ...new Formatter().spec, alternate: true });
		ManuallyDrop.Debug(Vec.Debug(Str.Debug)).fmt(["a"], pretty);
		expect(toStringFormatter(pretty)).toBe('ManuallyDrop {\n    value: [\n        "a",\n    ],\n}');
	});
});
