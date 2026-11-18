import { describe, expect, it } from "vitest";
import { Formatter, type FormatSpec, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import type { Display } from "../src/lang/traits.ts";
import { I16, I32, I64, I8, U16, U32, U8 } from "../src/index.ts";

/** What `from_str_radix` gives, as the value or the kind of its error. */
function parsed(parse: (value: string, radix: number) => { ok: true; value: number | bigint } | { ok: false; error: { kind: string } }, text: string, radix = 10): number | bigint | string {
	const result = parse(text, radix);
	return result.ok ? result.value : result.error.kind;
}

const plain: FormatSpec = {
	fill: " ", align: null, sign: null, alternate: false, zeroPad: false, width: null, precision: null, debugHex: null,
};

/** `value` written by `record` under `spec`. */
function written<T>(record: Display<T>, value: T, spec: Partial<FormatSpec> = {}): string {
	const formatter = new Formatter({ ...plain, ...spec });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

describe("integers of up to 32 bits from their text", () => {
	it("takes each width's bounds and rejects one past them, by the side they pass", () => {
		expect(parsed(I8.fromStrRadix, "-128")).toBe(-128);
		expect(parsed(I8.fromStrRadix, "127")).toBe(127);
		expect(parsed(I8.fromStrRadix, "-129")).toBe("NegOverflow");
		expect(parsed(I8.fromStrRadix, "128")).toBe("PosOverflow");
		expect(parsed(U8.fromStrRadix, "255")).toBe(255);
		expect(parsed(U8.fromStrRadix, "256")).toBe("PosOverflow");
		expect(parsed(I16.fromStrRadix, "-32768")).toBe(-32768);
		expect(parsed(U16.fromStrRadix, "65536")).toBe("PosOverflow");
		expect(parsed(I32.fromStrRadix, "-2147483648")).toBe(-2147483648);
		expect(parsed(I32.fromStrRadix, "2147483648")).toBe("PosOverflow");
		expect(parsed(U32.fromStrRadix, "4294967295")).toBe(4294967295);
		expect(parsed(U32.fromStrRadix, "4294967296")).toBe("PosOverflow");
	});

	it("stops at the first digit past the range, however many follow", () => {
		expect(parsed(U32.fromStrRadix, "9".repeat(400))).toBe("PosOverflow");
		expect(parsed(I32.fromStrRadix, `-${"9".repeat(400)}`)).toBe("NegOverflow");
		expect(parsed(U32.fromStrRadix, "zzzzzzzzzzzz", 36)).toBe("PosOverflow");
		expect(parsed(U8.fromStrRadix, `${"0".repeat(60)}7`)).toBe(7);
	});

	it("reads a sign as Rust does, with negative zero as zero", () => {
		const zero = parsed(I32.fromStrRadix, "-0");
		expect(Object.is(zero, 0)).toBe(true);
		expect(parsed(I8.fromStrRadix, "+5")).toBe(5);
		expect(parsed(I8.fromStrRadix, "-")).toBe("InvalidDigit");
		expect(parsed(I8.fromStrRadix, "+")).toBe("InvalidDigit");
		expect(parsed(I8.fromStrRadix, "")).toBe("Empty");
		expect(parsed(U8.fromStrRadix, "-0")).toBe("InvalidDigit");
		expect(parsed(U8.fromStrRadix, "-1")).toBe("InvalidDigit");
	});

	it("reads digits of any radix in either case, and none past it", () => {
		expect(parsed(U8.fromStrRadix, "ff", 16)).toBe(255);
		expect(parsed(U8.fromStrRadix, "FF", 16)).toBe(255);
		expect(parsed(I32.fromStrRadix, "-z", 36)).toBe(-35);
		expect(parsed(U8.fromStrRadix, "2", 2)).toBe("InvalidDigit");
		expect(parsed(U8.fromStrRadix, "1 ", 10)).toBe("InvalidDigit");
	});

	it("parses a wider integer as it did", () => {
		expect(parsed(I64.fromStrRadix, "-9223372036854775808")).toBe(-9223372036854775808n);
		expect(parsed(I64.fromStrRadix, "9223372036854775808")).toBe("PosOverflow");
	});
});

describe("integers of up to 32 bits written", () => {
	it("writes the bounds of each width", () => {
		expect(written(I8.Display, -128)).toBe("-128");
		expect(written(I32.Display, -2147483648)).toBe("-2147483648");
		expect(written(U32.Display, 4294967295)).toBe("4294967295");
		expect(written(I32.Display, -0)).toBe("0");
	});

	it("writes a negative number's two's complement in the other bases", () => {
		expect(written(I8.LowerHex, -1)).toBe("ff");
		expect(written(I32.LowerHex, -1)).toBe("ffffffff");
		expect(written(I32.UpperHex, -2147483648)).toBe("80000000");
		expect(written(I8.Binary, -128)).toBe("10000000");
		expect(written(I16.Octal, -1)).toBe("177777");
		expect(written(U32.LowerHex, 4294967295)).toBe("ffffffff");
	});

	it("pads around the sign and prefix as `pad_integral` does", () => {
		expect(written(I32.LowerHex, 255, { sign: "+", alternate: true, zeroPad: true, width: 6 })).toBe("+0x0ff");
		expect(written(I32.Display, -5, { width: 8 })).toBe("      -5");
		expect(written(I32.Display, -5, { width: 8, align: "left", fill: "*" })).toBe("-5******");
		expect(written(I32.Display, -5, { zeroPad: true, width: 5 })).toBe("-0005");
		expect(written(I32.Display, 12345, { width: 3 })).toBe("12345");
	});
});
