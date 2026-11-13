import { describe, expect, it, vi } from "vitest";
import { ProcessAbort, ProcessExit } from "../src/io/io.ts";
import { writeStdout } from "../src/io/streams.ts";
import { abortImmediatelyOnPanic, abortOnPanic, panic, RustPanic, unwinding } from "../src/lang/panic.ts";
import { written } from "./island-probe.ts";

/** Runs `run` with the process's abort throwing in place of ending the test's process. */
function aborting(run: () => void): number {
	const aborted = vi.spyOn(process, "abort").mockImplementation(() => {
		throw new Error("the process aborted");
	});
	try {
		expect(run).toThrow("the process aborted");
		return aborted.mock.calls.length;
	} finally {
		aborted.mockRestore();
	}
}

// The strategy is the program's, set once by its modules, so these run in order: unwinding
// first, then each strategy that aborts.
describe("what a panic does", () => {
	it("runs no destructor while the end of the program passes, and runs them for anything else", () => {
		const dropped: string[] = [];
		unwinding(new ProcessExit(3), () => dropped.push("exit"));
		unwinding(new ProcessAbort(), () => dropped.push("abort"));
		unwinding(new Error("a suspended future, dropped"), () => dropped.push("other"));
		expect(dropped).toEqual(["other"]);
	});

	it("unwinds as a thrown panic by default", () => {
		expect(() => panic("boom")).toThrow(new RustPanic("boom"));
	});

	it("is reported and aborts under `abort`, losing the line waiting on standard output", () => {
		abortOnPanic();
		const streams = written(() => {
			writeStdout("never ended");
			expect(aborting(() => panic("boom"))).toBe(1);
			writeStdout("after\n");
		});
		expect(streams).toStrictEqual({ output: "after\n", errors: "\nthread 'main' panicked:\nboom\n" });
	});

	it("aborts with nothing reported under `immediate-abort`", () => {
		abortImmediatelyOnPanic();
		const streams = written(() => {
			expect(aborting(() => panic("boom"))).toBe(1);
		});
		expect(streams).toStrictEqual({ output: "", errors: "" });
	});
});
