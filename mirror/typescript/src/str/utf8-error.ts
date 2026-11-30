import type { Cow } from "../borrow/cow.ts";
import type { Clone, Debug, Display, PartialEq } from "../lang/traits.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import type { Option } from "../option/option.ts";
import { Debug as DebugOption } from "../option/option.ts";
import { Debug as DebugVec } from "../vec/records.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import type { Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";

/** `str::Utf8Error`: how many bytes are UTF-8, and how many after them are not, when known. */
export class Utf8Error {
	constructor(
		readonly validUpTo: number,
		/** `None` when the bytes end in the middle of a character. */
		readonly errorLen: Option<number>,
	) {}
}

/** `string::FromUtf8Error`: the bytes that are not UTF-8, and where they stop being. */
export class FromUtf8Error {
	constructor(
		readonly bytes: number[],
		readonly error: Utf8Error,
	) {}
}

/** Where `bytes` stop being UTF-8, as `str::from_utf8` reports it, or `null` when they are. */
function byteAt(bytes: Slice<number>, index: number): number | undefined {
	return bytes instanceof SliceMut ? bytes.array[bytes.start + index] : bytes[index];
}

function utf8Error(bytes: Slice<number>): Utf8Error | null {
	let index = 0;
	while (index < bytes.length) {
		const first = byteAt(bytes, index) ?? 0;
		if (first <= 0x7f) {
			index += 1;
			continue;
		}
		const width = first >= 0xc2 && first <= 0xdf ? 2 : first >= 0xe0 && first <= 0xef ? 3 : first >= 0xf0 && first <= 0xf4 ? 4 : 0;
		if (width === 0) return new Utf8Error(index, 1);
		// Each byte present is checked before the sequence is found short: one that cannot
		// continue it ends the valid bytes there.
		for (let offset = 1; offset < width; offset += 1) {
			const byte = byteAt(bytes, index + offset);
			if (byte === undefined) return new Utf8Error(index, null);
			const low = offset === 1 ? (first === 0xe0 ? 0xa0 : first === 0xf0 ? 0x90 : 0x80) : 0x80;
			const high = offset === 1 ? (first === 0xed ? 0x9f : first === 0xf4 ? 0x8f : 0xbf) : 0xbf;
			if (byte < low || byte > high) return new Utf8Error(index, offset);
		}
		index += width;
	}
	return null;
}

/** UTF-8 to text, keeping a leading byte order mark as the character it is. */
function decode(bytes: Slice<number>, fatal: boolean): string {
	return new TextDecoder("utf-8", { fatal, ignoreBOM: true }).decode(Uint8Array.from(bytes));
}

/** `String::from_utf8`. */
export function fromUtf8(bytes: number[]): Result<string, FromUtf8Error> {
	const error = utf8Error(bytes);
	return error === null ? ok(decode(bytes, true)) : err(new FromUtf8Error(bytes, error));
}

/** `str::from_utf8`. */
export function fromUtf8Str(bytes: Slice<number>): Result<string, Utf8Error> {
	const error = utf8Error(bytes);
	return error === null ? ok(decode(bytes, true)) : err(error);
}

/** `str::from_utf8_unchecked`, whose caller guarantees valid UTF-8. */
export function fromUtf8Unchecked(bytes: Slice<number>): string {
	return decode(bytes, true);
}

/**
 * `String::from_utf8_lossy`: each longest piece that cannot begin a character becomes U+FFFD,
 * as both Rust and the WHATWG decoder replace it. Text that is all valid is borrowed.
 */
export function fromUtf8Lossy(bytes: Slice<number>): Cow<string, string> {
	return utf8Error(bytes) === null
		? { tag: "Borrowed", 0: decode(bytes, true) }
		: { tag: "Owned", 0: decode(bytes, false) };
}

export const validUpTo = (error: Utf8Error): number => error.validUpTo;

export const errorLen = (error: Utf8Error): Option<number> => error.errorLen;

export const utf8ErrorOf = (error: FromUtf8Error): Utf8Error => error.error;

export const intoBytes = (error: FromUtf8Error): number[] => error.bytes;

export const asBytes = (error: FromUtf8Error): number[] => error.bytes;

function describe(error: Utf8Error): string {
	return error.errorLen === null
		? `incomplete utf-8 byte sequence from index ${error.validUpTo}`
		: `invalid utf-8 sequence of ${error.errorLen} bytes from index ${error.validUpTo}`;
}

export const DisplayUtf8Error: Display<Utf8Error> = {
	fmt: (value, formatter: Formatter) => writeStrFormatter(formatter, describe(value)),
};

export const DebugUtf8Error: Debug<Utf8Error> = {
	fmt: (value, formatter: Formatter) =>
		finishDebugStruct(
			fieldDebugStruct(
				fieldDebugStruct(debugStruct(formatter, "Utf8Error"), "valid_up_to", value.validUpTo, DebugUsize),
				"error_len",
				value.errorLen,
				DebugOption(DebugU8),
			),
		),
};

export const PartialEqUtf8Error: PartialEq<Utf8Error> = {
	eq: (left, right) => left.validUpTo === right.validUpTo && left.errorLen === right.errorLen,
};

export const CloneUtf8Error: Clone<Utf8Error> = { clone: (value) => value };

export const DisplayFromUtf8Error: Display<FromUtf8Error> = {
	fmt: (value, formatter: Formatter) => writeStrFormatter(formatter, describe(value.error)),
};

export const DebugFromUtf8Error: Debug<FromUtf8Error> = {
	fmt: (value, formatter: Formatter) =>
		finishDebugStruct(
			fieldDebugStruct(
				fieldDebugStruct(debugStruct(formatter, "FromUtf8Error"), "bytes", value.bytes, DebugVec(DebugU8)),
				"error",
				value.error,
				DebugUtf8Error,
			),
		),
};

export const PartialEqFromUtf8Error: PartialEq<FromUtf8Error> = {
	eq: (left, right) =>
		PartialEqUtf8Error.eq(left.error, right.error) &&
		left.bytes.length === right.bytes.length &&
		left.bytes.every((byte, index) => byte === right.bytes[index]),
};

export const CloneFromUtf8Error: Clone<FromUtf8Error> = {
	clone: (value) => new FromUtf8Error([...value.bytes], value.error),
};
