import { describe, expect, it } from "vitest";
import { fromU32Unchecked } from "../src/char/char.ts";
import { Formatter, type FormatSpec, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { remaining } from "../src/iter/debug.ts";
import { of } from "../src/iter/sources.ts";
import type { Debug, Display } from "../src/lang/traits.ts";
import { asciiEscapeDefault, DebugAsciiEscape, DisplayAsciiEscape, eqIgnoreAsciiCase } from "../src/vec/ascii.ts";

const plain: FormatSpec = {
	fill: " ", align: null, sign: null, alternate: false, zeroPad: false, width: null, precision: null, debugHex: null,
};

/** `value` written by `record` under `spec`. */
function written<T>(record: Display<T> | Debug<T>, value: T, spec: Partial<FormatSpec> = {}): string {
	const formatter = new Formatter({ ...plain, ...spec });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

describe("a byte's ASCII escape", () => {
	it("gives the bytes Rust's `escape_default` writes, from either end", () => {
		const newline = asciiEscapeDefault(0x0a);
		expect(newline.next()).toBe(0x5c);
		expect(newline.nextBack()).toBe(0x6e);
		expect(newline.next()).toBe(null);
		expect([...asciiEscapeDefault(0x7f)]).toEqual([...Buffer.from("\\x7f")]);
		expect([...asciiEscapeDefault(0x22)]).toEqual([0x5c, 0x22]);
		expect([...asciiEscapeDefault(0x61)]).toEqual([0x61]);
	});

	it("writes what it has left, unpadded, and its `Debug` as Rust's", () => {
		const tab = asciiEscapeDefault(0x09);
		expect(written(DisplayAsciiEscape, tab, { width: 6 })).toBe("\\t");
		tab.next();
		expect(written(DisplayAsciiEscape, tab)).toBe("t");
		expect(written(DebugAsciiEscape, tab)).toBe("EscapeDefault { .. }");
	});
});

describe("a slice iterator's `as_slice`", () => {
	it("is what the iterator has left", () => {
		const iterator = of([1, 2, 3, 4]);
		iterator.next();
		iterator.nextBack();
		expect(remaining(iterator)).toEqual([2, 3]);
	});
});

describe("`char::from_u32_unchecked`", () => {
	it("gives the `char` of a value that is one", () => {
		expect(fromU32Unchecked(0x41)).toBe("A");
		expect(fromU32Unchecked(0x1f600)).toBe("😀");
	});
});

describe("`<[u8]>::eq_ignore_ascii_case`", () => {
	it("compares bytes with ASCII letters folded and every other byte as it is", () => {
		const bytes = (text: string) => [...new TextEncoder().encode(text)];
		expect(eqIgnoreAsciiCase(bytes("Content-Type"), bytes("content-type"))).toBe(true);
		expect(eqIgnoreAsciiCase(bytes("abc"), bytes("ab"))).toBe(false);
		expect(eqIgnoreAsciiCase(bytes("Été"), bytes("éTé"))).toBe(false);
		expect(eqIgnoreAsciiCase(bytes("[@`{"), bytes("{`@["))).toBe(false);
		expect(eqIgnoreAsciiCase(bytes("Zz"), bytes("zZ"))).toBe(true);
	});
});
