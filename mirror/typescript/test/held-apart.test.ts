import { describe, expect, it } from "vitest";
import { unplaced as unplacedCow } from "../src/borrow/cow.ts";
import { debugStructFieldsFinish } from "../src/fmt/builders.ts";
import { Formatter, StringSink, writeStrFormatter } from "../src/fmt/fmt.ts";
import { cell } from "../src/lang/ref.ts";
import type { Debug } from "../src/lang/traits.ts";
import { address, unplaced } from "../src/ptr/ptr.ts";
import { from } from "../src/string/basics.ts";
import { PartialEqPlacedStr, PlacedStrPartialEq } from "../src/string/records.ts";

describe("a value one crate holds as its place and another as itself", () => {
	it("is read through the reference made of it, which refuses to say where it lies", () => {
		const reference = unplaced("text");
		expect(reference.v).toBe("text");
		expect(() => address(reference)).toThrow("the address of a reference no borrow placed");
	});

	it("is what a `Cow` borrows, and what one owns stays as it is", () => {
		const borrowed = unplacedCow<string, string>({ tag: "Borrowed", 0: "lent" });
		expect(borrowed.tag === "Borrowed" ? borrowed[0].v : undefined).toBe("lent");
		const owned = { tag: "Owned", 0: "kept" } as const;
		expect(unplacedCow<string, string>(owned)).toBe(owned);
	});

	it("compares with a `String` either way", () => {
		expect(PartialEqPlacedStr.eq(from("one"), cell("one"))).toBe(true);
		expect(PartialEqPlacedStr.eq(from("one"), "two")).toBe(false);
		expect(PlacedStrPartialEq.eq(cell("one"), from("one"))).toBe(true);
		expect(PlacedStrPartialEq.eq("two", from("one"))).toBe(false);
	});

	it("names a field of a derived `Debug` either way", () => {
		const sink = new StringSink();
		const shown: Debug<unknown> = { fmt: (value, formatter) => writeStrFormatter(formatter, String(value)) };
		debugStructFieldsFinish(new Formatter(undefined, sink), "Point", [cell("x"), "y"], [1, 2], [shown, shown]);
		expect(sink.text).toBe("Point { x: 1, y: 2 }");
	});
});
