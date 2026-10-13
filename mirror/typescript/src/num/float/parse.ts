import type { Debug, Display } from "../../lang/traits.ts";
import type { Result } from "../../result/index.ts";
import { writeStrFormatter } from "../../fmt/fmt.ts";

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

export function parseFloatValue(
  value: string,
  round: (value: number) => number,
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
  return { ok: true, value: round(Number(value)) };
}
