import { describe, expect, it } from "vitest";
import { type FormatSpec, Formatter, toString } from "../src/fmt/fmt.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../src/fmt/builders.ts";
import { fmtError, formatted, formatter } from "../src/island/format.ts";
import { begin, send } from "../src/island/island.ts";
import { finish, result, unit } from "../src/island/wire.ts";
import { string } from "../src/island/text-wire.ts";
import { ok } from "../src/result/result.ts";
import { probe } from "./island-probe.ts";

const PLAIN: FormatSpec = {
	fill: " ", align: null, sign: null, alternate: false, zeroPad: false,
	width: null, precision: null, debugHex: null,
};

/** What the probe writes when it formats its corner with a formatter like `lent`. */
async function corner(lent: Formatter): Promise<string> {
	const island = await probe();
	const writer = begin();
	formatter.encode(writer, lent);
	const answer = send(island, "probe_format", writer);
	const written = string.decode(answer);
	expect(result(unit, fmtError).decode(answer)).toStrictEqual(ok(undefined));
	finish(answer);
	return written;
}

describe("a formatter lent to an island", () => {
	it("formats there with the options it has here", async () => {
		expect(await corner(new Formatter(PLAIN))).toBe("Corner { x: 1, y: -2 }");
		expect(await corner(new Formatter({ ...PLAIN, alternate: true }))).toBe("Corner {\n    x: 1,\n    y: -2,\n}");
		expect(await corner(new Formatter({ ...PLAIN, sign: "+" }))).toBe("Corner { x: +1, y: -2 }");
		expect(await corner(new Formatter({ ...PLAIN, width: 3, fill: "\u{E9}", align: "right" })))
			.toBe("Corner { x: \u{E9}\u{E9}1, y: \u{E9}-2 }");
	});

	it("refuses a width no Rust formatter has", () => {
		const writer = begin();
		expect(() => formatter.encode(writer, new Formatter({ ...PLAIN, width: 65536 })))
			.toThrow("a width or a precision of 65536 is more than a formatter can be told");
	});

	it("writes what was formatted there as deep as pretty output here is", async () => {
		const pretty = new Formatter({ ...PLAIN, alternate: true });
		const text = await corner(new Formatter({ ...PLAIN, alternate: true }));
		const island = { fmt: (written: string, inner: Formatter) => formatted(inner, written) };
		finishDebugStruct(fieldDebugStruct(debugStruct(pretty, "Outer"), "corner", text, island));
		expect(toString(pretty)).toBe("Outer {\n    corner: Corner {\n        x: 1,\n        y: -2,\n    },\n}");
		const inline = new Formatter(PLAIN);
		formatted(inline, "one\ntwo");
		expect(toString(inline)).toBe("one\ntwo");
	});
});
