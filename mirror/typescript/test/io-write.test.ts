import { describe, expect, it } from "vitest";
import { flush, writeBytes } from "../src/io/io.ts";
import { written } from "./island-probe.ts";

describe("io::Write on the standard streams", () => {
	it("holds standard output's partial line until a newline or a flush", () => {
		const held = written(() => writeBytes(undefined, [104, 105], false));
		expect(held.output).toBe("");
		const flushed = written(() => {
			const result = flush(undefined, false);
			expect(result.ok).toBe(true);
		});
		expect(flushed.output).toBe("hi");
		const line = written(() => writeBytes(undefined, [97, 10, 98], false));
		expect(line.output).toBe("a\n");
		expect(written(() => flush(undefined, false)).output).toBe("b");
	});

	it("writes standard error as it is written", () => {
		const result = written(() => {
			expect(writeBytes(undefined, [101], true).ok).toBe(true);
		});
		expect(result.errors).toBe("e");
	});
});
