import type { UncountedIter } from "../iter/iter.ts";
import { uncounted } from "../iter/sources.ts";
import type { Integer } from "../num/integer/spec.ts";
import { utf16IndexFromByte } from "./utf8.ts";
import {
  matchesCharacter,
  ranges,
  splitPattern,
  type StrPattern,
} from "./str.ts";

export function splitN(
  value: string,
  count: Integer,
  pattern: StrPattern,
): UncountedIter<string> {
  if (count === 0) return uncounted<string>([]);
  const numericCount = Number(count);
  if (typeof pattern === "string") {
    if (pattern === "") {
      const pieces = ["", ...value];
      return uncounted(
        pieces.length <= count ? [...pieces, ""] : [
          ...pieces.slice(0, numericCount - 1),
          pieces.slice(numericCount - 1).join(""),
        ],
      );
    }
    const pieces: string[] = [];
    let offset = 0;
    while (pieces.length < numericCount - 1) {
      const index = value.indexOf(pattern, offset);
      if (index < 0) break;
      pieces.push(value.slice(offset, index));
      offset = index + pattern.length;
    }
    pieces.push(value.slice(offset));
    return uncounted(pieces);
  }
  const pieces: string[] = [];
  let current = "";
  for (const character of value) {
    if (
      pieces.length < numericCount - 1 && matchesCharacter(character, pattern)
    ) {
      pieces.push(current);
      current = "";
    } else current += character;
  }
  pieces.push(current);
  return uncounted(pieces);
}

export function rsplitN(
  value: string,
  count: Integer,
  pattern: StrPattern,
): UncountedIter<string> {
  if (count === 0) return uncounted<string>([]);
  const numericCount = Number(count);
  if (typeof pattern !== "string") {
    const output: string[] = [];
    let end = value.length;
    const entries = ranges(value);
    for (
      let position = entries.length - 1;
      position >= 0 && output.length < numericCount - 1;
      position -= 1
    ) {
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
    const tail = pieces.splice(pieces.length - numericCount + 1);
    return uncounted([...tail.reverse(), pieces.join("")]);
  }
  const output: string[] = [];
  let end = value.length;
  while (output.length < numericCount - 1 && end >= pattern.length) {
    const index = value.lastIndexOf(pattern, end - pattern.length);
    if (index < 0) break;
    output.push(value.slice(index + pattern.length, end));
    end = index;
  }
  output.push(value.slice(0, end));
  return uncounted(output);
}
