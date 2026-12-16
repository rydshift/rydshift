import type { Debug, Display, FromStr, Hash } from "../../lang/traits.ts";
import { writeIsize } from "../../hash/hash.ts";
import type { Integer } from "./spec.ts";
import type { Result } from "../../result/result.ts";
import { pad, writeStrFormatter } from "../../fmt/fmt.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../../fmt/builders.ts";

export type ParseIntErrorKind =
  | "Empty"
  | "InvalidDigit"
  | "PosOverflow"
  | "NegOverflow"
  | "Zero";

export class ParseIntError extends Error {
  readonly kind: ParseIntErrorKind;
  constructor(kind: ParseIntErrorKind) {
    const messages: Record<ParseIntErrorKind, string> = {
      Empty: "cannot parse integer from empty string",
      InvalidDigit: "invalid digit found in string",
      PosOverflow: "number too large to fit in target type",
      NegOverflow: "number too small to fit in target type",
      Zero: "number would be zero for non-zero type",
    };
    super(messages[kind]);
    this.kind = kind;
    this.name = "ParseIntError";
  }
}

export const DisplayParseIntError: Display<ParseIntError> = {
  fmt: (value, formatter) => pad(formatter, value.message),
};

/** The kind's name, as its derived `Debug` writes a fieldless variant. */
const DebugIntErrorKind: Debug<ParseIntErrorKind> = {
  fmt: (kind, formatter) => writeStrFormatter(formatter, kind),
};

/** `ParseIntError::kind`: why the text was no integer, by the variant's name. */
export function kindOf(error: ParseIntError): ParseIntErrorKind {
  return error.kind;
}

/** The variants of `IntErrorKind` in the order Rust declares them. */
const INT_ERROR_KINDS: readonly string[] = ["Empty", "InvalidDigit", "PosOverflow", "NegOverflow", "Zero", "NotAPowerOfTwo"];

/** `IntErrorKind`'s derived `Hash`, which writes its discriminant as an `isize`. */
export const HashIntErrorKind = {
  hash: (kind: string, state) => writeIsize(state, INT_ERROR_KINDS.indexOf(kind)),
  primitiveKey: true,
} satisfies Hash<string> & { primitiveKey: true };

export const DebugParseIntError: Debug<ParseIntError> = {
  fmt: (value, formatter) =>
    finishDebugStruct(
      fieldDebugStruct(debugStruct(formatter, "ParseIntError"), "kind", value.kind, DebugIntErrorKind),
    ),
};

/**
 * What a `NonZero`'s parse gives of what its integer's parse gave: a zero reported as `Zero`,
 * after any error the integer's own parse reports first.
 */
export function zeroRefused<T extends Integer>(parsed: Result<T, ParseIntError>): Result<T, ParseIntError> {
  if (parsed.ok && (parsed.value === 0 || parsed.value === 0n)) {
    return { ok: false, error: new ParseIntError("Zero") };
  }
  return parsed;
}

/** The `FromStr` of a `NonZero` of the integer whose record is `integer`. */
export function refusingZero<T extends Integer>(integer: FromStr<T, ParseIntError>): FromStr<T, ParseIntError> {
  return { fromStr: (value) => zeroRefused(integer.fromStr(value)) };
}

/** Which side of the target type's range a value that did not fit was on, or that it was the zero a `NonZero` cannot hold. */
export type TryFromIntErrorKind = "PosOverflow" | "NegOverflow" | "Zero";

export class TryFromIntError extends Error {
  readonly kind: TryFromIntErrorKind;
  constructor(kind: TryFromIntErrorKind) {
    const messages: Record<TryFromIntErrorKind, string> = {
      PosOverflow: "number too large to fit in target type",
      NegOverflow: "number too small to fit in target type",
      Zero: "number would be zero for non-zero type",
    };
    super(messages[kind]);
    this.kind = kind;
    this.name = "TryFromIntError";
  }
}

/** What `TryFrom` of an integer gives where it is the zero a `NonZero` cannot hold. */
export function zeroTryFromIntError(): TryFromIntError {
  return new TryFromIntError("Zero");
}

export const DisplayTryFromIntError: Display<TryFromIntError> = {
  fmt: (value, formatter) => pad(formatter, value.message),
};

/** As its derive writes it: a tuple struct of the kind. */
export const DebugTryFromIntError: Debug<TryFromIntError> = {
  fmt: (value, formatter) =>
    finishDebugTuple(fieldDebugTuple<ParseIntErrorKind>(debugTuple(formatter, "TryFromIntError"), value.kind, DebugIntErrorKind)),
};
