import { describe, expect, it } from "vitest";
import { type FormatSpec, Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { TryFromIntError } from "../src/index.ts";

const unpadded: FormatSpec = {
  fill: " ",
  align: null,
  sign: null,
  alternate: false,
  zeroPad: false,
  width: null,
  precision: null,
  debugHex: null,
};

/** `value` written by `record` with `spec`. */
function writtenZero<T>(
  value: T,
  record: { fmt(value: T, formatter: Formatter): void },
  spec: FormatSpec = unpadded,
): string {
  const formatter = new Formatter(spec);
  record.fmt(value, formatter);
  return toStringFormatter(formatter);
}

describe("the TryFrom of an integer into a NonZero", () => {
  it("reports a zero as Rust's TryFromIntError(Zero)", () => {
    const zero = TryFromIntError.zero();
    expect(zero.kind).toBe("Zero");
    expect(writtenZero(zero, TryFromIntError.Debug)).toBe("TryFromIntError(Zero)");
    expect(writtenZero(zero, TryFromIntError.Display)).toBe("number would be zero for non-zero type");
  });

  it("pads its message as a str's Display pads", () => {
    expect(writtenZero(TryFromIntError.zero(), TryFromIntError.Display, { ...unpadded, align: "right", width: 40 }))
      .toBe("  number would be zero for non-zero type");
  });
});
