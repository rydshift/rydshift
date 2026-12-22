import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { bool, char, f32, f64, i128, i16, i32, i64, i8, u128, u16, u32, u64, u8 } from "../src/island/codec.ts";
import { array, finish, names, of, option, readVariant, Reader, result, unit, type Wire, writeVariant, Writer, written } from "../src/island/wire.ts";
import { ownedVec, vec } from "../src/island/runs.ts";
import { rustString, string as ownedString, text } from "../src/island/text-wire.ts";
import type { OptionType } from "../src/option/index.ts";
import { Some, some } from "../src/option/option.ts";
import { err, ok } from "../src/result/result.ts";
import { RustString } from "../src/string/rust-string.ts";
import { bufferOf, capacity, made } from "../src/vec/capacity.ts";
import { built } from "../src/collections/btree-map/building.ts";
import { BTreeSet } from "../src/collections/btree-set/btree-set.ts";
import { binaryHeap, btreeMap, btreeSet, linkedList } from "../src/island/collections.ts";
import { bound, cow, duration, range, rangeFrom, reverse } from "../src/island/messages.ts";
import { numericRange } from "../src/ops/range.ts";
import { lazy } from "../src/island/makers.ts";
import { ipAddr, socketAddr } from "../src/island/net-messages.ts";
import { osBuffer } from "../src/island/paths.ts";
import { BinaryHeap } from "../src/collections/binary-heap/binary-heap.ts";
import { LinkedList, pushBack } from "../src/collections/linked-list/linked-list.ts";
import { type Ordering, Reverse } from "../src/cmp/cmp.ts";
import type { Ord, PartialOrd } from "../src/lang/traits.ts";
import { boundsRangeFrom } from "../src/ops/range_records.ts";
import { poll } from "../src/island/values.ts";
import { Duration } from "../src/time/duration.ts";

/** How integers compare, which an ordered collection of them is built with. */
const NumberOrd: Ord<number> = {
	cmp: (left, right) => (left < right ? "Less" : left > right ? "Greater" : "Equal"),
};

/** The values and their bytes that both halves of the codec are held to. */
const CORPUS = readFileSync(new URL("../../../rydshift_island/corpus.txt", import.meta.url), "utf-8")
	.split("\n")
	.filter((line) => line.length > 0 && !line.startsWith("#"))
	.map((line) => {
		const [name, type, intoHex, fromHex] = line.split(" ");
		if (name === undefined || type === undefined || intoHex === undefined || fromHex === undefined) throw new Error(`a line of the corpus is not four fields: ${line}`);
		return { name, type, intoHex, fromHex };
	});

function hexOf(bytes: Uint8Array): string {
	if (bytes.length === 0) return "-";
	return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function bytesOf(hex: string): Uint8Array {
	if (hex === "-") return new Uint8Array(0);
	return Uint8Array.from(hex.match(/../g) ?? [], (pair) => Number.parseInt(pair, 16));
}

function encoded<T>(wire: Wire<T>, value: T): string {
	const writer = new Writer();
	wire.encode(writer, value);
	return hexOf(written(writer));
}

/** The one value the bytes are, with none left over. */
function decoded<T>(wire: Wire<T>, hex: string): T {
	const reader = new Reader(bytesOf(hex));
	const value = wire.decode(reader);
	finish(reader);
	return value;
}

const pair: Wire<[number, string]> = of<[number, string]>({
	encode(writer, value) {
		i8.encode(writer, value[0]);
		ownedString.encode(writer, value[1]);
	},
	decode: (reader) => [i8.decode(reader), ownedString.decode(reader)],
});

/** The lines of the corpus that have been checked. */
const checked: string[] = [];

/**
 * Checks the corpus line `name` against `value`, both ways, comparing what `compared` takes of
 * each: an endless range, which equality would step through forever, is compared by its start.
 */
function crosses<T>(
	name: string,
	type: string,
	wire: Wire<T>,
	value: T,
	compared: (value: T) => unknown = (whole) => whole,
): undefined {
	const line = CORPUS.find((candidate) => candidate.name === name && candidate.type === type);
	if (line === undefined) throw new Error(`the corpus has no \`${name}\` of type \`${type}\``);
	expect(encoded(wire, value), `\`${name}\` as bytes`).toBe(line.intoHex);
	const read = decoded(wire, line.fromHex);
	// The bytes of what was read say more than its equality does: a zero keeps its sign. They
	// are written first, as equality steps through a value that is its own iterator, a range.
	expect(encoded(wire, read), `\`${name}\` read and written again`).toBe(line.intoHex);
	expect(compared(read), `\`${name}\` from bytes`).toStrictEqual(compared(value));
	checked.push(name);
}

describe("the program's half of the byte codec", () => {
	it("reads every line of the corpus as the value it is here", () => {
		crosses("byte", "u8", u8, 255);
		crosses("negative", "i32", i32, -2);
		crosses("short", "i16", i16, -32768);
		crosses("wide", "u64", u64, 2n ** 63n);
		crosses("signed_wide", "i64", i64, -(2n ** 63n));
		crosses("widest", "u128", u128, 2n ** 128n - 2n);
		crosses("lowest", "i128", i128, -(2n ** 127n));
		crosses("single", "f32", f32, 1.5);
		crosses("negative_zero", "f64", f64, -0);
		crosses("smallest", "f64", f64, 5e-324);
		crosses("truth", "bool", bool, true);
		crosses("falsehood", "bool", bool, false);
		crosses("letter", "char", char, "\u{1F600}");
		crosses("null_letter", "char", char, "\0");
		crosses("text", "text", ownedString, "h\u{E9}llo \u{1F600}");
		crosses("empty_text", "text", ownedString, "");
		// A vector crosses with the layout its growth reads, as one the island answered has.
		const bytes = { size: 1, align: 1 };
		const halves = { size: 2, align: 2 };
		const vectors = { size: 24, align: 8 };
		crosses("bytes", "vec_u8", ownedVec(u8), made([1, 2, 3], bytes));
		crosses("no_bytes", "vec_u8", ownedVec(u8), made([], bytes));
		crosses("nested", "vec_vec_u16", ownedVec(ownedVec(u16)), made([made([1], halves), made([], halves), made([2, 3], halves)], vectors));
		crosses("pair", "tuple_i8_text", pair, [-1, "a"]);
		crosses("triple", "array_u16_3", array(u16, 3), [1, 2, 3]);
		crosses("some", "option_u32", option(u32), 7);
		crosses("none", "option_u32", option(u32), null);
		crosses<OptionType<OptionType<boolean>>>("some_none", "option_option_bool", option(option(bool)), new Some(null));
		crosses<OptionType<OptionType<boolean>>>("some_some", "option_option_bool", option(option(bool)), true);
		crosses("ok", "result_u8_text", result(u8, ownedString), ok(9));
		crosses("err", "result_u8_text", result(u8, ownedString), err("no"));
		crosses("unit", "unit", unit, undefined);
		// A `PhantomData` is `undefined` here, which the unit codec reads and writes.
		crosses("marker", "phantom_data", unit, undefined);
		crosses("texts", "vec_text", ownedVec(ownedString), made(["", "\u{20AC}"], vectors));
		// An ordered collection is built from its keys in order, as its codec builds it.
		const tree = btreeMap(u8, ownedString, NumberOrd);
		crosses("tree", "btreemap_u8_text", tree, built(NumberOrd, [[1, "a"], [2, ""]]));
		crosses("empty_tree", "btreemap_u8_text", tree, built<number, string>(NumberOrd, []));
		crosses("set", "btreeset_u16", btreeSet(u16, NumberOrd), new BTreeSet(built(NumberOrd, [[1, true], [3, true]]), NumberOrd));
		crosses("path", "pathbuf", osBuffer, made([0x61, 0x2f, 0x62], bytes));
		crosses("unspoken_path", "pathbuf", osBuffer, made([0xff, 0x2f], bytes));
		crosses("borrowed_cow", "cow_text", cow(text, ownedString), { tag: "Borrowed", 0: "ab" });
		crosses("owned_cow", "cow_text", cow(text, ownedString), { tag: "Owned", 0: "ab" });
		crosses("boxed_text", "box_text", text, "ab");
		crosses("boxed_slice", "box_slice_u16", vec(u16), [1, 2]);
		crosses("range", "range_u32", range(u32, numericRange), numericRange(3, 7));
		crosses("less", "ordering", names<Ordering>(["Less", "Equal", "Greater"]), "Less");
		crosses("greater", "ordering", names<Ordering>(["Less", "Equal", "Greater"]), "Greater");
		crosses("status", "exit_code", i32, 42);
		crosses("failure", "exit_code", i32, 1);
		const short = 0x0a000001;
		const long = 0x20010db8_00000000_00000000_00000001n;
		crosses("pause", "duration", duration, new Duration(3n, 250_000_000));
		crosses("address", "ip_addr", ipAddr, { tag: "V4", 0: short });
		crosses("long_address", "ip_addr", ipAddr, { tag: "V6", 0: long });
		crosses("socket", "socket_addr", socketAddr, { tag: "V4", 0: { ip: short, port: 8080 } });
		crosses("long_socket", "socket_addr", socketAddr, { tag: "V6", 0: { ip: long, port: 443, flowinfo: 7, scopeId: 2 } });
		const list = new LinkedList<number>();
		for (const value of [1, 2]) pushBack(list, value);
		crosses("list", "linked_list_u8", linkedList(u8), list);
		const order: PartialOrd<number> = { partialCmp: NumberOrd.cmp };
		const heap = new BinaryHeap(order);
		heap.values = made([3, 1], bytes, 4);
		crosses("heap", "binary_heap_u8", binaryHeap(u8, order), heap);
		crosses("reversed", "reverse_u8", reverse(u8), new Reverse(7));
		crosses("excluded", "bound_u8", bound(u8), { tag: "Excluded", 0: 5 });
		crosses("unbounded", "bound_u8", bound(u8), { tag: "Unbounded" });
		crosses("ready", "poll_u8", poll(u8), { tag: "Ready", 0: 3 });
		crosses("pending", "poll_u8", poll(u8), { tag: "Pending" });
		crosses("from", "range_from_u8", rangeFrom(u8, boundsRangeFrom), boundsRangeFrom(4), (from) => from.start);
		crosses("wide_tuple", "tuple_u8_8", array(u8, 8), [1, 2, 3, 4, 5, 6, 7, 8]);
		expect(checked).toStrictEqual(CORPUS.map((line) => line.name));
	});

	it("keeps every bit of a wide integer on either side of zero", () => {
		for (const value of [0n, 1n, -1n, 2n ** 64n, -(2n ** 64n), 2n ** 127n - 1n, -(2n ** 127n), 0x0123456789ABCDEF_FEDCBA9876543210n]) {
			expect(decoded(i128, encoded(i128, value))).toBe(value);
		}
		for (const value of [0n, 1n, 2n ** 64n - 1n, 2n ** 64n, 2n ** 128n - 1n]) {
			expect(decoded(u128, encoded(u128, value))).toBe(value);
		}
	});

	it("makes room as it writes", () => {
		const long = "\u{1F600}".repeat(5000);
		expect(decoded(text, encoded(text, long))).toBe(long);
		const many = Array.from({ length: 70_000 }, (_, index) => index % 65_536);
		expect(decoded(vec(u16), encoded(vec(u16), many))).toStrictEqual(many);
	});

	it("keeps owned capacities and the vector layout", () => {
		const numbers = decoded(ownedVec(u16), "02000000010002000a0000000000000002000000000000000200000000000000");
		expect(numbers).toStrictEqual([1, 2]);
		expect(capacity(numbers)).toBe(10);
		expect(bufferOf(numbers)?.layout).toStrictEqual({ size: 2, align: 2 });
		expect(encoded(ownedVec(u16), numbers)).toBe("02000000010002000a0000000000000002000000000000000200000000000000");

		const roomy = decoded(rustString, "0002000000c3a90c00000000000000");
		expect(roomy).toStrictEqual(new RustString("é", 2, 12));
		expect(encoded(rustString, roomy)).toBe("0002000000c3a90c00000000000000");
		expect(decoded(ownedString, "0002000000c3a90c00000000000000")).toBe("é");

		const withoutLayout = [1, 2, 3];
		// One that keeps no layout says so with an alignment no type has, and is read back as one.
		expect(encoded(ownedVec(u8), withoutLayout)).toBe(`030000000102030300000000000000${"00".repeat(16)}`);
		const unlaid = decoded(ownedVec(u8), encoded(ownedVec(u8), withoutLayout));
		expect(unlaid).toStrictEqual([1, 2, 3]);
		expect(bufferOf(unlaid)).toBe(undefined);
		const withRoom = made([1], { size: 1, align: 1 }, 9);
		expect(encoded(ownedVec(u8), withRoom)).toBe("0100000001090000000000000001000000000000000100000000000000");
		const roomAgain = decoded(ownedVec(u8), encoded(ownedVec(u8), withRoom));
		expect(capacity(roomAgain)).toBe(9);
	});

	it("wraps an option whose payload could be taken for none", () => {
		const nested = option(option(u8));
		expect(decoded(nested, "00")).toBe(null);
		expect(decoded(nested, "0100")).toStrictEqual(some<OptionType<number>>(null));
		expect(decoded(nested, "010107")).toBe(7);
	});

	it("numbers the variants of an enum", () => {
		const writer = new Writer();
		writeVariant(writer, 3);
		writeVariant(writer, 0xFFFF_FFFF);
		const reader = new Reader(written(writer));
		expect(readVariant(reader)).toBe(3);
		expect(readVariant(reader)).toBe(0xFFFF_FFFF);
		finish(reader);
	});

	it("makes a lazy codec the first time it is used, and only then", () => {
		let makes = 0;
		const later = lazy(() => {
			makes += 1;
			return u16;
		});
		expect(makes).toBe(0);
		expect(encoded(later, 258)).toBe("0201");
		expect(decoded(later, "0201")).toBe(258);
		expect(makes).toBe(1);
	});

	it("refuses an answer that ends early or runs on", () => {
		expect(() => decoded(u32, "010203")).toThrow("the island's answer ends inside a value");
		expect(() => decoded(u8, "")).toThrow("the island's answer ends inside a value");
		expect(() => decoded(i128, "00".repeat(15))).toThrow("the island's answer ends inside a value");
		expect(() => decoded(text, "0005000000616263")).toThrow("the island's answer ends inside a value");
		expect(() => decoded(vec(u8), "ffffffff01")).toThrow("the island's answer ends inside a value");
		expect(() => decoded(array(u16, 2), "010002")).toThrow("the island's answer ends inside a value");
		expect(() => decoded(u8, "0102")).toThrow("1 bytes are left after the last value of the island's answer");
		expect(() => decoded(unit, "000000")).toThrow("3 bytes are left after the last value of the island's answer");
	});

	it("refuses bytes that are no value of the type", () => {
		expect(() => decoded(bool, "02")).toThrow("the byte 2 of the island's answer is not a bool");
		expect(() => decoded(char, "00d80000")).toThrow("0xd800 in the island's answer is not a char");
		expect(() => decoded(char, "00001100")).toThrow("0x110000 in the island's answer is not a char");
		expect(() => decoded(text, "0002000000c328")).toThrow();
		expect(() => decoded(option(u8), "0200")).toThrow("the byte 2 of the island's answer names no case of an Option");
		expect(() => decoded(result(u8, u8), "0700")).toThrow("the byte 7 of the island's answer names no case of a Result");
	});

	it("refuses to write what the island could not read", () => {
		expect(() => encoded(text, "half \uD83D")).toThrow("a string with half of a surrogate pair is not text an island can read");
		expect(() => encoded(char, "")).toThrow("an empty string is not a char");
		expect(() => encoded(array(u8, 3), [1, 2])).toThrow("an array of 2 elements crosses where one of 3 does");
	});

	it("writes text after a byte that says it is in no allocation the island copies", () => {
		expect(encoded(text, "ab")).toBe("00020000006162");
		expect(decoded(text, "00020000006162")).toBe("ab");
		expect(decoded(text, `01${"07".repeat(16)}020000006162`)).toBe("ab");
		expect(() => decoded(text, "02020000006162")).toThrow("the island's answer says 2 of where text is");
	});

	it("does not take a mark at the start of text for anything but text", () => {
		// A byte order mark is a character like any other in a Rust string.
		expect(decoded(text, encoded(text, "﻿marked"))).toBe("﻿marked");
	});
});
