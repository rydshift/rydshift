import type { Debug, Display } from "../../lang/traits.ts";
import type { Result } from "../../result/index.ts";
import { writeStrFormatter } from "../../fmt/fmt.ts";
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
  fmt: (value, formatter) => writeStrFormatter(formatter, value.message),
};

export const DebugParseFloatError: Debug<ParseFloatError> = {
  fmt: (value, formatter) =>
    writeStrFormatter(formatter, `ParseFloatError { kind: ${value.kind} }`),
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
