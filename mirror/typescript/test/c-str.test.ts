import { describe, expect, it } from "vitest";
import {
	C_BYTES,
	countBytes,
	empty,
	fromBytesUntilNul,
	fromBytesWithNul,
	fromCow,
	fromNonZero,
	fromVecWithNul,
	indexFrom,
	intoBytes,
	intoBytesWithNul,
	intoRustString,
	intoString,
	isEmpty,
	literal,
	newOfSlice,
	newOfText,
	newOfVec,
	toBytes,
	toOwned,
	toStr,
	toStringLossy,
} from "../src/ffi/c-str.ts";
import { bytes as cStrBytes, CStrBytes, cloneBytes, DebugCStrBytes, DebugCStrBytesUnsigned } from "../src/ffi/bytes.ts";
import { FromBytesUntilNulError, type FromBytesWithNulError, FromVecWithNulError, interiorNul, IntoStringError, NulError } from "../src/ffi/errors.ts";
import {
	CloneNulError,
	DebugCStr,
	DebugFromBytesUntilNulError,
	DebugFromBytesWithNulError,
	DebugFromVecWithNulError,
	DebugIntoStringError,
	DebugNulError,
	DisplayCStr,
	DisplayFromBytesUntilNulError,
	DisplayFromBytesWithNulError,
	DisplayFromVecWithNulError,
	DisplayIntoStringError,
	DisplayNulError,
	EqCStr,
	FromStrCStr,
	HashCStr,
	IndexFromCStr,
	OrdCStr,
	sourceIntoStringError,
} from "../src/ffi/records.ts";
import { cBytes, fromBytesWithNulError, fromVecWithNulError, intoStringError, nulError } from "../src/island/c-strs.ts";
import { finish, Reader, type Wire, Writer, written } from "../src/island/wire.ts";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { at } from "../src/lang/location.ts";
import { newDefaultHasher } from "../src/hash/sip.ts";
import type { Debug, Display } from "../src/lang/traits.ts";
import { capacity, made } from "../src/vec/capacity.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";

const UTF8_ERROR_LAYOUT: SortLayout = { size: 16, align: 8, copy: true, freeze: true, dropFree: true, name: "core::str::error::Utf8Error", identity: null };

function bytes(text: string): number[] {
	return Array.from(new TextEncoder().encode(text));
}

function shown<T>(value: T, record: Debug<T> | Display<T>, width: number | null = null, precision: number | null = null): string {
	const formatter = new Formatter({ ...new Formatter().spec, width, precision });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

function copied<T>(wire: Wire<T>, value: T): T {
	const writer = new Writer();
	wire.encode(writer, value);
	const reader = new Reader(written(writer).slice());
	const read = wire.decode(reader);
	finish(reader);
	return read;
}

function hashed(value: readonly number[]): bigint {
	const hasher = newDefaultHasher();
	HashCStr.hash(value, hasher);
	return hasher.finish();
}

describe("CString::new", () => {
	it("copies a borrow of bytes into room for the nul, which the box then shrinks to", () => {
		const result = newOfSlice(bytes("hi"));
		expect(result).toEqual({ ok: true, value: [0x68, 0x69, 0] });
		if (result.ok) expect(capacity(result.value)).toBe(3);
	});

	it("gives back the copy with its room for the nul where it finds one", () => {
		const refused = newOfText("a\0b");
		expect(refused.ok).toBe(false);
		if (refused.ok) return;
		expect(refused.error.position).toBe(1);
		expect(refused.error.bytes).toEqual([0x61, 0, 0x62]);
		expect(capacity(refused.error.bytes)).toBe(4);
	});

	it("gives back a vector it was handed as it was", () => {
		const handed = made([1, 0, 2], C_BYTES, 10);
		const refused = newOfVec(handed);
		expect(refused.ok).toBe(false);
		if (!refused.ok) {
			expect(refused.error.bytes).toBe(handed);
			expect(capacity(refused.error.bytes)).toBe(10);
		}
		const accepted = newOfVec(made([7], C_BYTES, 10));
		expect(accepted).toEqual({ ok: true, value: [7, 0] });
		if (accepted.ok) expect(capacity(accepted.value)).toBe(2);
	});

	it("parses text as `new` makes a C string of it", () => {
		expect(FromStrCStr.fromStr("ok")).toEqual({ ok: true, value: [0x6f, 0x6b, 0] });
	});
});

describe("C strings", () => {
	it("are their bytes and the nul, read with it or without", () => {
		const text = literal([0x61, 0x62, 0]);
		expect(toBytes(text)).toEqual([0x61, 0x62]);
		expect(countBytes(text)).toBe(2);
		expect(isEmpty(text)).toBe(false);
		expect(isEmpty(empty())).toBe(true);
		expect(intoBytesWithNul(text)).toEqual([0x61, 0x62, 0]);
	});

	it("give up their bytes in the room the box had, the nul popped", () => {
		const vector = intoBytes(literal([0x61, 0x62, 0]));
		expect(vector).toEqual([0x61, 0x62]);
		expect(capacity(vector)).toBe(3);
	});

	it("are made of bytes that end in their one nul", () => {
		expect(fromVecWithNul([0x61, 0])).toEqual({ ok: true, value: [0x61, 0] });
		expect(fromVecWithNul([0x61, 0, 0x62, 0])).toEqual({ ok: false, error: new FromVecWithNulError(1, [0x61, 0, 0x62, 0]) });
		expect(fromVecWithNul([0x61])).toEqual({ ok: false, error: new FromVecWithNulError(null, [0x61]) });
		expect(fromBytesWithNul([0x61, 0])).toEqual({ ok: true, value: [0x61, 0] });
		expect(fromBytesWithNul([0, 0])).toEqual({ ok: false, error: { tag: "InteriorNul", 0: 0 } });
		expect(fromBytesWithNul([0x61])).toEqual({ ok: false, error: { tag: "NotNulTerminated" } });
		expect(fromBytesUntilNul([0x61, 0, 0x62])).toEqual({ ok: true, value: [0x61, 0] });
		expect(fromBytesUntilNul([0x61])).toEqual({ ok: false, error: new FromBytesUntilNulError() });
		expect(fromNonZero([1, 2])).toEqual([1, 2, 0]);
	});

	it("are text where their bytes are UTF-8", () => {
		expect(toStr(literal([0x68, 0x69, 0]))).toEqual({ ok: true, value: "hi" });
		const invalid = literal([0x61, 0xff, 0]);
		const refused = toStr(invalid);
		expect(refused.ok).toBe(false);
		if (!refused.ok) expect(refused.error.validUpTo).toBe(1);
		expect(toStringLossy(invalid)).toEqual({ tag: "Owned", 0: "a\u{FFFD}" });
		expect(toStringLossy(literal([0x61, 0]))).toEqual({ tag: "Borrowed", 0: "a" });
		expect(intoString(literal([0x68, 0]))).toEqual({ ok: true, value: "h" });
		const kept = intoString(invalid);
		expect(kept.ok).toBe(false);
		if (!kept.ok) {
			expect(kept.error.inner).toEqual([0x61, 0xff, 0]);
			expect(kept.error.error.validUpTo).toBe(1);
		}
		const held = intoRustString(literal([0x68, 0x69, 0]));
		expect(held.ok).toBe(true);
		if (held.ok) expect(held.value.cap).toBe(3);
	});

	it("own a copy of what they borrow", () => {
		const borrowed = literal([0x61, 0]);
		const owned = toOwned(borrowed);
		expect(owned).toEqual(borrowed);
		expect(owned).not.toBe(borrowed);
		expect(fromCow({ tag: "Owned", 0: borrowed })).toBe(borrowed);
		expect(fromCow({ tag: "Borrowed", 0: borrowed })).not.toBe(borrowed);
	});
});

describe("A C string's records", () => {
	it("write as `ByteStr` writes them", () => {
		expect(shown(literal([0x68, 0x69, 0xff, 0]), DebugCStr)).toBe('"hi\\xff"');
		expect(shown(literal([...bytes("\t\"'\\\x7f"), 0]), DebugCStr)).toBe('"\\t\\"\\\'\\\\\\x7f"');
		expect(shown(literal([...bytes("é\u{301}\u{1F600}"), 0]), DebugCStr)).toBe('"é\\u{301}\u{1F600}"');
		expect(shown(literal([0xe2, 0x82, 0x61, 0]), DebugCStr)).toBe('"\\xe2\\x82a"');
		expect(shown(literal([0x68, 0x69, 0]), DebugCStr, 8)).toBe('"hi"');
	});

	it("display their bytes as text, padded and cut", () => {
		expect(shown(literal([0x61, 0xff, 0x62, 0]), DisplayCStr)).toBe("a\u{FFFD}b");
		expect(shown(literal([0x61, 0x62, 0]), DisplayCStr, 4)).toBe("ab  ");
		expect(shown(literal([0x61, 0x62, 0]), DisplayCStr, null, 1)).toBe("a");
	});

	it("compare and hash their bytes", () => {
		const left = literal([0x61, 0]);
		const right = literal([0x61, 0x62, 0]);
		expect(EqCStr.eq(left, { tag: "Borrowed", 0: [0x61, 0] })).toBe(true);
		expect(EqCStr.eq(left, right)).toBe(false);
		expect(OrdCStr.cmp(left, right)).toBe("Less");
		expect(OrdCStr.partialCmp(right, left)).toBe("Greater");
		expect(hashed(left)).toBe(hashed(literal([0x61, 0])));
		expect(hashed(left)).not.toBe(hashed(right));
	});
});

describe("The errors of making a C string", () => {
	it("write as Rust derives and writes them", () => {
		const nul = new NulError(1, [0x61, 0]);
		expect(shown(nul, DebugNulError)).toBe("NulError(1, [97, 0])");
		expect(shown(nul, DisplayNulError)).toBe("nul byte found in provided data at position: 1");
		expect(shown(new FromVecWithNulError(2, [0]), DebugFromVecWithNulError)).toBe(
			"FromVecWithNulError { error_kind: InteriorNul(2), bytes: [0] }",
		);
		expect(shown(new FromVecWithNulError(null, [1]), DebugFromVecWithNulError)).toBe(
			"FromVecWithNulError { error_kind: NotNulTerminated, bytes: [1] }",
		);
		expect(shown(new FromVecWithNulError(2, [0]), DisplayFromVecWithNulError)).toBe("data provided contains an interior nul byte at pos 2");
		expect(shown(new FromVecWithNulError(null, [1]), DisplayFromVecWithNulError)).toBe("data provided is not nul terminated");
		const interior: FromBytesWithNulError = { tag: "InteriorNul", 0: 3 };
		expect(shown(interior, DebugFromBytesWithNulError)).toBe("InteriorNul { position: 3 }");
		expect(shown(interior, DisplayFromBytesWithNulError)).toBe("data provided contains an interior nul byte at byte position 3");
		expect(shown(new FromBytesUntilNulError(), DebugFromBytesUntilNulError)).toBe("FromBytesUntilNulError(())");
		expect(shown(new FromBytesUntilNulError(), DisplayFromBytesUntilNulError)).toBe("data provided does not contain a nul");
	});

	it("say where a C string stops being UTF-8, and give the message padded", () => {
		const refused = intoString(literal([0xff, 0]));
		expect(refused.ok).toBe(false);
		if (refused.ok) return;
		const error: IntoStringError = refused.error;
		expect(shown(error, DebugIntoStringError)).toBe(
			'IntoStringError { inner: "\\xff", error: Utf8Error { valid_up_to: 0, error_len: Some(1) } }',
		);
		expect(shown(error, DisplayIntoStringError, 36)).toBe("C string contained non-utf8 bytes   ");
		const source = sourceIntoStringError(error, UTF8_ERROR_LAYOUT);
		expect(source.data).toBe(error.error);
		expect(source.layout).toBe(UTF8_ERROR_LAYOUT);
	});

	it("clone the bytes they hold into exactly their room", () => {
		const cloned = CloneNulError.clone(new NulError(0, made([0], C_BYTES, 9)));
		expect(capacity(cloned.bytes)).toBe(1);
	});

	it("cross a message as they were", () => {
		expect(copied(cBytes, [0x61, 0])).toEqual([0x61, 0]);
		const nul = copied(nulError, new NulError(1, made([0x61, 0], C_BYTES, 3)));
		expect(nul.position).toBe(1);
		expect(capacity(nul.bytes)).toBe(3);
		expect(copied(fromVecWithNulError, new FromVecWithNulError(null, made([1], C_BYTES, 1)))).toEqual(
			new FromVecWithNulError(null, [1]),
		);
		expect(copied(fromBytesWithNulError, { tag: "InteriorNul", 0: 4 })).toEqual({ tag: "InteriorNul", 0: 4 });
		const into = intoString(literal([0xff, 0]));
		if (!into.ok) expect(copied(intoStringError, into.error)).toEqual(into.error);
	});
});

describe("A C string indexed from a position", () => {
	it("is the C string from there, up to its nul", () => {
		const text = literal([0x61, 0x62, 0]);
		expect(indexFrom(text, { start: 1 })).toEqual([0x62, 0]);
		expect(indexFrom(text, { start: 2 })).toEqual([0]);
		expect(indexFrom(text, { start: 2n })).toEqual([0]);
	});

	it("panics past the end of its nul", () => {
		expect(() => indexFrom(literal([0x61, 0x62, 0]), { start: 3 })).toThrow("index out of bounds: the len is 3 but the index is 3");
		// `Index::index` tracks its caller: the panic is where the C string is indexed.
		const indexed = at("indexed.rs", 2, 22);
		expect(() => IndexFromCStr.index(literal([0x61, 0]), { start: 4 }, indexed)).toThrow("the len is 2 but the index is 4");
	});
});

describe("The bytes of a C string", () => {
	it("stop at its nul, and stay stopped", () => {
		const stepped = cStrBytes(literal([0x61, 0x62, 0]));
		expect(stepped.sizeHint()).toEqual([1, null]);
		expect(stepped.next()).toBe(0x61);
		const copy = cloneBytes().clone(stepped);
		expect(copy).toBeInstanceOf(CStrBytes);
		expect(copy.count()).toBe(1);
		expect(stepped.next()).toBe(0x62);
		expect(stepped.sizeHint()).toEqual([0, 0]);
		expect(stepped.next()).toBeNull();
		expect(stepped.next()).toBeNull();
		expect(copy.next()).toBe(0x62);
		expect(cStrBytes(empty()).sizeHint()).toEqual([0, 0]);
	});

	it("write their pointer and the marker of the target's `c_char`", () => {
		const stepped = cStrBytes(literal([0x61, 0]));
		const signed = shown(stepped, DebugCStrBytes);
		expect(signed.startsWith("Bytes { ptr: 0x")).toBe(true);
		expect(signed.endsWith(", phantom: PhantomData<&[i8]> }")).toBe(true);
		expect(shown(stepped, DebugCStrBytesUnsigned).endsWith(", phantom: PhantomData<&[u8]> }")).toBe(true);
		const before = shown(stepped, DebugCStrBytes);
		stepped.next();
		expect(shown(stepped, DebugCStrBytes)).not.toBe(before);
	});
});

describe("A C string's error of an interior nul", () => {
	it("crosses to a program that holds its position as a bigint", () => {
		const crossed: FromBytesWithNulError<bigint> = interiorNul({ tag: "InteriorNul", 0: 3 }, BigInt);
		expect(crossed).toEqual({ tag: "InteriorNul", 0: 3n });
		const open: FromBytesWithNulError<bigint> = interiorNul<number, bigint>({ tag: "NotNulTerminated" }, BigInt);
		expect(open).toEqual({ tag: "NotNulTerminated" });
		expect(shown(crossed, DebugFromBytesWithNulError)).toBe("InteriorNul { position: 3 }");
	});
});
