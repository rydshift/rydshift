import type { Debug, Display, FromStr } from "../lang/traits.ts";
import type { Result } from "../result/index.ts";
import { pad, writeStrFormatter } from "../fmt/fmt.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import { DebugUnit } from "../lang/unit.ts";

export class ParseCharError extends Error {
  readonly kind: "EmptyString" | "TooManyChars";
  constructor(kind: "EmptyString" | "TooManyChars") {
    super(
      kind === "EmptyString"
        ? "cannot parse char from empty string"
        : "too many characters in string",
    );
    this.kind = kind;
    this.name = "ParseCharError";
  }
}

export const DisplayParseCharError: Display<ParseCharError> = {
  fmt: (value, formatter) => pad(formatter, value.message),
};

/** The kind's name, as its derived `Debug` writes a fieldless variant. */
const DebugCharErrorKind: Debug<"EmptyString" | "TooManyChars"> = {
  fmt: (kind, formatter) => writeStrFormatter(formatter, kind),
};

/** As its derive writes it: a struct of the kind. */
export const DebugParseCharError: Debug<ParseCharError> = {
  fmt: (value, formatter) =>
    finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "ParseCharError"), "kind", value.kind, DebugCharErrorKind)),
};

export class CharTryFromError extends Error {
  constructor() {
    super("converted integer out of range for `char`");
    this.name = "CharTryFromError";
  }
}

export class TryFromCharError extends Error {
  constructor() {
    super("unicode code point out of range");
    this.name = "TryFromCharError";
  }
}

export const DisplayTryFromCharError: Display<TryFromCharError> = {
  fmt: (_value, formatter) => pad(formatter, "unicode code point out of range"),
};

/** As its derive writes it: a tuple struct of a unit. */
export const DebugTryFromCharError: Debug<TryFromCharError> = {
  fmt: (_value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "TryFromCharError"), undefined, DebugUnit)),
};

export const DisplayCharTryFromError: Display<CharTryFromError> = {
  fmt: (_value, formatter) => pad(formatter, "converted integer out of range for `char`"),
};

/** As its derive writes it: a tuple struct of a unit. */
export const DebugCharTryFromError: Debug<CharTryFromError> = {
  fmt: (_value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "CharTryFromError"), undefined, DebugUnit)),
};

export class TryFromCharError extends Error {
  constructor() {
    super("unicode code point out of range");
    this.name = "TryFromCharError";
  }
}

export const DisplayTryFromCharError: Display<TryFromCharError> = {
  fmt: (_value, formatter) => pad(formatter, "unicode code point out of range"),
};

export const DebugTryFromCharError: Debug<TryFromCharError> = {
  fmt: (_value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "TryFromCharError"), undefined, DebugUnit)),
};

/** `str::parse::<char>`: the one character `value` is. */
export function fromStr(value: string): Result<string, ParseCharError> {
  const characters = Array.from(value);
  const character = characters[0];
  if (character === undefined) {
    return { ok: false, error: new ParseCharError("EmptyString") };
  }
  if (characters.length !== 1) {
    return { ok: false, error: new ParseCharError("TooManyChars") };
  }
  return { ok: true, value: character };
}

/** `char::from(u8)`. */
export function fromU8(value: number): string {
  return String.fromCodePoint(value);
}

/** `char::try_from(u32)`. */
export function tryFromU32(value: number): Result<string, CharTryFromError> {
  if (
    Number.isInteger(value) && value >= 0 && value <= 0x10ffff &&
    !(value >= 0xd800 && value <= 0xdfff)
  ) return { ok: true, value: String.fromCodePoint(value) };
  return { ok: false, error: new CharTryFromError() };
}

export function tryIntoInteger<T>(converted: Result<T, unknown>): Result<T, TryFromCharError> {
  if (converted.ok) return converted;
  return { ok: false, error: new TryFromCharError() };
}

function tryIntoAtMost(value: string, maximum: number): Result<number, TryFromCharError> {
  const scalar = value.codePointAt(0);
  if (scalar !== undefined && scalar <= maximum) return { ok: true, value: scalar };
  return { ok: false, error: new TryFromCharError() };
}

export function tryIntoU8(value: string): Result<number, TryFromCharError> {
  return tryIntoAtMost(value, 0xff);
}

export function tryIntoU16(value: string): Result<number, TryFromCharError> {
  return tryIntoAtMost(value, 0xffff);
}

export function tryIntoUsize(value: string): Result<number, TryFromCharError> {
  return tryIntoAtMost(value, Number.MAX_SAFE_INTEGER);
}

export const FromStrChar: FromStr<string, ParseCharError> = { fromStr };
