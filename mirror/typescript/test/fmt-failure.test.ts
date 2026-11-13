import { describe, expect, it } from "vitest";
import { error, type FmtResult, Formatter, writeStr } from "../src/fmt/fmt.ts";
import { arg, compose, type PlaceholderSpec } from "../src/fmt/arguments.ts";
import { display, format, render, shown, text, writeString } from "../src/fmt/text.ts";
import { print } from "../src/io/streams.ts";
import { cell } from "../src/lang/ref.ts";
import { written } from "./island-probe.ts";

/** A `Display` that writes part of itself, then fails on its own. */
function failing(_value: undefined, formatter: Formatter): FmtResult {
	writeStr(formatter, "partial");
	return { ok: false, error: error() };
}

const PLAIN: PlaceholderSpec = { arg: 0, fill: " ", align: null, sign: null, alternate: false, zeroPad: false, width: null, precision: null, debugHex: null };

/** `"<{}> after"` of the failing value. */
function failingArguments() {
	return compose(["<", "> after"], [arg(undefined, failing)], [PLAIN]);
}

describe("an implementation that fails on its own", () => {
	it("ends a write into a string there, with what it wrote kept and its error given", () => {
		const text = cell("");
		expect(writeString(text, failingArguments())).toStrictEqual({ ok: false, error: error() });
		expect(text.v).toBe("<partial");
	});

	it("is a panic of `format!`, `to_string` and printing, as Rust's is", () => {
		expect(() => format(failingArguments())).toThrow("a formatting trait implementation returned an error when the underlying stream did not: Error");
		expect(() => display(undefined, failing)).toThrow("a Display implementation returned an error unexpectedly: Error");
		const streams = written(() => {
			expect(() => print(failingArguments())).toThrow("a formatting trait implementation returned an error when the underlying stream did not");
			print(compose(["\n"], [], []));
		});
		expect(streams.output).toBe("<partial\n");
	});

	it("is written as it is where a panic's message shows it", () => {
		expect(render(undefined, failing)).toBe("partial");
	});
});

describe("a template already made", () => {
	it("writes its text as arguments that format nothing", () => {
		expect(format(text(`made ${3} times`))).toBe("made 3 times");
	});

	it("writes a value by its Display, and panics where one fails on its own", () => {
		expect(shown(undefined, (_value: undefined, formatter: Formatter) => writeStr(formatter, "shown"))).toBe("shown");
		expect(() => shown(undefined, failing)).toThrow("a formatting trait implementation returned an error when the underlying stream did not: Error");
	});
});
