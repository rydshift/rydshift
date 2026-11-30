// `char::escape_default` and `char::escape_unicode`, and text's escapes made of each `char`'s:
// what each writes, which its `Display` writes of what it has left, and its `Debug`, as Rust's.
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import { failed, type FmtResult, type Formatter, OK_UNIT, writeChar, writeStrFormatter } from "../fmt/fmt.ts";
import { flatMap } from "../iter/adapters.ts";
import { chars as debugChars, flatMap as flatMapDebug } from "../iter/debug.ts";
import { ArrayIter, type FlatMapIter, type Iter, TextIter } from "../iter/iter.ts";
import { of } from "../iter/sources.ts";
import type { Debug, Display } from "../lang/traits.ts";
import { DebugEscapeDebug } from "./char.ts";
import { chars, cloneTextEscape } from "../str/iterators.ts";

/** A `char`'s Unicode escape: `\u{` and its code point in lowercase hex, then `}`. */
export function unicodeEscape(character: string): string {
  return `\\u{${(character.codePointAt(0) ?? 0).toString(16)}}`;
}

/** What `char::escape_default` writes: a backslash before a tab, a return, a newline, a backslash
 * or a quote, printable ASCII as it is, and any other `char` as its Unicode escape. */
export function defaultEscape(character: string): string {
  switch (character) {
    case "\t":
      return "\\t";
    case "\r":
      return "\\r";
    case "\n":
      return "\\n";
    case "\\":
    case "'":
    case "\"":
      return `\\${character}`;
  }
  const value = character.codePointAt(0) ?? 0;
  return value >= 0x20 && value <= 0x7e ? character : unicodeEscape(character);
}

export function escapeDefault(character: string): ArrayIter<string> {
  return of([...defaultEscape(character)]);
}

export function escapeUnicode(character: string): ArrayIter<string> {
  return of([...unicodeEscape(character)]);
}

/** What an escape of a `char` has left. */
function left(escape: ArrayIter<string>): string {
  return escape.values.slice(escape.front, escape.back).map((entry) => entry.value).join("");
}

/** `char::EscapeDefault`'s and `char::EscapeUnicode`'s `Display`: what it has left, unpadded. */
export const DisplayCharEscape = {
  fmt: (escape: ArrayIter<string>, formatter: Formatter): FmtResult => writeStrFormatter(formatter, left(escape)),
} satisfies Display<ArrayIter<string>>;

/** `name(EscapeIterInner('..'))`: what the escape has left, quoted. */
function debugCharEscape(name: string): Debug<ArrayIter<string>> {
  const quoted: Debug<ArrayIter<string>> = { fmt: (escape, formatter) => writeStrFormatter(formatter, `'${left(escape)}'`) };
  const inner: Debug<ArrayIter<string>> = {
    fmt: (escape, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "EscapeIterInner"), escape, quoted)),
  };
  return { fmt: (escape, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, name), escape, inner)) };
}

export const DebugCharEscapeDefault: Debug<ArrayIter<string>> = debugCharEscape("EscapeDefault");

export const DebugCharEscapeUnicode: Debug<ArrayIter<string>> = debugCharEscape("EscapeUnicode");

/** An escape of text: each of its characters' escapes in turn. */
export type TextEscape = FlatMapIter<string, Iterable<string>, string>;

export function escapeDefaultText(value: string): TextEscape {
  return flatMap<string, Iterable<string>, string>(chars(value), escapeDefault, "keeps");
}

export function escapeUnicodeText(value: string): TextEscape {
  return flatMap<string, Iterable<string>, string>(chars(value), escapeUnicode, "keeps");
}

/** `str::EscapeDebug`'s, `str::EscapeDefault`'s and `str::EscapeUnicode`'s `Display`, as Rust's:
 * each character a clone of it has left, unpadded. */
export const DisplayTextEscape: Display<TextEscape> = {
  fmt: (escape, formatter) => {
    const remaining = cloneTextEscape().clone(escape);
    for (let character = remaining.next(); character !== null; character = remaining.next()) {
      const written = writeChar(formatter, character);
      if (failed(written)) return written;
    }
    return OK_UNIT;
  },
};

/** `name { inner: FlatMap { .. } }`, of the characters it has left and the escape `inner` writes
 * part way through. */
function debugTextEscape(name: string, inner: Debug<ArrayIter<string>>): Debug<TextEscape> {
  const characters: Debug<Iter<string>> = {
    fmt: (source, written) => {
      if (source instanceof TextIter) return debugChars.fmt(source, written);
      throw new Error("rydshift: the `Debug` of a text's escape that steps no characters");
    },
  };
  const escaped: Debug<Iter<string>> = {
    fmt: (escape, written) => {
      if (escape instanceof ArrayIter) return inner.fmt(escape, written);
      throw new Error("rydshift: the `Debug` of a text's escape part way through no `char`'s");
    },
  };
  return {
    fmt: (escape, formatter) =>
      finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), "inner", escape, flatMapDebug(characters, escaped))),
  };
}

export const DebugTextEscapeDefault: Debug<TextEscape> = debugTextEscape("EscapeDefault", DebugCharEscapeDefault);

export const DebugTextEscapeUnicode: Debug<TextEscape> = debugTextEscape("EscapeUnicode", DebugCharEscapeUnicode);

export const DebugStrEscapeDebug: Debug<TextEscape> = debugTextEscape("EscapeDebug", DebugEscapeDebug);
