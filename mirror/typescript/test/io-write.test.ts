import { describe, expect, it } from "vitest";
import { StderrWrite, StdoutWrite } from "../src/io/streams.ts";
import { written } from "./island-probe.ts";

describe("io::Write on the standard streams", () => {
	it("holds standard output's partial line until a newline or a flush", () => {
		const held = written(() => StdoutWrite.writeAll(undefined, [104, 105]));
		expect(held.output).toBe("");
		const flushed = written(() => {
			const result = StdoutWrite.flush(undefined);
			expect(result.ok).toBe(true);
		});
		expect(flushed.output).toBe("hi");
		const line = written(() => StdoutWrite.writeAll(undefined, [97, 10, 98]));
		expect(line.output).toBe("a\n");
		expect(written(() => StdoutWrite.flush(undefined)).output).toBe("b");
	});

	it("writes standard error as it is written", () => {
		const result = written(() => {
			expect(StderrWrite.writeAll(undefined, [101]).ok).toBe(true);
		});
		expect(result.errors).toBe("e");
	});
});
