import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Option } from "../option/index.ts";
import type { Slice } from "../vec/indexing.ts";
import { some, unwrapSome } from "../option/option.ts";
import {
  codePoint,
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
import { byteIndexFromUtf16, textLength, utf16IndexFromByte } from "./utf8.ts";
import { Iter, type UncountedIter } from "../iter/iter.ts";
import type { RangeBounds } from "../ops/range.ts";
import { uncounted } from "../iter/sources.ts";
import { chars } from "./iterators.ts";
import { consume } from "../iter/consume.ts";
import { sliceRange as checkedSliceRange } from "../slice/range.ts";
import type { Integer } from "../num/integer/spec.ts";
import {
  boundaryOrAssert,
  boundaryOrPanic,
  findPattern,
  get,
  isCharBoundary,
  matchesCharacter,
  prefixLength,
  ranges,
  rsplit,
  slice,
  splitInclusivePattern,
  splitPattern,
  type StrPattern,
  suffixLength,
  trimEndPattern,
  trimStartPattern,
} from "./str.ts";

export function splitWhitespace(value: string): UncountedIter<string> {
  return uncounted(
    splitPattern(value, isRustWhitespace).filter((piece) => piece !== ""),
  );
}

export function splitAsciiWhitespace(value: string): UncountedIter<string> {
  return uncounted(
    splitPattern(value, isAsciiWhitespace).filter((piece) => piece !== ""),
  );
}

export function splitTerminator(
  value: string,
  pattern: StrPattern,
): UncountedIter<string> {
  const pieces = splitPattern(value, pattern);
  if (pieces.at(-1) === "") pieces.pop();
  return uncounted(pieces);
}

export function rsplitTerminator(
  value: string,
  pattern: StrPattern,
): UncountedIter<string> {
  const pieces = [...rsplit(value, pattern)];
  if (pieces[0] === "") pieces.shift();
  return uncounted(pieces);
}

export function lines(value: string): UncountedIter<string> {
  const lines = value.split("\n");
  if (lines.at(-1) === "") lines.pop();
  return uncounted(
    lines.map((line) => line.endsWith("\r") ? line.slice(0, -1) : line),
  );
}

export const trim = (value: string): string =>
  trimEndPattern(trimStartPattern(value, isRustWhitespace), isRustWhitespace);

export const trimStart = (value: string): string =>
  trimStartPattern(value, isRustWhitespace);

export const trimEnd = (value: string): string =>
  trimEndPattern(value, isRustWhitespace);

export const trimAscii = (value: string): string =>
  trimEndPattern(trimStartPattern(value, isAsciiWhitespace), isAsciiWhitespace);

export const trimAsciiStart = (value: string): string =>
  trimStartPattern(value, isAsciiWhitespace);

export const trimAsciiEnd = (value: string): string =>
  trimEndPattern(value, isAsciiWhitespace);

export const trimMatches = (value: string, pattern: StrPattern): string =>
  trimEndPattern(trimStartPattern(value, pattern), pattern);

export function stripPrefix(value: string, prefix: StrPattern): Option<string> {
  const length = prefixLength(value, prefix);
  return length === null ? null : some(value.slice(length));
}

export function stripSuffix(value: string, suffix: StrPattern): Option<string> {
  const length = suffixLength(value, suffix);
  return length === null ? null : some(value.slice(0, value.length - length));
}

export function stripCircumfix(
  value: string,
  prefix: StrPattern,
  suffix: StrPattern,
): Option<string> {
  const start = prefixLength(value, prefix);
  const suffixSize = suffixLength(value, suffix);
  return start !== null && suffixSize !== null &&
      start + suffixSize <= value.length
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

export const replace = (value: string, from: StrPattern, to: string): string =>
  splitPattern(value, from).join(to);

export function replacen(
  value: string,
  from: StrPattern,
  to: string,
  count: Integer,
): string {
  if (count <= 0) return value;
  const numericCount = Number(count);
  if (typeof from === "string") {
    if (from === "") {
      const boundaries = ["", ...value, ""];
      return boundaries.map((piece, index) =>
        index < count ? piece + to : piece
      ).join("");
    }
    let remaining = numericCount;
    return value.replaceAll(from, (matched) => remaining-- > 0 ? to : matched);
  }
  let remaining = numericCount;
  let output = "";
  for (const character of value) {
    if (remaining > 0 && matchesCharacter(character, from)) {
      output += to;
      remaining -= 1;
    } else output += character;
  }
  return output;
}

export function toUppercase(value: string): string {
  let output = "";
  for (const character of value) {
    output += mapped(
      TO_UPPERCASE_RUNS,
      TO_UPPERCASE_EXPANSIONS,
      codePoint(character),
    );
  }
  return output;
}

const CAPITAL_SIGMA = 0x3a3;

/**
 * Whether, past the characters the final sigma's rule skips, the next of `characters` from
 * `start` in the direction of `step` is cased. It reads no further than that one.
 */
function casedAfterIgnorable(
  characters: readonly string[],
  start: number,
  step: 1 | -1,
): boolean {
  for (
    let index = start;
    index >= 0 && index < characters.length;
    index += step
  ) {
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

export const toAsciiUppercase = (value: string): string =>
  value.replace(/[a-z]/g, (character) => character.toUpperCase());

export const toAsciiLowercase = (value: string): string =>
  value.replace(/[A-Z]/g, (character) => character.toLowerCase());

export const repeat = (value: string, count: Integer): string =>
  value.repeat(Number(count));

export const eqIgnoreAsciiCase = (left: string, right: string): boolean =>
  left.replace(/[A-Z]/g, (character) => character.toLowerCase()) ===
    right.replace(/[A-Z]/g, (character) => character.toLowerCase());

export function matches(
  value: string,
  pattern: StrPattern,
): UncountedIter<string> {
  if (typeof pattern === "string" && [...pattern].length !== 1) {
    if (pattern === "") {
      return uncounted(new Array([...value].length + 1).fill(""));
    }
    const found: string[] = [];
    let offset = 0;
    while (offset <= value.length) {
      const index = value.indexOf(pattern, offset);
      if (index < 0) break;
      found.push(pattern);
      offset = index + pattern.length;
    }
    return uncounted(found);
  }
  return uncounted(
    ranges(value).filter((entry) => matchesCharacter(entry[1], pattern)).map((
      entry,
    ) => entry[1]),
  );
}

export function matchIndices(
  value: string,
  pattern: StrPattern,
): UncountedIter<[number, string]> {
  if (typeof pattern === "string" && [...pattern].length !== 1) {
    if (pattern === "") {
      const boundaries = ranges(value).map<[number, string]>((
        [index, character],
      ) => [index + textLength(character), ""]);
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
  return uncounted(
    ranges(value).filter((entry) => matchesCharacter(entry[1], pattern)),
  );
}

export function splitOnce(
  value: string,
  pattern: StrPattern,
): Option<[string, string]> {
  const foundOption = findPattern(value, pattern, false);
  if (foundOption === null) return null;
  const found = unwrapSome(foundOption);
  const matchLength = typeof pattern === "string"
    ? textLength(pattern)
    : textLength([...slice(value, found, textLength(value))][0] ?? "");
  return some([
    slice(value, 0, found),
    slice(value, found + matchLength, textLength(value)),
  ]);
}

export function rsplitOnce(
  value: string,
  pattern: StrPattern,
): Option<[string, string]> {
  const foundOption = findPattern(value, pattern, true);
  if (foundOption === null) return null;
  const found = unwrapSome(foundOption);
  const matchLength = typeof pattern === "string"
    ? textLength(pattern)
    : textLength([...slice(value, found, textLength(value))][0] ?? "");
  return some([
    slice(value, 0, found),
    slice(value, found + matchLength, textLength(value)),
  ]);
}

export const concat = (values: readonly string[]): string => values.join("");

export const join = (values: readonly string[], separator: string): string =>
  values.join(separator);

/** The text each of `values` lends through its `Borrow<str>`. */
function borrowedTexts<T>(values: Slice<T>, borrowing: { borrow: (value: T) => string }): string[] {
  const texts: string[] = [];
  for (const value of values) texts.push(borrowing.borrow(value));
  return texts;
}

/** `concat` of what each of `values` lends as text. */
export const concatBorrowed = <T>(
  values: Slice<T>,
  borrowing: { borrow: (value: T) => string },
): string => borrowedTexts(values, borrowing).join("");

/** `join` of what each of `values` lends as text. */
export const joinBorrowed = <T>(
  values: Slice<T>,
  separator: string,
  borrowing: { borrow: (value: T) => string },
): string => borrowedTexts(values, borrowing).join(separator);

export const pushStr = (value: string, suffix: string): string =>
  value + suffix;

export const push = (value: string, character: string): string =>
  value + character;

export * from "./mutation.ts";
