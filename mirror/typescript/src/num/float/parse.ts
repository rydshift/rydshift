import type { Debug, Display } from "../../lang/traits.ts";
import type { Result } from "../../result/index.ts";
import { writeStrFormatter } from "../../fmt/fmt.ts";
import { decimalSide, roundToF32 } from "./narrow.ts";

export class ParseFloatError extends Error {
  readonly kind = "Invalid";
  constructor() {
    super("invalid float literal");
    this.name = "ParseFloatError";
  }
}

export const DisplayParseFloatError: Display<ParseFloatError> = {
  fmt: (value, formatter) => writeStrFormatter(formatter, value.message),
};

export const DebugParseFloatError: Debug<ParseFloatError> = {
  fmt: (_value, formatter) =>
    writeStrFormatter(formatter, "ParseFloatError { kind: Invalid }"),
};

/** `value` read as an `f32` when `single`, or an `f64`, rounded once to it. */
export function parseFloatValue(
  value: string,
  single: boolean,
): Result<number, ParseFloatError> {
  if (value.trim() !== value || value.length === 0) {
    return { ok: false, error: new ParseFloatError() };
  }
  const lowered = value.toLowerCase();
  if (/^[+-]?nan$/.test(lowered)) return { ok: true, value: Number.NaN };
  if (/^[+]?inf(?:inity)?$/.test(lowered)) return { ok: true, value: Infinity };
  if (/^-inf(?:inity)?$/.test(lowered)) return { ok: true, value: -Infinity };
  if (!/^[+-]?(?:(?:\d+(?:\.\d*)?)|(?:\.\d+))(?:[eE][+-]?\d+)?$/.test(value)) {
    return { ok: false, error: new ParseFloatError() };
  }
  const nearest = Number(value);
  return {
    ok: true,
    value: single ? roundToF32(nearest, () => decimalSide(value, nearest)) : nearest,
  };
}
