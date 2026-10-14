import { describe, expect, it } from "vitest";
import { type FormatSpec, Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import {
  ParseIntError,
  ParseFloatError,
  TryFromIntError,
  Bool,
  Ascii,
  Char,
  Str,
  I32,
  I64,
  I8,
  Isize,
  U32,
  U8,
  Usize,
  F32,
  F64,
  I128,
  I16,
  U128,
  U16,
  U64,
  type FloatNamespace,
  type IntegerNamespace,
} from "../src/index.ts";
import { DebugParseFloatError } from "../src/num/float/parse.ts";
import { DebugParseIntError } from "../src/num/integer/errors.ts";

const baseSpec: FormatSpec = {
  fill: " ",
  align: null,
  sign: null,
  alternate: false,
  zeroPad: false,
  width: null,
  precision: null,
  debugHex: null,
};

function rendered<T>(
  value: T,
  record: { fmt(value: T, formatter: Formatter): void },
  precision: number | null = null,
): string {
  const formatter = new Formatter({ ...baseSpec, precision });
  record.fmt(value, formatter);
  return toStringFormatter(formatter);
}

describe("numeric modules", () => {
  it("have every member their namespace is declared to have", () => {
    const numbers: IntegerNamespace<number>[] = [I8, I16, I32, Isize, U8, U16, U32, Usize];
    const bigints: IntegerNamespace<bigint>[] = [I64, I128, U64, U128];
    const single: FloatNamespace<number> = F32;
    const double: FloatNamespace<bigint> = F64;
    expect(numbers.map((namespace) => namespace.kind)).toEqual(["i8", "i16", "i32", "isize", "u8", "u16", "u32", "usize"]);
    expect(bigints.map((namespace) => namespace.BITS)).toEqual([64, 128, 64, 128]);
    expect([single.MANTISSA_DIGITS, double.MANTISSA_DIGITS]).toEqual([24, 53]);
  });
});

describe("integer namespaces", () => {
  it("performs exact checked, wrapping, saturating and bigint operations", () => {
    expect(I8.wrappingAdd(127, 1)).toBe(-128);
    expect(I8.checkedAdd(127, 1)).toBeNull();
    expect(I8.saturatingAdd(127, 1)).toBe(127);
    expect(I8.overflowingMul(100, 2)).toEqual([-56, true]);
    expect(I64.mul(3_000_000_000n, 3_000_000_000n)).toBe(
      9_000_000_000_000_000_000n,
    );
    expect(U32.mul(65_535, 65_537)).toBe(4_294_967_295);
    expect(Usize.toString(Usize.MAX)).toBe("18446744073709551615");
    expect(Isize.toString(Isize.wrappingAdd(Isize.MAX, 1))).toBe("-9223372036854775808");
    expect(Isize.overflowingAdd(Isize.MAX, 1)).toEqual([Isize.MIN, true]);
    expect(U32.bitAnd(0xffff_0000, 0x0f0f_0f0f)).toBe(0x0f0f_0000);
    expect(U32.not(0)).toBe(0xffff_ffff);
    expect(I8.absDiff(-128, 127)).toBe(255);
    expect(U32.isqrt(4_294_967_295)).toBe(65_535);
    expect(U32.ilog10(4_294_967_295)).toBe(9);
  });

  it("uses every required panic message", () => {
    expect(() => I8.add(127, 1)).toThrow("attempt to add with overflow");
    expect(() => I8.sub(-128, 1)).toThrow("attempt to subtract with overflow");
    expect(() => I8.mul(64, 2)).toThrow("attempt to multiply with overflow");
    expect(() => I8.div(1, 0)).toThrow("attempt to divide by zero");
    expect(() => I8.rem(1, 0)).toThrow(
      "attempt to calculate the remainder with a divisor of zero",
    );
    expect(() => U8.neg(1)).toThrow("attempt to negate with overflow");
    expect(() => I8.shl(1, 8)).toThrow("attempt to shift left with overflow");
    expect(() => I8.shr(1, 8)).toThrow("attempt to shift right with overflow");
    expect(() => I8.div(-128, -1)).toThrow("attempt to divide with overflow");
  });

  it("parses Rust integer grammar and error records", () => {
    expect(I32.fromStr("+42")).toEqual({ ok: true, value: 42 });
    expect(I32.fromStr(" 42").ok).toBe(false);
    const empty = I32.fromStr("");
    const invalid = I32.fromStr("1_0");
    const overflow = I8.fromStr("128");
    if (empty.ok || invalid.ok || overflow.ok) {
      throw new Error("expected parse errors");
    }
    expect(empty.error.message).toBe("cannot parse integer from empty string");
    expect(invalid.error.message).toBe("invalid digit found in string");
    expect(overflow.error.message).toBe(
      "number too large to fit in target type",
    );
    expect(rendered(invalid.error, DebugParseIntError)).toBe(
      "ParseIntError { kind: InvalidDigit }",
    );
    expect(Bool.fromStr("true")).toEqual({ ok: true, value: true });
    expect(Bool.fromStr("TRUE").ok).toBe(false);
  });

  it("divides Euclidean or answers None where the division would panic", () => {
    expect(I8.checkedDivEuclid(-7, 2)).toBe(-4);
    expect(I8.checkedRemEuclid(-7, 2)).toBe(1);
    expect(I8.checkedRemEuclid(-7, -2)).toBe(1);
    expect(I8.checkedDivEuclid(-128, -1)).toBe(null);
    expect(I8.checkedRemEuclid(-128, -1)).toBe(null);
    expect(U8.checkedDivEuclid(7, 0)).toBe(null);
    expect(I128.checkedRemEuclid(-(2n ** 127n), 3n)).toBe(1n);
  });

  it("casts with Rust saturation and fallible range checks", () => {
    expect(I8.cast(Number.NaN, "f64")).toBe(0);
    expect(I8.cast(Infinity, "f64")).toBe(127);
    expect(I8.cast(-Infinity, "f64")).toBe(-128);
    expect(U8.cast(-1, "i32")).toBe(255);
    expect(I8.tryCast(127, "i32")).toEqual({ ok: true, value: 127 });
    const failed = I8.tryCast(128, "i32");
    if (failed.ok) throw new Error("expected conversion failure");
    expect(failed.error.message).toBe("number too large to fit in target type");
    expect(rendered(failed.error, TryFromIntError.Debug)).toBe("TryFromIntError(PosOverflow)");
    const below = U8.tryCast(-1, "i32");
    if (below.ok) throw new Error("expected conversion failure");
    expect(rendered(below.error, TryFromIntError.Display)).toBe("number too small to fit in target type");
    expect(rendered(below.error, TryFromIntError.Debug)).toBe("TryFromIntError(NegOverflow)");
  });
});

describe("float namespaces", () => {
  it("rounds exact binary values half to even", () => {
    expect(rendered(2.675, F64.Display, 2)).toBe("2.67");
    expect(rendered(0.25, F64.Display, 1)).toBe("0.2");
    expect(rendered(2.5, F64.Display, 0)).toBe("2");
    expect(F64.round(-1.5)).toBe(-2);
    expect(F32.sqrt(4)).toBe(2);
  });

  it("parses Rust float grammar and formats special values", () => {
    expect(F64.fromStr(".5")).toEqual({ ok: true, value: 0.5 });
    expect(F64.fromStr("INFINITY")).toEqual({ ok: true, value: Infinity });
    expect(F64.fromStr("0x10").ok).toBe(false);
    const invalid = F64.fromStr(" 1");
    if (invalid.ok) throw new Error("expected parse error");
    expect(rendered(invalid.error, DebugParseFloatError)).toBe(
      "ParseFloatError { kind: Invalid }",
    );
    expect(rendered(Infinity, F64.Display)).toBe("inf");
    expect(rendered(1, F64.Debug)).toBe("1.0");
    expect(rendered(1e21, F64.Display)).toBe("1000000000000000000000");
    expect(rendered(-0, F64.Debug)).toBe("-0.0");
    expect(rendered(-0, F64.LowerExp)).toBe("-0e0");
    expect(rendered(-0, F64.UpperExp, 2)).toBe("-0.00E0");
    expect(rendered(-0, F32.LowerExp)).toBe("-0e0");
    expect(rendered(1e16, F64.Debug)).toBe("1e16");
    expect(rendered(1e-5, F64.Debug)).toBe("1e-5");
  });

  it("implements ties-even rounding, IEEE bit conversions, and NaN-propagating extrema", () => {
    expect(F64.roundTiesEven(2.5)).toBe(2);
    expect(F64.roundTiesEven(3.5)).toBe(4);
    expect(F32.toBits(-0)).toBe(0x8000_0000);
    expect(Object.is(F32.fromBits(0x8000_0000), -0)).toBe(true);
    expect(F64.toBits(1)).toBe(0x3ff0_0000_0000_0000n);
    expect(Number.isNaN(F64.minimum(Number.NaN, 1))).toBe(true);
  });
});

describe("values arriving from outside generated code", () => {
  it("accepts values of the type and rejects everything else with a TypeError", () => {
    expect(I32.expect(-2147483648)).toBeUndefined();
    expect(Usize.expect(Usize.MAX)).toBeUndefined();
    expect(I64.expect(5n)).toBeUndefined();
    expect(() => I32.expect(2.5)).toThrow(TypeError);
    expect(() => I32.expect(2.5)).toThrow("expected a value of type i32, found 2.5");
    expect(() => I32.expect("3")).toThrow('expected a value of type i32, found "3"');
    expect(() => I32.expect(2147483648)).toThrow("expected a value of type i32, found 2147483648");
    expect(() => U8.expect(-1)).toThrow("expected a value of type u8, found -1");
    expect(() => I64.expect(5)).toThrow("expected a value of type i64, found 5");
    expect(() => I64.expect(1n << 63n)).toThrow("expected a value of type i64, found 9223372036854775808n");
    expect(() => I32.expect(null)).toThrow("expected a value of type i32, found null");
  });

  it("checks floats, bools, chars and strings", () => {
    expect(F32.expect(0.5)).toBeUndefined();
    expect(F32.expect(Number.NaN)).toBeUndefined();
    expect(() => F32.expect(0.1)).toThrow("expected a value of type f32, found 0.1");
    expect(F64.expect(0.1)).toBeUndefined();
    expect(() => F64.expect("1")).toThrow('expected a value of type f64, found "1"');
    expect(Bool.expect(false)).toBeUndefined();
    expect(() => Bool.expect(0)).toThrow("expected a value of type bool, found 0");
    expect(Char.expect("a")).toBeUndefined();
    expect(Char.expect("\u{1f600}")).toBeUndefined();
    expect(() => Char.expect("ab")).toThrow('expected a value of type char, found "ab"');
    expect(() => Char.expect("")).toThrow('expected a value of type char, found ""');
    expect(() => Char.expect("\ud800")).toThrow(TypeError);
    expect(Str.expect("")).toBeUndefined();
    expect(() => Str.expect(7)).toThrow("expected a value of type str, found 7");
  });

  it("names a bad operand instead of calling it overflow", () => {
    expect(() => I32.add(Number.NaN, 5)).toThrow("expected a value of type i32, found NaN");
    expect(() => I32.sub(1, 0.5)).toThrow("expected a value of type i32, found 0.5");
    expect(() => I32.mul(Infinity, 2)).toThrow("expected a value of type i32, found Infinity");
    expect(() => I32.mul(2.5, 4)).toThrow("expected a value of type i32, found 2.5");
    expect(() => I32.add(2147483647, 1)).toThrow("attempt to add with overflow");
    expect(() => I32.mul(65536, 65536)).toThrow("attempt to multiply with overflow");
  });
});

describe("u8 ASCII methods", () => {
  it("classifies and converts bytes like std", () => {
    const byte = (character: string): number => character.charCodeAt(0);
    expect(Ascii.isAsciiAlphabetic(byte("g"))).toBe(true);
    expect(Ascii.isAsciiAlphabetic(byte("["))).toBe(false);
    expect(Ascii.isAsciiHexdigit(byte("F"))).toBe(true);
    expect(Ascii.isAsciiHexdigit(byte("G"))).toBe(false);
    expect(Ascii.isAsciiPunctuation(byte("~"))).toBe(true);
    expect(Ascii.isAsciiPunctuation(byte(" "))).toBe(false);
    expect(Ascii.isAsciiWhitespace(0x0b)).toBe(false);
    expect(Ascii.isAsciiWhitespace(0x0c)).toBe(true);
    expect(Ascii.isAsciiControl(0x7f)).toBe(true);
    expect(Ascii.isAscii(0x80)).toBe(false);
    expect(Ascii.toAsciiUppercase(byte("q"))).toBe(byte("Q"));
    expect(Ascii.toAsciiUppercase(0xe9)).toBe(0xe9);
    expect(Ascii.toAsciiLowercase(byte("Q"))).toBe(byte("q"));
    expect(Ascii.eqIgnoreAsciiCase(byte("a"), byte("A"))).toBe(true);
    expect(Ascii.eqIgnoreAsciiCase(byte("@"), byte("`"))).toBe(false);
  });
});

describe("operator records", () => {
  it("names each method as Rust names it", () => {
    expect(U8.BitAnd.bitand(0b1100, 0b1010)).toBe(0b1000);
    expect(U8.BitOr.bitor(0b1100, 0b1010)).toBe(0b1110);
    expect(U8.BitXor.bitxor(0b1100, 0b1010)).toBe(0b0110);
    expect(I64.BitAnd.bitand(12n, 10n)).toBe(8n);
    expect(Usize.BitXor.bitxor(12, 10)).toBe(6);
  });
  it("has the logical operators of bool", () => {
    expect(Bool.Not.not(true)).toBe(false);
    expect(Bool.BitAnd.bitand(true, false)).toBe(false);
    expect(Bool.BitOr.bitor(true, false)).toBe(true);
    expect(Bool.BitXor.bitxor(true, true)).toBe(false);
  });
});
