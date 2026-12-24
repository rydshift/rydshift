import { describe, expect, it } from "vitest";
import { address } from "../src/ptr/ptr.ts";
import { boxLent } from "../src/ptr/lent.ts";
import { cell } from "../src/lang/ref.ts";
import { from, pushStr, withCapacity } from "../src/string/basics.ts";
import { bufferPlace } from "../src/string/buffer.ts";
import { extendBoxes } from "../src/string/collect.ts";
import { boxedOfCow, boxedText, BoxedTextClone, placedIntoBoxedStr, placedIntoString } from "../src/str/boxed-text.ts";
import { boxedText as boxedTextWire } from "../src/island/text-wire.ts";
import { finish, Reader, Writer, written } from "../src/island/wire.ts";
import type { RustString } from "../src/string/rust-string.ts";

/** Where the text of `text` lies. */
function lies(text: RustString): bigint {
	return bufferPlace(text).address;
}

describe("boxed text where the crate reads where text lies", () => {
	it("lies where the string's buffer did when it had no spare room", () => {
		const text = from("boxed text");
		const start = lies(text);
		const boxed = placedIntoBoxedStr(text);
		expect(boxed.v).toBe("boxed text");
		expect(address(boxed)).toBe(start);
		expect(address(boxLent(boxed))).toBe(start);
	});

	it("moves as a shrink does when the string had spare room", () => {
		const text = pushStr(withCapacity(32), "spare");
		const start = lies(text);
		const boxed = placedIntoBoxedStr(text);
		expect(boxed.v).toBe("spare");
		expect(address(boxed)).not.toBe(start);
	});

	it("gives a string its buffer where the box lay, of exactly its bytes", () => {
		const boxed = placedIntoBoxedStr(from("kept"));
		const start = address(boxed);
		const made = placedIntoString(boxed);
		expect(made.text).toBe("kept");
		expect(made.cap).toBe(4);
		expect(lies(made)).toBe(start);
		expect(address(placedIntoBoxedStr(made))).toBe(start);
	});

	it("copies borrowed text into a buffer of its own", () => {
		const text = from("borrowed");
		const boxed = boxedText(cell("borrowed"));
		expect(boxed.v).toBe("borrowed");
		expect(address(boxed)).not.toBe(lies(text));
		expect(address(boxedText("other"))).not.toBe(address(boxed));
	});

	it("takes the buffer of the string a Cow owns, and copies what it borrows", () => {
		const owned = from("owned");
		const start = lies(owned);
		expect(address(boxedOfCow({ tag: "Owned", 0: owned }))).toBe(start);
		const borrowed = boxedOfCow({ tag: "Borrowed", 0: "borrowed" });
		expect(borrowed.v).toBe("borrowed");
	});

	it("clones into a buffer of its own", () => {
		const boxed = placedIntoBoxedStr(from("cloned"));
		const copy = BoxedTextClone.clone(boxed);
		expect(copy.v).toBe("cloned");
		expect(copy).not.toBe(boxed);
		expect(address(copy)).not.toBe(address(boxed));
	});

	it("is empty at its alignment, in no buffer", () => {
		expect(address(boxedText(""))).toBe(1n);
		expect(address(placedIntoBoxedStr(from("")))).toBe(1n);
		expect(address(BoxedTextClone.clone(boxedText("")))).toBe(1n);
		expect(placedIntoString(boxedText("")).cap).toBe(0);
	});

	it("is extended into a string by its text", () => {
		const place = cell(from("a"));
		extendBoxes(place, [boxedText("b"), "c"]);
		expect(place.v.text).toBe("abc");
	});

	it("crosses to an island as its text, and comes back a box of its own", () => {
		const writer = new Writer();
		boxedTextWire.encode(writer, boxedText("é"));
		const bytes = written(writer);
		expect(Array.from(bytes)).toEqual([0, 2, 0, 0, 0, 0xc3, 0xa9]);
		const reader = new Reader(bytes);
		const back = boxedTextWire.decode(reader);
		finish(reader);
		expect(back.v).toBe("é");
		expect(address(back)).not.toBe(1n);
	});
});
