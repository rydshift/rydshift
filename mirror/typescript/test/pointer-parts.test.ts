import { describe, expect, it } from "vitest";
import { Formatter, type FormatSpec, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { ArrayIter } from "../src/iter/iter.ts";
import { of } from "../src/iter/sources.ts";
import { LESS } from "../src/cmp/ordering.ts";
import { address, placed, storage } from "../src/ptr/ptr.ts";
import { objectParts } from "../src/ptr/parts.ts";
import { placedRange, placedSlice, sliceErased, sliceLayoutAddress } from "../src/ptr/slices.ts";
import { sliceMut } from "../src/vec/indexing.ts";
import { StrHash, StrOrd, StrPointer, textEq, textFirstByte } from "../src/ptr/text.ts";
import { DefaultHasher } from "../src/hash/sip.ts";
import { finish } from "../src/hash/hash.ts";
import { PlaceAddress } from "../src/lang/address.ts";
import { cell } from "../src/lang/ref.ts";
import { placedSliceRange, placedText } from "../src/str/placed.ts";
import { RustString } from "../src/string/rust-string.ts";
import { unwrapSome } from "../src/option/option.ts";
import type { RangeBounds } from "../src/ops/range.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";

const plain: FormatSpec = new Formatter().spec;

function render<T>(value: T, record: { fmt(value: T, formatter: Formatter): unknown }): string {
	const formatter = new Formatter({ ...plain });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

const span = (start: number, end: number): RangeBounds<number> => ({ start, end, inclusive: false, exhausted: false });

describe("pointers to text", () => {
	it("print their length beside their address, as Rust's wide pointers do", () => {
		const empty = placedText(new RustString("", 0, 0));
		expect(render(empty, StrPointer())).toBe("Pointer { addr: 0x1, metadata: 0 }");
		const text = placedText(new RustString("naïve", 6, 6));
		expect(render(text, StrPointer())).toBe(`Pointer { addr: 0x${address(text).toString(16)}, metadata: 6 }`);
	});

	it("are equal where they start at one address and are as long", () => {
		const text = placedText(new RustString("abc", 3, 3));
		const head = placedSliceRange(text, span(0, 1));
		expect(address(head)).toBe(address(text));
		expect(textEq(text, head)).toBe(false);
		expect(textEq(text, placedSliceRange(text, span(0, 3)))).toBe(true);
	});

	it("order by length where their addresses are the same, and hash it after the address", () => {
		const text = placedText(new RustString("abc", 3, 3));
		const head = placedSliceRange(text, span(0, 1));
		expect(StrOrd().cmp(head, text)).toBe(LESS);
		const hashed = (target: unknown): bigint => {
			const state = new DefaultHasher();
			StrHash().hash(target, state);
			return finish(state);
		};
		expect(hashed(head)).not.toBe(hashed(text));
	});

	it("give their first byte where the text lies, and write it to the text", () => {
		const text = placedText(new RustString("éa", 3, 3));
		const first = unwrapSome(textFirstByte(text));
		expect(address(first)).toBe(address(text));
		expect(first.v).toBe(0xc3);
		const ascii = placedText(new RustString("abc", 3, 3));
		const byte = unwrapSome(textFirstByte(ascii));
		expect(byte.v).toBe(0x61);
		byte.v = 0x41;
		expect(ascii.v).toBe("Abc");
		expect(textFirstByte(null)).toBe(null);
	});

	it("reach no byte of empty text", () => {
		const empty = unwrapSome(textFirstByte(placedText(new RustString("", 0, 0))));
		expect(() => empty.v).toThrow(/empty text/);
	});
});

describe("a placed getter's iterator of objects", () => {
	it("gives each object placed where its reference lies, as the same kind of iterator", () => {
		const lying = storage(16n);
		const first = { x: 1 };
		const second = { x: 2 };
		const places = of([placed(cell(first), lying), placed(cell(second), new PlaceAddress(lying.storage, 8n))]);
		const objects = objectParts(places);
		expect(objects).toBeInstanceOf(ArrayIter);
		expect(objects.len()).toBe(2);
		expect(unwrapSome(objects.next())).toBe(first);
		expect(address(second)).toBe(lying.address + 8n);
		expect(unwrapSome(objects.nextBack())).toBe(second);
	});
});

describe("a range lent by a shared index", () => {
	it("lies where it starts in its row, and holds a copy of what it views", () => {
		const row = [1, 2, 3, 4];
		const range = placedRange(sliceMut(row, 1, 3), 4n, 4n);
		const whole = placedSlice(row, 4n, 4n);
		expect(address(range) - address(whole)).toBe(4n);
		expect(range.v).toEqual([2, 3]);
		row[1] = 9;
		expect(range.v).toEqual([2, 3]);
	});

	it("of a whole row lies where the row does", () => {
		const row = [5, 6];
		expect(address(placedRange(row, 8n, 8n))).toBe(address(placedSlice(row, 8n, 8n)));
	});
});

describe("a pointer to a slice erased to `*const ()`", () => {
	it("keeps where the slice's first element lies, and is null where the slice pointer was", () => {
		const row = [1, 2, 3, 4];
		const layout: SortLayout = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: null };
		const tail = sliceMut(row, 2, 4);
		expect(address(sliceErased(tail, layout))).toBe(sliceLayoutAddress(tail, layout));
		expect(address(sliceErased(tail, layout)) - address(sliceErased(row, layout))).toBe(8n);
		expect(sliceErased(null, layout)).toBeNull();
	});
});
