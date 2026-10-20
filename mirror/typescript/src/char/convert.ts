import type { Debug, Display, FromStr } from "../lang/traits.ts";
import type { Result } from "../result/index.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";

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
  fmt: (value, formatter) => writeStrFormatter(formatter, value.message),
};

export const DebugParseCharError: Debug<ParseCharError> = {
  fmt: (value, formatter) => writeStrFormatter(formatter, `ParseCharError { kind: ${value.kind} }`),
};

export class CharTryFromError extends Error {
  constructor() {
    super("converted integer out of range for `char`");
    this.name = "CharTryFromError";
  }
}

export const DisplayCharTryFromError: Display<CharTryFromError> = {
  fmt: (_value, formatter) => writeStrFormatter(formatter, "converted integer out of range for `char`"),
};

export const DebugCharTryFromError: Debug<CharTryFromError> = {
  fmt: (_value, formatter) => writeStrFormatter(formatter, "CharTryFromError(())"),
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

export const FromStrChar: FromStr<string, ParseCharError> = { fromStr };
