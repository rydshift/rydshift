import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import { STR_SPLIT_AT } from "../lang/std-locations.ts";
import type { Option } from "../option/index.ts";
import { some } from "../option/option.ts";
import { Iter } from "../iter/iter.ts";
import type { RangeBounds } from "../ops/range.ts";
import { chars } from "./iterators.ts";
import { consume } from "../iter/consume.ts";
import { sliceRange as checkedSliceRange } from "../slice/range.ts";
import type { Integer } from "../num/integer/spec.ts";
import { textLength, utf16IndexFromByte } from "./utf8.ts";
import {
  boundaryOrAssert,
  boundaryOrPanic,
  get,
  isCharBoundary,
  slice,
} from "./str.ts";

export function insert(
  value: string,
  byteIndex: Integer,
  character: string,
  at?: Location,
): string {
  const index = boundaryOrAssert(value, byteIndex, "idx", at);
  return value.slice(0, index) + character + value.slice(index);
}

export function insertStr(
  value: string,
  byteIndex: Integer,
  inserted: string,
  at?: Location,
): string {
  const index = boundaryOrAssert(value, byteIndex, "idx", at);
  return value.slice(0, index) + inserted + value.slice(index);
}

export function remove(
  value: string,
  byteIndex: Integer,
  at?: Location,
): [string, string] {
  const index = boundaryOrPanic(value, byteIndex, undefined, at);
  const character = [...value.slice(index)][0];
  if (character === undefined) {
    panic(
      "cannot remove a char from the end of a string",
      LITERAL,
      "report",
      at,
    );
  }
  return [
    value.slice(0, index) + value.slice(index + character.length),
    character,
  ];
}

export function pop(value: string): [string, Option<string>] {
  const characters = [...value];
  const character = characters.pop();
  return character === undefined
    ? [value, null]
    : [characters.join(""), some(character)];
}

export function truncate(
  value: string,
  byteLength: Integer,
  at?: Location,
): string {
  if (byteLength >= textLength(value)) return value;
  return value.slice(0, boundaryOrAssert(value, byteLength, "new_len", at));
}

export const clear = (_value: string): string => "";

export function retain(
  value: string,
  predicate: (character: string) => boolean,
): string {
  return [...value].filter(predicate).join("");
}

export function drain(
  value: string,
  start: number,
  end: number,
): [string, string] {
  const drained = slice(value, start, end);
  return [
    slice(value, 0, start) + slice(value, end, textLength(value)),
    drained,
  ];
}

/** `String::drain`: the range checked by `slice::range`, then each end asserted to be a char boundary. */
export function drainRange(
  value: string,
  range: RangeBounds<Integer>,
  at?: Location,
): [string, string] {
  const [start, end] = checkedSliceRange(range, textLength(value), at);
  if (!isCharBoundary(value, start)) {
    panic(
      "assertion failed: self.is_char_boundary(start)",
      LITERAL,
      "report",
      at,
    );
  }
  if (!isCharBoundary(value, end)) {
    panic(
      "assertion failed: self.is_char_boundary(end)",
      LITERAL,
      "report",
      at,
    );
  }
  return drain(value, start, end);
}

export function drainIterRange(
  value: string,
  range: RangeBounds<Integer>,
  at?: Location,
): [string, Iter<string>] {
  const [remaining, drained] = drainRange(value, range, at);
  return [remaining, chars(drained)];
}

export function splitOff(
  value: string,
  byteIndex: Integer,
  at?: Location,
): [string, string] {
  const utf16Index = boundaryOrAssert(value, byteIndex, "at", at);
  return [value.slice(0, utf16Index), value.slice(utf16Index)];
}

export function floorCharBoundary(value: string, byteIndex: Integer): number {
  let boundary = byteIndex > textLength(value)
    ? textLength(value)
    : Number(byteIndex);
  while (boundary > 0 && utf16IndexFromByte(value, boundary) === null) {
    boundary -= 1;
  }
  return boundary;
}

export function ceilCharBoundary(value: string, byteIndex: Integer): number {
  const length = textLength(value);
  let boundary = byteIndex > length ? length : Number(byteIndex);
  while (boundary < length && utf16IndexFromByte(value, boundary) === null) {
    boundary += 1;
  }
  return boundary;
}

export function splitAt(value: string, byteIndex: Integer): [string, string] {
  const at = stdAt(STR_SPLIT_AT);
  return [
    slice(value, 0, byteIndex, at),
    slice(value, byteIndex, textLength(value), at),
  ];
}

export function splitAtChecked(
  value: string,
  byteIndex: Integer,
): Option<[string, string]> {
  return get(value, 0, byteIndex) === null ? null : some([
    slice(value, 0, byteIndex),
    slice(value, byteIndex, textLength(value)),
  ]);
}

export function extend(value: string, values: Iterable<string>): string {
  let result = value;
  consume(values, (item) => {
    result += item;
  });
  return result;
}
