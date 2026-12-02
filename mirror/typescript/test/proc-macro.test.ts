import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { shown } from "../src/fmt/text.ts";
import { Iter } from "../src/iter/iter.ts";
import type { Location } from "../src/lang/location.ts";
import type { Debug, Display } from "../src/lang/traits.ts";
import type { Option } from "../src/option/option.ts";
import {
	bridge,
	expandExpr,
	extendStreams,
	extendTrees,
	f32Suffixed,
	f32Unsuffixed,
	f64Suffixed,
	f64Unsuffixed,
	fromStreams,
	fromTrees,
	intoIter,
	isAvailable,
	isEmpty,
	newStream,
	punctNew,
	TokenStream,
} from "../src/proc-macro/proc-macro.ts";
import {
	CloneTokenStream,
	DebugExpandError,
	DebugTokenStream,
	DefaultTokenStream,
	DisplayExpandError,
	DisplayTokenStream,
	FromStrBridged,
} from "../src/proc-macro/records.ts";

const OUTSIDE = "procedural macro API is used outside of a procedural macro";

/** Yields nothing, but says it will yield `lower` at least, and writes down what it is asked. */
class Hinted<T> extends Iter<T> {
	readonly asked: string[] = [];
	constructor(private readonly lower: number) { super(); }
	override next(): Option<T> {
		this.asked.push("next");
		return null;
	}
	override sizeHint(at?: Location): [number, Option<number>] {
		this.asked.push(at === undefined ? "size_hint" : "size_hint at a site");
		return [this.lower, null];
	}
}

function padded<T>(value: T, record: Debug<T> | Display<T>, width: number): string {
	const formatter = new Formatter({ ...new Formatter().spec, width });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

describe("proc_macro outside a procedural macro", () => {
	it("has only the empty stream, written as Rust writes it", () => {
		const stream = newStream();
		expect(isAvailable()).toBe(false);
		expect(isEmpty(stream)).toBe(true);
		expect(shown(stream, DebugTokenStream.fmt)).toBe("TokenStream []");
		expect(shown(stream, DisplayTokenStream.fmt)).toBe("");
		expect(padded(stream, DisplayTokenStream, 4)).toBe("");
		expect(CloneTokenStream.clone(stream)).toBeInstanceOf(TokenStream);
		expect(DefaultTokenStream.default()).toBe(stream);
		expect(intoIter(stream).next()).toBe(null);
	});

	it("fails to expand the empty stream, and writes the error unpadded", () => {
		const expanded = expandExpr(newStream());
		if (expanded.ok) throw new Error("`expand_expr` of an empty stream expanded");
		expect(shown(expanded.error, DebugExpandError.fmt)).toBe("ExpandError");
		expect(shown(expanded.error, DisplayExpandError.fmt)).toBe("macro expansion failed");
		expect(padded(expanded.error, DisplayExpandError, 30)).toBe("macro expansion failed");
	});

	it("panics where the bridge is asked", () => {
		expect(() => bridge("a + b")).toThrow(OUTSIDE);
		expect(() => FromStrBridged.fromStr("7u8")).toThrow(OUTSIDE);
		expect(() => punctNew("+", "Joint")).toThrow(OUTSIDE);
		expect(() => f32Suffixed(1.5)).toThrow(OUTSIDE);
	});

	it("refuses a character no punctuation and a float not finite before the bridge", () => {
		expect(() => punctNew("a", "Alone")).toThrow("unsupported character `'a'`");
		expect(() => punctNew("\n", "Alone")).toThrow("unsupported character `'\\n'`");
		expect(() => f64Suffixed(Number.NEGATIVE_INFINITY)).toThrow("Invalid float literal -inf");
		expect(() => f64Unsuffixed(Number.POSITIVE_INFINITY)).toThrow("Invalid float literal inf");
		expect(() => f32Unsuffixed(Number.NaN)).toThrow("Invalid float literal NaN");
	});

	it("asks a gathered iterator's hint at its own site, then steps it", () => {
		const trees = new Hinted<never>(3);
		expect(fromTrees(trees)).toBeInstanceOf(TokenStream);
		expect(trees.asked).toEqual(["size_hint at a site", "next"]);
		const streams = new Hinted<TokenStream>(2);
		extendStreams(newStream(), streams);
		expect(streams.asked).toEqual(["size_hint at a site", "next"]);
		expect(fromStreams(new Hinted<TokenStream>(0))).toBeInstanceOf(TokenStream);
	});

	it("refuses a hint no buffer of trees or handles holds", () => {
		// 20-byte trees fit no more than `isize::MAX` bytes; 4-byte handles fit four times as many.
		const beyondTrees = Math.floor(2 ** 63 / 20) + 1;
		expect(() => extendTrees(newStream(), new Hinted<never>(beyondTrees))).toThrow("capacity overflow");
		expect(() => fromStreams(new Hinted<TokenStream>(beyondTrees))).not.toThrow();
		expect(() => fromStreams(new Hinted<TokenStream>(2 ** 61 + 1))).toThrow("capacity overflow");
	});
});
