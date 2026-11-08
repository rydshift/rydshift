import { FORMATTED, LITERAL, panic, unwinding } from "../lang/panic.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import type { Location } from "../lang/location.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import {
  codePoint,
  escapeCharDebug,
  isAsciiWhitespace,
  isRustWhitespace,
} from "../char/char.ts";
import { inRanges, mapped } from "../char/properties.ts";
import {
  CASE_IGNORABLE,
  CASED,
  TO_LOWERCASE_EXPANSIONS,
  TO_LOWERCASE_RUNS,
  TO_UPPERCASE_EXPANSIONS,
  TO_UPPERCASE_RUNS,
} from "../char/unicode.ts";
import {
  byteIndexFromUtf16,
  isAscii,
  textLength,
  utf16IndexFromByte,
  utf8Bytes,
} from "./utf8.ts";
import { type ArrayIter, Iter, UncountedIter } from "../iter/iter.ts";
import type { RangeBounds } from "../ops/range.ts";
import { of, uncounted } from "../iter/sources.ts";
import { chars } from "./iterators.ts";
import { consume } from "../iter/consume.ts";
import {
  indexedBounds,
  sliceRange as checkedSliceRange,
  tryIndexedRange,
} from "../slice/range.ts";
import type { Integer } from "../num/integer/spec.ts";
import { matches, matchIndices } from "./operations.ts";

export type StrPattern =
  | string
  | readonly string[]
  | ((character: string) => boolean);

export function matchesCharacter(
  character: string,
  pattern: StrPattern,
): boolean {
  return typeof pattern === "function"
    ? pattern(character)
    : typeof pattern === "string"
    ? character === pattern
    : pattern.includes(character);
}

export function boundaryOrPanic(
  value: string,
  byteIndex: Integer,
  position?: "start" | "end",
  at?: Location,
): number {
  const length = textLength(value);
  if (byteIndex > length) {
    panic(
      `byte index ${byteIndex} is out of bounds of \`${value}\``,
      FORMATTED,
      "report",
      at,
    );
  }
  const numeric = Number(byteIndex);
  const utf16 = utf16IndexFromByte(value, numeric);
  if (utf16 !== null) return utf16;
  let start = numeric - 1;
  while (start > 0 && utf16IndexFromByte(value, start) === null) start -= 1;
  const characterStart = utf16IndexFromByte(value, start) ?? 0;
  const character = [...value.slice(characterStart)][0] ?? "";
  const label = position === undefined
    ? "byte index"
    : `${position} byte index`;
  const location = position === undefined ? `of \`${value}\`` : "of string";
  panic(
    `${label} ${byteIndex} is not a char boundary; it is inside '${
      escapeCharDebug(character, "'")
    }' (bytes ${start}..${start + textLength(character)} ${location})`,
    FORMATTED,
    "report",
    at,
  );
}

export function boundaryOrAssert(
  value: string,
  byteIndex: Integer,
  expression: string,
  at?: Location,
): number {
  const utf16Index = utf16IndexFromByte(value, Number(byteIndex));
  if (utf16Index === null) {
    panic(
      `assertion failed: self.is_char_boundary(${expression})`,
      LITERAL,
      "report",
      at,
    );
  }
  return utf16Index;
}

export function ranges(value: string): Array<[number, string]> {
  const result: Array<[number, string]> = [];
  let byteIndex = 0;
  for (const character of value) {
    result.push([byteIndex, character]);
    byteIndex += textLength(character);
  }
  return result;
}

export function findPattern(
  value: string,
  pattern: StrPattern,
  reverse: boolean,
): Option<number> {
  if (typeof pattern === "string" && [...pattern].length !== 1) {
    const utf16Index = reverse
      ? value.lastIndexOf(pattern)
      : value.indexOf(pattern);
    return utf16Index < 0 ? null : some(byteIndexFromUtf16(value, utf16Index));
  }
  const values = ranges(value);
  if (reverse) values.reverse();
  for (const [byteIndex, character] of values) {
    if (matchesCharacter(character, pattern)) return some(byteIndex);
  }
  return null;
}

export function prefixLength(
  value: string,
  pattern: StrPattern,
): number | null {
  if (typeof pattern === "string") {
    return value.startsWith(pattern) ? pattern.length : null;
  }
  const first = [...value][0];
  return first !== undefined && matchesCharacter(first, pattern)
    ? first.length
    : null;
}

export function suffixLength(
  value: string,
  pattern: StrPattern,
): number | null {
  if (typeof pattern === "string") {
    return value.endsWith(pattern) ? pattern.length : null;
  }
  const last = [...value].at(-1);
  return last !== undefined && matchesCharacter(last, pattern)
    ? last.length
    : null;
}

export function splitPattern(value: string, pattern: StrPattern): string[] {
  if (typeof pattern === "string") {
    if (pattern === "") return ["", ...value, ""];
    return value.split(pattern);
  }
  const output: string[] = [];
  let current = "";
  for (const character of value) {
    if (matchesCharacter(character, pattern)) {
      output.push(current);
      current = "";
    } else current += character;
  }
  output.push(current);
  return output;
}

export function splitInclusivePattern(
  value: string,
  pattern: StrPattern,
): string[] {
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
function sliceFail(
  value: string,
  start: Integer,
  end: Integer,
  at?: Location,
): never {
  slice(value, start, end, at);
  return panic(
    `end byte index ${end} is out of bounds for string of length ${
      textLength(value)
    }`,
    FORMATTED,
    "report",
    at,
  );
}

/** The bytes `value[range]` reads, or its panic. */
export function indexedText(value: string, range: RangeBounds<Integer>, at?: Location): [number, number] {
	// A pair of bounds is made a range by `slice::range`, whose panics are a slice's.
	if (range.pair) return checkedSliceRange(range, textLength(value), at);
	const { read, start, end } = indexedBounds(range, textLength(value));
	return read ? [Number(start), Number(end)] : sliceFail(value, start, end, at);
}

export function trimStartPattern(value: string, pattern: StrPattern): string {
  if (typeof pattern === "string" && [...pattern].length !== 1) {
    let result = value;
    while (pattern.length > 0 && result.startsWith(pattern)) {
      result = result.slice(pattern.length);
    }
    return result;
  }
  let index = 0;
  for (const character of value) {
    if (!matchesCharacter(character, pattern)) break;
    index += character.length;
  }
  return value.slice(index);
}
export function trimEndPattern(value: string, pattern: StrPattern): string {
  if (typeof pattern === "string" && [...pattern].length !== 1) {
    let result = value;
    while (pattern.length > 0 && result.endsWith(pattern)) {
      result = result.slice(0, -pattern.length);
    }
    return result;
  }
  let index = value.length;
  const characters = [...value];
  for (let position = characters.length - 1; position >= 0; position -= 1) {
    const character = characters[position];
    if (character === undefined || !matchesCharacter(character, pattern)) break;
    index -= character.length;
  }
  return value.slice(0, index);
}

export function compare(
  left: string,
  right: string,
): "Less" | "Equal" | "Greater" {
  const leftBytes = utf8Bytes(left);
  const rightBytes = utf8Bytes(right);
  const length = Math.min(leftBytes.length, rightBytes.length);
  for (let index = 0; index < length; index += 1) {
    const leftByte = leftBytes[index] ?? 0;
    const rightByte = rightBytes[index] ?? 0;
    if (leftByte < rightByte) return "Less";
    if (leftByte > rightByte) return "Greater";
  }
  return leftBytes.length < rightBytes.length
    ? "Less"
    : leftBytes.length > rightBytes.length
    ? "Greater"
    : "Equal";
}

export const newStr = (): string => "";

export const from = (value: string): string => value;

export const isEmpty = (value: string): boolean => value.length === 0;

export function bytes(value: string): ArrayIter<number> {
  return of(Array.from(utf8Bytes(value)));
}

export const asBytes = (value: string): number[] =>
  Array.from(utf8Bytes(value));

export const intoBytes = (value: string): number[] =>
  Array.from(utf8Bytes(value));

export function slice(
  value: string,
  start: Integer,
  end: Integer,
  at?: Location,
): string {
  const length = textLength(value);
  if (start > length) {
    panic(
      `start byte index ${start} is out of bounds for string of length ${length}`,
      FORMATTED,
      "report",
      at,
    );
  }
  if (end > length) {
    panic(
      `end byte index ${end} is out of bounds for string of length ${length}`,
      FORMATTED,
      "report",
      at,
    );
  }
  if (start > end) {
    panic(
      `byte range starts at ${start} but ends at ${end}`,
      FORMATTED,
      "report",
      at,
    );
  }
  return value.slice(
    boundaryOrPanic(value, Number(start), "start", at),
    boundaryOrPanic(value, Number(end), "end", at),
  );
}

export function sliceRange(
  value: string,
  range: RangeBounds<Integer>,
  at?: Location,
): string {
  const [start, end] = indexedText(value, range, at);
  return slice(value, start, end, at);
}

export function get(
  value: string,
  start: Integer,
  end: Integer,
): Option<string> {
  if (start > end || end > textLength(value)) return null;
  const startIndex = utf16IndexFromByte(value, Number(start));
  const endIndex = utf16IndexFromByte(value, Number(end));
  return startIndex === null || endIndex === null
    ? null
    : some(value.slice(startIndex, endIndex));
}

export function getRange(
  value: string,
  range: RangeBounds<Integer>,
): Option<string> {
  const bounds = tryIndexedRange(range, textLength(value));
  return bounds === null ? null : get(value, bounds[0], bounds[1]);
}

export const isCharBoundary = (value: string, index: Integer): boolean =>
  utf16IndexFromByte(value, Number(index)) !== null;

export const contains = (value: string, pattern: StrPattern): boolean =>
  findPattern(value, pattern, false) !== null;

export const startsWith = (value: string, prefix: StrPattern): boolean =>
  prefixLength(value, prefix) !== null;

export const endsWith = (value: string, suffix: StrPattern): boolean =>
  suffixLength(value, suffix) !== null;

export const find = (value: string, pattern: StrPattern): Option<number> =>
  findPattern(value, pattern, false);

export const rfind = (value: string, pattern: StrPattern): Option<number> =>
  findPattern(value, pattern, true);

/**
 * `str::split`: the pieces, the closure it splits by, where it is one, owned by the split, which
 * drops it as a panic of it unwinds.
 */
export function split(
  value: string,
  pattern: StrPattern,
): UncountedIter<string> {
  const owned = typeof pattern === "function" ? pattern : undefined;
  let pieces: string[];
  try {
    pieces = splitPattern(value, pattern);
  } catch (error) {
    unwinding(error, () => dropClosure(owned));
    throw error;
  }
  return new UncountedIter(pieces, undefined, owned);
}

export function rsplit(
  value: string,
  pattern: StrPattern,
): UncountedIter<string> {
  if (typeof pattern !== "string" || pattern === "") {
    return uncounted(splitPattern(value, pattern).reverse());
  }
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

export function rmatches(
  value: string,
  pattern: StrPattern,
): UncountedIter<string> {
  return uncounted([...matches(value, pattern)].reverse());
}

export function rmatchIndices(
  value: string,
  pattern: StrPattern,
): UncountedIter<[number, string]> {
  if (typeof pattern !== "string" || pattern === "") {
    return uncounted([...matchIndices(value, pattern)].reverse());
  }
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
export function matchIndicesWide(
  value: string,
  pattern: StrPattern,
): UncountedIter<[bigint, string]> {
  return uncounted(
    [...matchIndices(value, pattern)].map<[bigint, string]>((
      [index, found],
    ) => [BigInt(index), found]),
  );
}

/** `str::rmatch_indices`, for a crate whose `usize` is a bigint. */
export function rmatchIndicesWide(
  value: string,
  pattern: StrPattern,
): UncountedIter<[bigint, string]> {
  return uncounted(
    [...rmatchIndices(value, pattern)].map<[bigint, string]>((
      [index, found],
    ) => [BigInt(index), found]),
  );
}

export function splitInclusive(
  value: string,
  pattern: StrPattern,
): UncountedIter<string> {
  return uncounted(splitInclusivePattern(value, pattern));
}

export * from "./operations.ts";
export * from "./searches.ts";
