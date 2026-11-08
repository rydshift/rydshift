import { describe, expect, it } from "vitest";
import type { Formatter } from "../src/fmt/fmt.ts";
import { arg, compose, type PlaceholderSpec } from "../src/fmt/arguments.ts";
import { format } from "../src/fmt/text.ts";
import { DebugTryFromIntError, DisplayTryFromIntError, DebugParseIntError, DisplayParseIntError, ParseIntError, TryFromIntError } from "../src/num/integer/errors.ts";
import { CharTryFromError, DebugCharTryFromError, DebugParseCharError, DebugTryFromCharError, DisplayCharTryFromError, DisplayParseCharError, ParseCharError, TryFromCharError } from "../src/char/convert.ts";
import { DebugParseFloatError, DisplayParseFloatError, ParseFloatError } from "../src/num/float/parse.ts";
import { DebugTryFromFloatSecsError, DisplayTryFromFloatSecsError, TryFromFloatSecsError } from "../src/time/duration.ts";
import { DebugUnit } from "../src/lang/unit.ts";

function placeholder(overrides: Partial<PlaceholderSpec> = {}): PlaceholderSpec {
	return {
		arg: 0, fill: " ", align: null, sign: null, alternate: false, zeroPad: false,
		width: null, precision: null, debugHex: null, ...overrides,
	};
}

/** `value` written by `fmt` into the placeholder `spec`. */
function written<T>(value: T, fmt: (value: T, formatter: Formatter) => unknown, spec: Partial<PlaceholderSpec>): string {
	return format(compose(["", ""], [arg(value, fmt)], [placeholder(spec)]));
}

describe("the standard library's errors", () => {
	it("pad their messages as a str's Display pads", () => {
		expect(written(new TryFromIntError("PosOverflow"), DisplayTryFromIntError.fmt, { align: "right", width: 42 }))
			.toBe("    number too large to fit in target type");
		expect(written(new ParseIntError("InvalidDigit"), DisplayParseIntError.fmt, { align: "right", width: 32 }))
			.toBe("   invalid digit found in string");
		expect(written(new ParseCharError("TooManyChars"), DisplayParseCharError.fmt, { align: "right", width: 32 }))
			.toBe("   too many characters in string");
		expect(written(new CharTryFromError(), DisplayCharTryFromError.fmt, { align: "right", width: 44 }))
			.toBe("   converted integer out of range for `char`");
		expect(written(new ParseFloatError("Invalid"), DisplayParseFloatError.fmt, { align: "right", width: 24 }))
			.toBe("   invalid float literal");
		expect(written(new TryFromFloatSecsError("Negative"), DisplayTryFromFloatSecsError.fmt, { align: "right", width: 62 }))
			.toBe("   cannot convert float seconds to Duration: value is negative");
	});

	it("are written as their derived Debug writes them, pretty where asked", () => {
		expect(written(new TryFromIntError("PosOverflow"), DebugTryFromIntError.fmt, { alternate: true }))
			.toBe("TryFromIntError(\n    PosOverflow,\n)");
		expect(written(new ParseIntError("InvalidDigit"), DebugParseIntError.fmt, { alternate: true }))
			.toBe("ParseIntError {\n    kind: InvalidDigit,\n}");
		expect(written(new ParseCharError("TooManyChars"), DebugParseCharError.fmt, { alternate: true }))
			.toBe("ParseCharError {\n    kind: TooManyChars,\n}");
		expect(written(new CharTryFromError(), DebugCharTryFromError.fmt, { alternate: true }))
			.toBe("CharTryFromError(\n    (),\n)");
		expect(written(new CharTryFromError(), DebugCharTryFromError.fmt, {})).toBe("CharTryFromError(())");
		expect(written(new TryFromCharError(), DebugTryFromCharError.fmt, {})).toBe("TryFromCharError(())");
		expect(written(new ParseFloatError("Invalid"), DebugParseFloatError.fmt, { alternate: true }))
			.toBe("ParseFloatError {\n    kind: Invalid,\n}");
		expect(written(new TryFromFloatSecsError("Negative"), DebugTryFromFloatSecsError.fmt, { alternate: true }))
			.toBe("TryFromFloatSecsError {\n    kind: Negative,\n}");
	});

	it("pads a unit's Debug", () => {
		expect(written(undefined, DebugUnit.fmt, { align: "right", width: 5 })).toBe("   ()");
	});
});
