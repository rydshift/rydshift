// Integers from their text: `from_str` and `from_str_radix`.
import { FORMATTED, panic } from "../../lang/panic.ts";
import type { Result } from "../../result/result.ts";
import { ParseIntError } from "./errors.ts";
import { inRange, represented } from "./representation.ts";
import { fromStrRadixAt } from "./sites.ts";
import type { Integer } from "./spec.ts";
import type { IntegerState } from "./state.ts";

/** The digit `code` stands for in any radix up to 36, or -1. */
function digitOf(code: number): number {
  return code >= 48 && code <= 57
    ? code - 48
    : code >= 97 && code <= 122
    ? code - 87
    : code >= 65 && code <= 90
    ? code - 55
    : -1;
}

/**
 * `parse` of a width up to 32 bits, in a number: what it accumulates before it leaves the range
 * is at most 2^32 * 36 + 35, which a number holds exactly.
 */
function parseNarrow<T extends Integer>(
  spec: IntegerState<T>,
  value: string,
  radix: number,
  start: number,
  negative: boolean,
): Result<T, ParseIntError> {
  let accumulated = 0;
  for (let offset = start; offset < value.length; offset += 1) {
    const digit = digitOf(value.charCodeAt(offset));
    if (digit < 0 || digit >= radix) {
      return { ok: false, error: new ParseIntError("InvalidDigit") };
    }
    accumulated = accumulated * radix + digit;
    // `0 - 0` is zero, where `-0` would be negative zero.
    const signedValue = negative ? 0 - accumulated : accumulated;
    if (signedValue < spec.minimumNumber || signedValue > spec.maximumNumber) {
      return {
        ok: false,
        error: new ParseIntError(negative ? "NegOverflow" : "PosOverflow"),
      };
    }
  }
  return { ok: true, value: spec.convertNumber(negative ? 0 - accumulated : accumulated) };
}

export function parse<T extends Integer>(
  spec: IntegerState<T>,
  value: string,
  radix: number,
): Result<T, ParseIntError> {
  if (!Number.isInteger(radix) || radix < 2 || radix > 36) {
    panic(
      `from_ascii_bytes_radix: radix must lie in the range \`[2, 36]\` - found ${radix}`,
      FORMATTED,
      "report",
      fromStrRadixAt(spec.kind),
    );
  }
  if (value.length === 0) {
    return { ok: false, error: new ParseIntError("Empty") };
  }
  let negative = false;
  let offset = 0;
  const first = value[0];
  if (first === "+") offset = 1;
  else if (first === "-") {
    if (!spec.signed) {
      return { ok: false, error: new ParseIntError("InvalidDigit") };
    }
    negative = true;
    offset = 1;
  }
  if (offset === value.length) {
    return { ok: false, error: new ParseIntError("InvalidDigit") };
  }
  if (spec.bits <= 32 && !spec.useBigInt && !spec.hybrid) {
    return parseNarrow(spec, value, radix, offset, negative);
  }
  let accumulated = 0n;
  for (; offset < value.length; offset += 1) {
    const digit = digitOf(value.charCodeAt(offset));
    if (digit < 0 || digit >= radix) {
      return { ok: false, error: new ParseIntError("InvalidDigit") };
    }
    accumulated = accumulated * BigInt(radix) + BigInt(digit);
    const signedValue = negative ? -accumulated : accumulated;
    if (!inRange(spec, signedValue)) {
      return {
        ok: false,
        error: new ParseIntError(negative ? "NegOverflow" : "PosOverflow"),
      };
    }
  }
  return {
    ok: true,
    value: represented(spec, negative ? -accumulated : accumulated),
  };
}
