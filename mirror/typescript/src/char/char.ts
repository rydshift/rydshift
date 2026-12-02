import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import { type Ref, ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { CHAR_ENCODE_UTF8, CHAR_FROM_DIGIT_RADIX, CHAR_TO_DIGIT_RADIX } from "../lang/std-locations.ts";
import type {
	Clone,
	Debug,
	Default,
	Display,
	Hash,
	Ord,
	PartialEq,
	PartialOrd,
} from "../lang/traits.ts";
import { type ArrayIter, Iter } from "../iter/iter.ts";
import { utf8Bytes, utf8Length } from "../str/utf8.ts";
import { arrayOf, length, set, type Slice } from "../vec/indexing.ts";
import { CaseMapping } from "./case.ts";
import { inRanges, mapped } from "./properties.ts";
import {
	ALPHABETIC,
	ESCAPED,
	LOWERCASE,
	NUMERIC,
	TO_LOWERCASE_EXPANSIONS,
	TO_LOWERCASE_RUNS,
	TO_UPPERCASE_EXPANSIONS,
	TO_UPPERCASE_RUNS,
	UPPERCASE,
} from "./unicode.ts";
import { of } from "../iter/sources.ts";
import { failed, pad as padFormatter, writeChar as writeCharFormatter, writeStrFormatter } from "../fmt/fmt.ts";
import { fromChar as rustStringFromChar } from "../string/basics.ts";
import { writeU32 as writeU32Hasher } from "../hash/hash.ts";
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";

export function codePoint(character: string): number {
	return character.codePointAt(0) ?? 0;
}

function compare(left: string, right: string): "Less" | "Equal" | "Greater" {
	const leftCodePoint = codePoint(left);
	const rightCodePoint = codePoint(right);
	return leftCodePoint < rightCodePoint ? "Less" : leftCodePoint > rightCodePoint ? "Greater" : "Equal";
}

export function isRustWhitespace(character: string): boolean {
	const value = codePoint(character);
	return value === 0x09 || value === 0x0a || value === 0x0b || value === 0x0c || value === 0x0d ||
		value === 0x20 || value === 0x85 || value === 0xa0 || value === 0x1680 ||
		(value >= 0x2000 && value <= 0x200a) || value === 0x2028 || value === 0x2029 ||
		value === 0x202f || value === 0x205f || value === 0x3000;
}

function mustEscapeDebug(character: string): boolean {
	return inRanges(ESCAPED, codePoint(character));
}

export function escapeCharDebug(character: string, quote: "'" | "\""): string {
	if (character === quote) return `\\${quote}`;
	if (character === "\\") return "\\\\";
	if (character === "\n") return "\\n";
	if (character === "\r") return "\\r";
	if (character === "\t") return "\\t";
	if (character === "\0") return "\\0";
	return mustEscapeDebug(character) ? `\\u{${codePoint(character).toString(16)}}` : character;
}

export function fromU32(value: number): Option<string> {
		return Number.isInteger(value) && value >= 0 && value <= 0x10ffff && !(value >= 0xd800 && value <= 0xdfff)
			? some(String.fromCodePoint(value))
			: null;
	}

/** `char::from_u32_unchecked`, defined only for a `value` that is a `char`, which it gives. */
export function fromU32Unchecked(value: number): string {
		return String.fromCodePoint(value);
	}

export function fromDigit(value: number, radix: number): Option<string> {
		if (radix > 36) panic("from_digit: radix is too high (maximum 36)", LITERAL, "report", stdAt(CHAR_FROM_DIGIT_RADIX));
		if (!Number.isInteger(value) || value < 0 || value >= radix) return null;
		return some(String.fromCodePoint(value < 10 ? 48 + value : 97 + value - 10));
	}

export function toDigit(character: string, radix: number): Option<number> {
		if (radix < 2 || radix > 36) panic("to_digit: invalid radix -- radix must be in the range 2 to 36 inclusive", LITERAL, "report", stdAt(CHAR_TO_DIGIT_RADIX));
		const value = codePoint(character);
		const digit = value >= 48 && value <= 57 ? value - 48
			: value >= 65 && value <= 90 ? value - 65 + 10
			: value >= 97 && value <= 122 ? value - 97 + 10
			: -1;
		return digit >= 0 && digit < radix ? some(digit) : null;
	}

/**
 * `encode_utf8`: the character's bytes written at the start of `dst`, and the `&mut str` of them,
 * which reads them where they are and writes through to them.
 */
export function encodeUtf8(character: string, dst: Slice<number>): Ref<string> {
	const encoded = utf8Bytes(character);
	const room = length(dst);
	if (room < encoded.length) {
		const code = codePoint(character).toString(16).toUpperCase().padStart(4, "0");
		panic(`encode_utf8: need ${encoded.length} bytes to encode U+${code} but buffer has just ${room}`, FORMATTED, "report", stdAt(CHAR_ENCODE_UTF8));
	}
	encoded.forEach((byte, index) => set(dst, index, byte));
	const width = encoded.length;
	return ref(
		() => new TextDecoder().decode(Uint8Array.from(arrayOf(dst).slice(0, width))),
		(text) => utf8Bytes(text).forEach((byte, index) => set(dst, index, byte)),
	);
}

export function isDigit(character: string, radix: number): boolean {
		return toDigit(character, radix) !== null;
	}

export const isAlphabetic = (character: string): boolean => inRanges(ALPHABETIC, codePoint(character));

export const isNumeric = (character: string): boolean => inRanges(NUMERIC, codePoint(character));

export const isAlphanumeric = (character: string): boolean => isAlphabetic(character) || isNumeric(character);

export const isUppercase = (character: string): boolean => inRanges(UPPERCASE, codePoint(character));

export const isLowercase = (character: string): boolean => inRanges(LOWERCASE, codePoint(character));

/** The `Cc` category, which Unicode never changes. */
export function isControl(character: string): boolean {
	const value = codePoint(character);
	return value <= 0x1f || (value >= 0x7f && value <= 0x9f);
}

export const isAscii = (character: string): boolean => codePoint(character) < 0x80;

export const isAsciiAlphabetic = (character: string): boolean => /^[A-Za-z]$/.test(character);

export const isAsciiUppercase = (character: string): boolean => /^[A-Z]$/.test(character);

export const isAsciiLowercase = (character: string): boolean => /^[a-z]$/.test(character);

export const isAsciiAlphanumeric = (character: string): boolean => /^[A-Za-z0-9]$/.test(character);

export const isAsciiDigit = (character: string): boolean => /^[0-9]$/.test(character);

export const isAsciiOctdigit = (character: string): boolean => /^[0-7]$/.test(character);

export const isAsciiHexDigit = (character: string): boolean => /^[A-Fa-f0-9]$/.test(character);

export function isAsciiPunctuation(character: string): boolean {
		const value = codePoint(character);
		return (value >= 0x21 && value <= 0x2f) || (value >= 0x3a && value <= 0x40) ||
			(value >= 0x5b && value <= 0x60) || (value >= 0x7b && value <= 0x7e);
	}

export function isAsciiGraphic(character: string): boolean {
		const value = codePoint(character);
		return value >= 0x21 && value <= 0x7e;
	}

export function isAsciiWhitespace(character: string): boolean {
		return character === " " || character === "\t" || character === "\n" || character === "\r" ||
			character === "\v" || character === "\f";
	}

export function isAsciiControl(character: string): boolean {
		const value = codePoint(character);
		return value < 0x20 || value === 0x7f;
	}

export function toUppercase(character: string): CaseMapping {
		return new CaseMapping([...mapped(TO_UPPERCASE_RUNS, TO_UPPERCASE_EXPANSIONS, codePoint(character))]);
	}

export function toLowercase(character: string): CaseMapping {
		return new CaseMapping([...mapped(TO_LOWERCASE_RUNS, TO_LOWERCASE_EXPANSIONS, codePoint(character))]);
	}

export const toAsciiUppercase = (character: string): string => /^[a-z]$/.test(character) ? character.toUpperCase() : character;

export const toAsciiLowercase = (character: string): string => /^[A-Z]$/.test(character) ? character.toLowerCase() : character;

export function eqIgnoreAsciiCase(left: string, right: string): boolean {
		return toAsciiLowercase(left) === toAsciiLowercase(right);
	}

export const lenUtf16 = (character: string): number => character.length;

export function escapeDebug(character: string): ArrayIter<string> {
		return of([...(character === "\"" ? "\\\"" : escapeCharDebug(character, "'"))]);
	}

/**
 * `char::EscapeDebug`'s `Display`, as Rust's: a `char` written as it is is written whole however
 * far it was stepped, as Rust reads it from where it keeps it, and an escape writes what it has
 * left, unpadded.
 */
export const DisplayEscapeDebug = {
	fmt: (escape: ArrayIter<string>, formatter: Formatter): FmtResult => {
		const [only] = escape.values;
		if (escape.values.length === 1 && only !== undefined) return writeCharFormatter(formatter, only.value);
		return writeStrFormatter(
			formatter,
			escape.values.slice(escape.front, escape.back).map((entry) => entry.value).join(""),
		);
	},
} satisfies Display<ArrayIter<string>>;

/** `char::EscapeDebug`'s `Debug`: `EscapeDebug(EscapeIterInner('..'))`, what its `Display` writes,
 * quoted. */
export const DebugEscapeDebug = {
	fmt: (escape: ArrayIter<string>, formatter: Formatter): FmtResult => {
		const quoted = {
			fmt: (value: ArrayIter<string>, inner: Formatter) => {
				const opened = writeStrFormatter(inner, "'");
				if (failed(opened)) return opened;
				const written = DisplayEscapeDebug.fmt(value, inner);
				if (failed(written)) return written;
				return writeStrFormatter(inner, "'");
			},
		} satisfies Debug<ArrayIter<string>>;
		const iterInner = {
			fmt: (value: ArrayIter<string>, inner: Formatter) =>
				finishDebugTuple(fieldDebugTuple(debugTuple(inner, "EscapeIterInner"), value, quoted)),
		} satisfies Debug<ArrayIter<string>>;
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "EscapeDebug"), escape, iterInner));
	},
} satisfies Debug<ArrayIter<string>>;

export const PartialEqChar = { eq: (left: string, right: string) => left === right } satisfies PartialEq<string>;

export const PartialOrdChar = { partialCmp: compare } satisfies PartialOrd<string>;

export const OrdChar = { cmp: compare } satisfies Ord<string>;

export const HashChar = {
		hash: (value: string, state: Hasher): undefined => writeU32Hasher(state, codePoint(value)),
		primitiveKey: true,
	} satisfies Hash<string> & { primitiveKey: true };

export const CloneChar = { clone: (value: string) => value } satisfies Clone<string>;

export const DefaultChar = { default: () => "\0" } satisfies Default<string>;

/** Rust's: the `char` by `write_char` where nothing pads or cuts it, and padded otherwise. */
export const DisplayChar = {
		fmt: (value: string, formatter: Formatter): FmtResult =>
			formatter.spec.width === null && formatter.spec.precision === null
				? writeCharFormatter(formatter, value)
				: padFormatter(formatter, value),
		specToString: rustStringFromChar,
	} satisfies Display<string>;

/** Between single quotes: the `char` by `write_char` where it needs no escape, its escape by `write_str` otherwise, as Rust's `EscapeDebug` writes them. */
export const DebugChar = {
		fmt: (value: string, formatter: Formatter): FmtResult => {
			const opened = writeCharFormatter(formatter, "'");
			if (failed(opened)) return opened;
			const escaped = escapeCharDebug(value, "'");
			const body = escaped === value ? writeCharFormatter(formatter, value) : writeStrFormatter(formatter, escaped);
			return failed(body) ? body : writeCharFormatter(formatter, "'");
		},
	} satisfies Debug<string>;
