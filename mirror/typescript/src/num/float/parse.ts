import type { Debug, Display } from "../../lang/traits.ts";
import type { Result } from "../../result/result.ts";
import { pad, writeStrFormatter } from "../../fmt/fmt.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../../fmt/builders.ts";
import { decimalSide, roundToF32 } from "./narrow.ts";

/** Why text is no float: there is none, or it is not a float's. */
export type ParseFloatErrorKind = "Empty" | "Invalid";

export class ParseFloatError extends Error {
  readonly kind: ParseFloatErrorKind;
  constructor(kind: ParseFloatErrorKind) {
    super(kind === "Empty" ? "cannot parse float from empty string" : "invalid float literal");
    this.kind = kind;
    this.name = "ParseFloatError";
  }
}

export const DisplayParseFloatError: Display<ParseFloatError> = {
  fmt: (value, formatter) => pad(formatter, value.message),
};

/** The kind's name, as its derived `Debug` writes a fieldless variant. */
const DebugFloatErrorKind: Debug<ParseFloatErrorKind> = {
  fmt: (kind, formatter) => writeStrFormatter(formatter, kind),
};

/** As its derive writes it: a struct of the kind. */
export const DebugParseFloatError: Debug<ParseFloatError> = {
  fmt: (value, formatter) =>
    finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "ParseFloatError"), "kind", value.kind, DebugFloatErrorKind)),
};

/** A NaN with its sign bit set, which `-NaN` reads as. */
const NEGATIVE_NAN = new Float64Array(new BigUint64Array([0xfff8_0000_0000_0000n]).buffer)[0] ?? Number.NaN;

/** `value` read as an `f32` when `single`, or an `f64`, rounded once to it. */
export function parseFloatValue(
  value: string,
  single: boolean,
): Result<number, ParseFloatError> {
  if (value.length === 0) return { ok: false, error: new ParseFloatError("Empty") };
  const lowered = value.replace(/[A-Z]/g, (letter) => letter.toLowerCase());
  if (/^-nan$/.test(lowered)) return { ok: true, value: NEGATIVE_NAN };
  if (/^[+]?nan$/.test(lowered)) return { ok: true, value: Number.NaN };
  if (/^[+]?inf(?:inity)?$/.test(lowered)) return { ok: true, value: Infinity };
  if (/^-inf(?:inity)?$/.test(lowered)) return { ok: true, value: -Infinity };
  if (!/^[+-]?(?:(?:\d+(?:\.\d*)?)|(?:\.\d+))(?:[eE][+-]?\d+)?$/.test(value)) {
    return { ok: false, error: new ParseFloatError("Invalid") };
  }
  const nearest = Number(value);
  return {
    ok: true,
    value: single ? roundToF32(nearest, () => decimalSide(value, nearest)) : nearest,
  };
}
