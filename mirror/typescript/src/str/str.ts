import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import { codePoint, escapeCharDebug, isAsciiWhitespace, isRustWhitespace } from "../char/char.ts";
import { inRanges, mapped } from "../char/properties.ts";
import { CASE_IGNORABLE, CASED, TO_LOWERCASE_EXPANSIONS, TO_LOWERCASE_RUNS, TO_UPPERCASE_EXPANSIONS, TO_UPPERCASE_RUNS } from "../char/unicode.ts";
import { byteIndexFromUtf16, isAscii, textLength, utf16IndexFromByte, utf8Bytes } from "./utf8.ts";
import { type ArrayIter, type UncountedIter, Iter } from "../iter/iter.ts";
import type { RangeBounds } from "../ops/range.ts";
import { of, uncounted } from "../iter/sources.ts";
import { chars } from "./iterators.ts";
import { consume } from "../iter/consume.ts";
import { indexedBounds, sliceRange as checkedSliceRange, tryIndexedRange } from "../slice/range.ts";

export type StrPattern = string | readonly string[] | ((character: string) => boolean);

function matchesCharacter(character: string, pattern: StrPattern): boolean {
	return typeof pattern === "function" ? pattern(character) : typeof pattern === "string" ? character === pattern : pattern.includes(character);
}

function boundaryOrPanic(value: string, byteIndex: number, position?: "start" | "end", at?: Location): number {
	const length = textLength(value);
	if (byteIndex > length) panic(`byte index ${byteIndex} is out of bounds of \`${value}\``, FORMATTED, "report", at);
	const utf16 = utf16IndexFromByte(value, byteIndex);
	if (utf16 !== null) return utf16;
	let start = byteIndex - 1;
	while (start > 0 && utf16IndexFromByte(value, start) === null) start -= 1;
	const characterStart = utf16IndexFromByte(value, start) ?? 0;
	const character = [...value.slice(characterStart)][0] ?? "";
	const label = position === undefined ? "byte index" : `${position} byte index`;
	const location = position === undefined ? `of \`${value}\`` : "of string";
	panic(`${label} ${byteIndex} is not a char boundary; it is inside '${escapeCharDebug(character, "'")}' (bytes ${start}..${start + textLength(character)} ${location})`, FORMATTED, "report", at);
}

function boundaryOrAssert(value: string, byteIndex: number, expression: string, at?: Location): number {
	const utf16Index = utf16IndexFromByte(value, byteIndex);
	if (utf16Index === null) panic(`assertion failed: self.is_char_boundary(${expression})`, LITERAL, "report", at);
	return utf16Index;
}

function ranges(value: string): Array<[number, string]> {
	const result: Array<[number, string]> = [];
	let byteIndex = 0;
	for (const character of value) { result.push([byteIndex, character]); byteIndex += textLength(character); }
	return result;
}

function findPattern(value: string, pattern: StrPattern, reverse: boolean): Option<number> {
	if (typeof pattern === "string" && [...pattern].length !== 1) {
		const utf16Index = reverse ? value.lastIndexOf(pattern) : value.indexOf(pattern);
		return utf16Index < 0 ? null : some(byteIndexFromUtf16(value, utf16Index));
	}
	const values = ranges(value);
	if (reverse) values.reverse();
	for (const [byteIndex, character] of values) if (matchesCharacter(character, pattern)) return some(byteIndex);
	return null;
}

function prefixLength(value: string, pattern: StrPattern): number | null {
	if (typeof pattern === "string") return value.startsWith(pattern) ? pattern.length : null;
	const first = [...value][0];
	return first !== undefined && matchesCharacter(first, pattern) ? first.length : null;
}

function suffixLength(value: string, pattern: StrPattern): number | null {
	if (typeof pattern === "string") return value.endsWith(pattern) ? pattern.length : null;
	const last = [...value].at(-1);
	return last !== undefined && matchesCharacter(last, pattern) ? last.length : null;
}

function splitPattern(value: string, pattern: StrPattern): string[] {
	if (typeof pattern === "string") {
		if (pattern === "") return ["", ...value, ""];
		return value.split(pattern);
	}
	const output: string[] = [];
	let current = "";
	for (const character of value) {
		if (matchesCharacter(character, pattern)) { output.push(current); current = ""; } else current += character;
	}
	output.push(current);
	return output;
}

function splitInclusivePattern(value: string, pattern: StrPattern): string[] {
	if (typeof pattern === "string") {
		if (pattern === "") return ["", ...value];
		const output: string[] = [];
		let offset = 0;
		while (offset < value.length) {
			const index = value.indexOf(pattern, offset);
			if (index < 0) break;
			const end = index + pattern.length;
			output.push(value.slice(offset, end));
			offset = end;
		}
		if (offset < value.length) output.push(value.slice(offset));
		return output;
	}
	const output: string[] = [];
	let current = "";
	for (const character of value) {
		current += character;
		if (matchesCharacter(character, pattern)) {
			output.push(current);
			current = "";
		}
	}
	if (current !== "") output.push(current);
	return output;
}

/**
 * Rust's `slice_error_fail`: what slicing `value` from byte `start` to `end` says when it cannot.
 * Each check `slice` makes comes first; past them, the range was inclusive and ends at the length.
 */
function sliceFail(value: string, start: number, end: number, at?: Location): never {
	slice(value, start, end, at);
	return panic(`end byte index ${end} is out of bounds for string of length ${textLength(value)}`, FORMATTED, "report", at);
}

/** The bytes `value[range]` reads, or its panic. */
function indexedText(value: string, range: RangeBounds<number>, at?: Location): [number, number] {
	// A pair of bounds is made a range by `slice::range`, whose panics are a slice's.
	if (range.pair) return checkedSliceRange(range, textLength(value), at);
	const { read, start, end } = indexedBounds(range, textLength(value));
	return read ? [start, end] : sliceFail(value, start, end, at);
}

export function trimStartPattern(value: string, pattern: StrPattern): string { if (typeof pattern === "string" && [...pattern].length !== 1) { let result = value; while (pattern.length > 0 && result.startsWith(pattern)) result = result.slice(pattern.length); return result; } let index = 0; for (const character of value) { if (!matchesCharacter(character, pattern)) break; index += character.length; } return value.slice(index); }
export function trimEndPattern(value: string, pattern: StrPattern): string { if (typeof pattern === "string" && [...pattern].length !== 1) { let result = value; while (pattern.length > 0 && result.endsWith(pattern)) result = result.slice(0, -pattern.length); return result; } let index = value.length; const characters = [...value]; for (let position = characters.length - 1; position >= 0; position -= 1) { const character = characters[position]; if (character === undefined || !matchesCharacter(character, pattern)) break; index -= character.length; } return value.slice(0, index); }

export function compare(left: string, right: string): "Less" | "Equal" | "Greater" {
	const leftBytes = utf8Bytes(left); const rightBytes = utf8Bytes(right); const length = Math.min(leftBytes.length, rightBytes.length);
	for (let index = 0; index < length; index += 1) { const leftByte = leftBytes[index] ?? 0; const rightByte = rightBytes[index] ?? 0; if (leftByte < rightByte) return "Less"; if (leftByte > rightByte) return "Greater"; }
	return leftBytes.length < rightBytes.length ? "Less" : leftBytes.length > rightBytes.length ? "Greater" : "Equal";
}

export const newStr = (): string => "";

export const from = (value: string): string => value;

export const isEmpty = (value: string): boolean => value.length === 0;

export function bytes(value: string): ArrayIter<number> { return of(Array.from(utf8Bytes(value))); }

export const asBytes = (value: string): number[] => Array.from(utf8Bytes(value));

export const intoBytes = (value: string): number[] => Array.from(utf8Bytes(value));

export function slice(value: string, start: number, end: number, at?: Location): string {
		const length = textLength(value);
		if (start > length) panic(`start byte index ${start} is out of bounds for string of length ${length}`, FORMATTED, "report", at);
		if (end > length) panic(`end byte index ${end} is out of bounds for string of length ${length}`, FORMATTED, "report", at);
		if (start > end) panic(`byte range starts at ${start} but ends at ${end}`, FORMATTED, "report", at);
		return value.slice(boundaryOrPanic(value, start, "start", at), boundaryOrPanic(value, end, "end", at));
	}

export function sliceRange(value: string, range: RangeBounds<number>, at?: Location): string {
		const [start, end] = indexedText(value, range, at);
		return slice(value, start, end, at);
	}

export function get(value: string, start: number, end: number): Option<string> { if (start > end || end > textLength(value)) return null; const startIndex = utf16IndexFromByte(value, start); const endIndex = utf16IndexFromByte(value, end); return startIndex === null || endIndex === null ? null : some(value.slice(startIndex, endIndex)); }

export function getRange(value: string, range: RangeBounds<number>): Option<string> {
		const bounds = tryIndexedRange(range, textLength(value));
		return bounds === null ? null : get(value, bounds[0], bounds[1]);
	}

export const isCharBoundary = (value: string, index: number): boolean => utf16IndexFromByte(value, index) !== null;

export const contains = (value: string, pattern: StrPattern): boolean => findPattern(value, pattern, false) !== null;

export const startsWith = (value: string, prefix: StrPattern): boolean => prefixLength(value, prefix) !== null;

export const endsWith = (value: string, suffix: StrPattern): boolean => suffixLength(value, suffix) !== null;

export const find = (value: string, pattern: StrPattern): Option<number> => findPattern(value, pattern, false);

export const rfind = (value: string, pattern: StrPattern): Option<number> => findPattern(value, pattern, true);

export function split(value: string, pattern: StrPattern): UncountedIter<string> { return uncounted(splitPattern(value, pattern)); }

export function rsplit(value: string, pattern: StrPattern): UncountedIter<string> {
		if (typeof pattern !== "string" || pattern === "") return uncounted(splitPattern(value, pattern).reverse());
		const output: string[] = [];
		let end = value.length;
		while (end >= pattern.length) {
			const index = value.lastIndexOf(pattern, end - pattern.length);
			if (index < 0) break;
			output.push(value.slice(index + pattern.length, end));
			end = index;
		}
		output.push(value.slice(0, end));
		return uncounted(output);
	}

export function rmatches(value: string, pattern: StrPattern): UncountedIter<string> { return uncounted([...matches(value, pattern)].reverse()); }

export function rmatchIndices(value: string, pattern: StrPattern): UncountedIter<[number, string]> {
		if (typeof pattern !== "string" || pattern === "") return uncounted([...matchIndices(value, pattern)].reverse());
		const found: Array<[number, string]> = [];
		let end = value.length;
		while (end >= pattern.length) {
			const index = value.lastIndexOf(pattern, end - pattern.length);
			if (index < 0) break;
			found.push([byteIndexFromUtf16(value, index), pattern]);
			end = index;
		}
		return uncounted(found);
	}

/** `str::match_indices`, for a crate whose `usize` is a bigint. */
export function matchIndicesWide(value: string, pattern: StrPattern): UncountedIter<[bigint, string]> {
	return uncounted([...matchIndices(value, pattern)].map<[bigint, string]>(([index, found]) => [BigInt(index), found]));
}

/** `str::rmatch_indices`, for a crate whose `usize` is a bigint. */
export function rmatchIndicesWide(value: string, pattern: StrPattern): UncountedIter<[bigint, string]> {
	return uncounted([...rmatchIndices(value, pattern)].map<[bigint, string]>(([index, found]) => [BigInt(index), found]));
}

export function splitInclusive(value: string, pattern: StrPattern): UncountedIter<string> { return uncounted(splitInclusivePattern(value, pattern)); }

export function splitN(value: string, count: number, pattern: StrPattern): UncountedIter<string> {
		if (count === 0) return uncounted<string>([]);
		if (typeof pattern === "string") {
			if (pattern === "") { const pieces = ["", ...value]; return uncounted(pieces.length <= count ? [...pieces, ""] : [...pieces.slice(0, count - 1), pieces.slice(count - 1).join("")]); }
			const pieces: string[] = [];
			let offset = 0;
			while (pieces.length < count - 1) { const index = value.indexOf(pattern, offset); if (index < 0) break; pieces.push(value.slice(offset, index)); offset = index + pattern.length; }
			pieces.push(value.slice(offset));
			return uncounted(pieces);
		}
		const pieces: string[] = [];
		let current = "";
		for (const character of value) { if (pieces.length < count - 1 && matchesCharacter(character, pattern)) { pieces.push(current); current = ""; } else current += character; }
		pieces.push(current);
		return uncounted(pieces);
	}

export function rsplitN(value: string, count: number, pattern: StrPattern): UncountedIter<string> {
		if (count === 0) return uncounted<string>([]);
		if (typeof pattern !== "string") {
			const output: string[] = [];
			let end = value.length;
			const entries = ranges(value);
			for (let position = entries.length - 1; position >= 0 && output.length < count - 1; position -= 1) {
				const entry = entries[position];
				if (entry === undefined || !matchesCharacter(entry[1], pattern)) continue;
				const utf16Index = utf16IndexFromByte(value, entry[0]);
				if (utf16Index === null) continue;
				output.push(value.slice(utf16Index + entry[1].length, end));
				end = utf16Index;
			}
			output.push(value.slice(0, end));
			return uncounted(output);
		}
		if (pattern === "") {
			const pieces = splitPattern(value, pattern);
			if (pieces.length <= count) return uncounted(pieces.reverse());
			const tail = pieces.splice(pieces.length - count + 1);
			return uncounted([...tail.reverse(), pieces.join("")]);
		}
		const output: string[] = [];
		let end = value.length;
		while (output.length < count - 1 && end >= pattern.length) {
			const index = value.lastIndexOf(pattern, end - pattern.length);
			if (index < 0) break;
			output.push(value.slice(index + pattern.length, end));
			end = index;
		}
		output.push(value.slice(0, end));
		return uncounted(output);
	}

export function splitWhitespace(value: string): UncountedIter<string> { return uncounted(splitPattern(value, isRustWhitespace).filter((piece) => piece !== "")); }

export function splitAsciiWhitespace(value: string): UncountedIter<string> { return uncounted(splitPattern(value, isAsciiWhitespace).filter((piece) => piece !== "")); }

export function splitTerminator(value: string, pattern: StrPattern): UncountedIter<string> { const pieces = splitPattern(value, pattern); if (pieces.at(-1) === "") pieces.pop(); return uncounted(pieces); }

export function rsplitTerminator(value: string, pattern: StrPattern): UncountedIter<string> {
		const pieces = [...rsplit(value, pattern)];
		if (pieces[0] === "") pieces.shift();
		return uncounted(pieces);
	}

export function lines(value: string): UncountedIter<string> { const lines = value.split("\n"); if (lines.at(-1) === "") lines.pop(); return uncounted(lines.map((line) => line.endsWith("\r") ? line.slice(0, -1) : line)); }

export const trim = (value: string): string => trimEndPattern(trimStartPattern(value, isRustWhitespace), isRustWhitespace);

export const trimStart = (value: string): string => trimStartPattern(value, isRustWhitespace);

export const trimEnd = (value: string): string => trimEndPattern(value, isRustWhitespace);

export const trimAscii = (value: string): string => trimEndPattern(trimStartPattern(value, isAsciiWhitespace), isAsciiWhitespace);

export const trimAsciiStart = (value: string): string => trimStartPattern(value, isAsciiWhitespace);

export const trimAsciiEnd = (value: string): string => trimEndPattern(value, isAsciiWhitespace);

export const trimMatches = (value: string, pattern: StrPattern): string => trimEndPattern(trimStartPattern(value, pattern), pattern);

export function stripPrefix(value: string, prefix: StrPattern): Option<string> {
		const length = prefixLength(value, prefix);
		return length === null ? null : some(value.slice(length));
	}

export function stripSuffix(value: string, suffix: StrPattern): Option<string> {
		const length = suffixLength(value, suffix);
		return length === null ? null : some(value.slice(0, value.length - length));
	}

export function stripCircumfix(value: string, prefix: StrPattern, suffix: StrPattern): Option<string> {
		const start = prefixLength(value, prefix);
		const suffixSize = suffixLength(value, suffix);
		return start !== null && suffixSize !== null && start + suffixSize <= value.length
			? some(value.slice(start, value.length - suffixSize))
			: null;
	}

export function trimPrefix(value: string, prefix: StrPattern): string {
		const length = prefixLength(value, prefix);
		return length === null ? value : value.slice(length);
	}

export function trimSuffix(value: string, suffix: StrPattern): string {
		const length = suffixLength(value, suffix);
		return length === null ? value : value.slice(0, value.length - length);
	}

export const replace = (value: string, from: StrPattern, to: string): string => splitPattern(value, from).join(to);

export function replacen(value: string, from: StrPattern, to: string, count: number): string {
		if (count <= 0) return value;
		if (typeof from === "string") {
			if (from === "") {
				const boundaries = ["", ...value, ""];
				return boundaries.map((piece, index) => index < count ? piece + to : piece).join("");
			}
			let remaining = count;
			return value.replaceAll(from, (matched) => remaining-- > 0 ? to : matched);
		}
		let remaining = count;
		let output = "";
		for (const character of value) {
			if (remaining > 0 && matchesCharacter(character, from)) { output += to; remaining -= 1; }
			else output += character;
		}
		return output;
	}

export function toUppercase(value: string): string {
	let output = "";
	for (const character of value) output += mapped(TO_UPPERCASE_RUNS, TO_UPPERCASE_EXPANSIONS, codePoint(character));
	return output;
}

const CAPITAL_SIGMA = 0x3a3;

/**
 * Whether, past the characters the final sigma's rule skips, the next of `characters` from
 * `start` in the direction of `step` is cased. It reads no further than that one.
 */
function casedAfterIgnorable(characters: readonly string[], start: number, step: 1 | -1): boolean {
	for (let index = start; index >= 0 && index < characters.length; index += step) {
		const code = codePoint(characters[index] ?? "");
		if (inRanges(CASE_IGNORABLE, code)) continue;
		return inRanges(CASED, code);
	}
	return false;
}

/** A capital sigma lowercases to a final sigma where it ends a word, as Rust decides that. */
export function toLowercase(value: string): string {
	const characters = [...value];
	let output = "";
	characters.forEach((character, index) => {
		const code = codePoint(character);
		if (code !== CAPITAL_SIGMA) {
			output += mapped(TO_LOWERCASE_RUNS, TO_LOWERCASE_EXPANSIONS, code);
			return;
		}
		const final = casedAfterIgnorable(characters, index - 1, -1) &&
			!casedAfterIgnorable(characters, index + 1, 1);
		output += final ? "\u03c2" : "\u03c3";
	});
	return output;
}

export const toAsciiUppercase = (value: string): string => value.replace(/[a-z]/g, (character) => character.toUpperCase());

export const toAsciiLowercase = (value: string): string => value.replace(/[A-Z]/g, (character) => character.toLowerCase());

export const repeat = (value: string, count: number): string => value.repeat(count);

export const eqIgnoreAsciiCase = (left: string, right: string): boolean => left.replace(/[A-Z]/g, (character) => character.toLowerCase()) === right.replace(/[A-Z]/g, (character) => character.toLowerCase());

export function matches(value: string, pattern: StrPattern): UncountedIter<string> { if (typeof pattern === "string" && [...pattern].length !== 1) { if (pattern === "") return uncounted(new Array([...value].length + 1).fill("")); const found: string[] = []; let offset = 0; while (offset <= value.length) { const index = value.indexOf(pattern, offset); if (index < 0) break; found.push(pattern); offset = index + pattern.length; } return uncounted(found); } return uncounted(ranges(value).filter((entry) => matchesCharacter(entry[1], pattern)).map((entry) => entry[1])); }

export function matchIndices(value: string, pattern: StrPattern): UncountedIter<[number, string]> {
		if (typeof pattern === "string" && [...pattern].length !== 1) {
			if (pattern === "") {
				const boundaries = ranges(value).map<[number, string]>(([index, character]) => [index + textLength(character), ""]);
				return uncounted([[0, ""], ...boundaries]);
			}
			const found: Array<[number, string]> = [];
			let offset = 0;
			while (offset <= value.length) {
				const index = value.indexOf(pattern, offset);
				if (index < 0) break;
				found.push([byteIndexFromUtf16(value, index), pattern]);
				offset = index + pattern.length;
			}
			return uncounted(found);
		}
		return uncounted(ranges(value).filter((entry) => matchesCharacter(entry[1], pattern)));
	}

export function splitOnce(value: string, pattern: StrPattern): Option<[string, string]> { const foundOption = findPattern(value, pattern, false); if (foundOption === null) return null; const found = unwrapSome(foundOption); const matchLength = typeof pattern === "string" ? textLength(pattern) : textLength([...slice(value, found, textLength(value))][0] ?? ""); return some([slice(value, 0, found), slice(value, found + matchLength, textLength(value))]); }

export function rsplitOnce(value: string, pattern: StrPattern): Option<[string, string]> { const foundOption = findPattern(value, pattern, true); if (foundOption === null) return null; const found = unwrapSome(foundOption); const matchLength = typeof pattern === "string" ? textLength(pattern) : textLength([...slice(value, found, textLength(value))][0] ?? ""); return some([slice(value, 0, found), slice(value, found + matchLength, textLength(value))]); }

export const concat = (values: readonly string[]): string => values.join("");

export const join = (values: readonly string[], separator: string): string => values.join(separator);

export const pushStr = (value: string, suffix: string): string => value + suffix;

export const push = (value: string, character: string): string => value + character;

export function insert(value: string, byteIndex: number, character: string, at?: Location): string { const index = boundaryOrAssert(value, byteIndex, "idx", at); return value.slice(0, index) + character + value.slice(index); }

export function insertStr(value: string, byteIndex: number, inserted: string, at?: Location): string { const index = boundaryOrAssert(value, byteIndex, "idx", at); return value.slice(0, index) + inserted + value.slice(index); }

export function remove(value: string, byteIndex: number, at?: Location): [string, string] { const index = boundaryOrPanic(value, byteIndex, undefined, at); const character = [...value.slice(index)][0]; if (character === undefined) panic("cannot remove a char from the end of a string", LITERAL, "report", at); return [value.slice(0, index) + value.slice(index + character.length), character]; }

export function pop(value: string): [string, Option<string>] { const characters = [...value]; const character = characters.pop(); return character === undefined ? [value, null] : [characters.join(""), some(character)]; }

export function truncate(value: string, byteLength: number, at?: Location): string { if (byteLength >= textLength(value)) return value; return value.slice(0, boundaryOrAssert(value, byteLength, "new_len", at)); }

export const clear = (_value: string): string => "";

export function retain(value: string, predicate: (character: string) => boolean): string { return [...value].filter(predicate).join(""); }

export function drain(value: string, start: number, end: number): [string, string] { const drained = slice(value, start, end); return [slice(value, 0, start) + slice(value, end, textLength(value)), drained]; }

/** `String::drain`: the range checked by `slice::range`, then each end asserted to be a char boundary. */
export function drainRange(value: string, range: RangeBounds<number>, at?: Location): [string, string] {
		const [start, end] = checkedSliceRange(range, textLength(value), at);
		if (!isCharBoundary(value, start)) panic("assertion failed: self.is_char_boundary(start)", LITERAL, "report", at);
		if (!isCharBoundary(value, end)) panic("assertion failed: self.is_char_boundary(end)", LITERAL, "report", at);
		return drain(value, start, end);
	}

export function drainIterRange(value: string, range: RangeBounds<number>, at?: Location): [string, Iter<string>] {
		const [remaining, drained] = drainRange(value, range, at);
		return [remaining, chars(drained)];
	}

export function splitOff(value: string, byteIndex: number, at?: Location): [string, string] {
		const utf16Index = boundaryOrAssert(value, byteIndex, "at", at);
		return [value.slice(0, utf16Index), value.slice(utf16Index)];
	}

export function floorCharBoundary(value: string, byteIndex: number): number {
		let boundary = Math.min(byteIndex, textLength(value));
		while (boundary > 0 && utf16IndexFromByte(value, boundary) === null) boundary -= 1;
		return boundary;
	}

export function ceilCharBoundary(value: string, byteIndex: number): number {
		const length = textLength(value);
		let boundary = Math.min(byteIndex, length);
		while (boundary < length && utf16IndexFromByte(value, boundary) === null) boundary += 1;
		return boundary;
	}

export function splitAt(value: string, byteIndex: number): [string, string] { const at = stdLocations().text.strSplitAt; return [slice(value, 0, byteIndex, at), slice(value, byteIndex, textLength(value), at)]; }

export function splitAtChecked(value: string, byteIndex: number): Option<[string, string]> {
		return get(value, 0, byteIndex) === null ? null : some([slice(value, 0, byteIndex), slice(value, byteIndex, textLength(value))]);
	}

export function extend(value: string, values: Iterable<string>): string {
  let result = value;
  consume(values, (item) => {
    result += item;
  });
  return result;
}
