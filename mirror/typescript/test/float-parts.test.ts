import { describe, expect, it } from "vitest";
import { DEFAULT_SPEC, type FmtResult, type FormatSink, type FormatSpec, Formatter, OK_UNIT } from "../src/fmt/fmt.ts";
import { displayFloat, exponentFloat } from "../src/num/float/format.ts";
import { LowerExp as U32LowerExp } from "../src/num/integer/namespaces/u32.ts";

/** A sink that keeps each call it is written by, as a crate's writer would see them. */
class CallSink implements FormatSink {
	calls: string[] = [];
	writeStr(text: string): FmtResult {
		this.calls.push(`s${text}`);
		return OK_UNIT;
	}
	writeChar(character: string): FmtResult {
		this.calls.push(`c${character}`);
		return OK_UNIT;
	}
}

function calls(write: (formatter: Formatter) => unknown, spec: Partial<FormatSpec> = {}): string[] {
	const sink = new CallSink();
	write(new Formatter({ ...DEFAULT_SPEC, ...spec }, sink));
	return sink.calls;
}

const zeros = (count: number) => "0".repeat(count);

describe("a float written in flt2dec's parts", () => {
	it("writes each part by its own write_str", () => {
		expect(calls((formatter) => displayFloat(100, false, formatter, false))).toEqual(["s1", "s00"]);
		expect(calls((formatter) => displayFloat(100, false, formatter, true))).toEqual(["s1", "s00", "s.", "s0"]);
		expect(calls((formatter) => displayFloat(0.000123, false, formatter, false))).toEqual(["s0.", "s000", "s123"]);
		expect(calls((formatter) => exponentFloat(12.375, false, formatter, false))).toEqual(["s1", "s.", "s2375", "se", "s1"]);
		expect(calls((formatter) => exponentFloat(0.000123, false, formatter, false))).toEqual(["s1", "s.", "s23", "se-", "s4"]);
		expect(calls((formatter) => exponentFloat(0, false, formatter, false), { precision: 2 })).toEqual(["s0.", "s00", "se0"]);
	});

	it("keeps an exact rendering's zeros up to the precision among its digits", () => {
		expect(calls((formatter) => displayFloat(12.375, false, formatter, false), { precision: 6 })).toEqual(["s12", "s.", "s375000"]);
	});

	it("pads by one write_char a fill, the sign first where it pads with zeros", () => {
		expect(calls((formatter) => displayFloat(-2.5, false, formatter, false), { width: 6 })).toEqual(["c ", "c ", "s-", "s2", "s.", "s5"]);
		expect(calls((formatter) => displayFloat(-2.5, false, formatter, false), { width: 6, zeroPad: true })).toEqual(["s-", "c0", "c0", "s2", "s.", "s5"]);
		expect(calls((formatter) => displayFloat(2.5, false, formatter, false), { width: 4, zeroPad: true })).toEqual(["s", "c0", "s2", "s.", "s5"]);
	});

	it("writes digits past a float's bound as a run of zeros, 64 at a time", () => {
		expect(calls((formatter) => displayFloat(0.5, false, formatter, false), { precision: 70 })).toEqual(["s0.", `s5${zeros(61)}`, `s${zeros(8)}`]);
		expect(calls((formatter) => displayFloat(0.5, false, formatter, false), { precision: 200 }).slice(-3)).toEqual([`s${zeros(64)}`, `s${zeros(64)}`, `s${zeros(10)}`]);
	});

	it("writes an integer's zeros of precision as a run of their own", () => {
		expect(calls((formatter) => U32LowerExp.fmt(1200, formatter), { precision: 5 })).toEqual(["s1.200", "s00", "se3"]);
		expect(calls((formatter) => U32LowerExp.fmt(1200, formatter))).toEqual(["s1.2e3"]);
	});
});
