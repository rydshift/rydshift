import type { Formatter } from "../../fmt/fmt.ts";
import {
  type Hasher,
  littleEndian,
  writeI128 as writeI128Hasher,
  writeI16 as writeI16Hasher,
  writeI32 as writeI32Hasher,
  writeI64 as writeI64Hasher,
  writeI8 as writeI8Hasher,
  writeIsize as writeIsizeHasher,
  writeU128 as writeU128Hasher,
  writeU16 as writeU16Hasher,
  writeU32 as writeU32Hasher,
  writeU64 as writeU64Hasher,
  writeU8 as writeU8Hasher,
  writeUsize as writeUsizeHasher,
} from "../../hash/hash.ts";
import type {
  Binary,
  Display,
  LowerHex,
  Octal,
  Ord,
  PartialEq,
  UpperHex,
} from "../../lang/traits.ts";
import { RustString } from "../../string/rust-string.ts";
import { textLength } from "../../str/utf8.ts";
import type { Integer } from "./spec.ts";
import type { IntegerState } from "./state.ts";
import { bigintValue, ordering, writeBase } from "./representation.ts";

export function hashValue<T extends Integer>(
  spec: IntegerState<T>,
  value: T,
  state: Hasher,
): undefined {
  const raw = bigintValue(spec, value);
  switch (spec.kind) {
    case "i8":
      writeI8Hasher(state, Number(raw));
      break;
    case "i16":
      writeI16Hasher(state, Number(raw));
      break;
    case "i32":
      writeI32Hasher(state, Number(raw));
      break;
    case "i64":
      writeI64Hasher(state, raw);
      break;
    case "i128":
      writeI128Hasher(state, raw);
      break;
    case "isize":
      writeIsizeHasher(
        state,
        spec.hybrid || spec.useBigInt ? raw : Number(raw),
      );
      break;
    case "u8":
      writeU8Hasher(state, Number(raw));
      break;
    case "u16":
      writeU16Hasher(state, Number(raw));
      break;
    case "u32":
      writeU32Hasher(state, Number(raw));
      break;
    case "u64":
      writeU64Hasher(state, raw);
      break;
    case "u128":
      writeU128Hasher(state, raw);
      break;
    case "usize":
      writeUsizeHasher(
        state,
        spec.hybrid || spec.useBigInt ? raw : Number(raw),
      );
      break;
  }
  return undefined;
}

export function partialEq<T extends Integer>(
  spec: IntegerState<T>,
): PartialEq<T> {
  return {
    eq: (left, right) => bigintValue(spec, left) === bigintValue(spec, right),
  };
}

export function ord<T extends Integer>(spec: IntegerState<T>): Ord<T> {
  return {
    cmp: (left, right) =>
      ordering(bigintValue(spec, left), bigintValue(spec, right)),
  };
}

export function display<T extends Integer>(spec: IntegerState<T>): Display<T> {
  return {
    fmt: (value, formatter) => writeBase(spec, value, formatter, 10, false, ""),
    specToString: (value) => {
      const raw = bigintValue(spec, value);
      const text = raw.toString();
      const length = textLength(text);
      const maximumDigits = spec.maximum.toString().length;
      const capacity = spec.signed
        ? maximumDigits + (raw < 0n ? 1 : 0)
        : length;
      return new RustString(text, length, capacity);
    },
  };
}

export function lowerHex<T extends Integer>(
  spec: IntegerState<T>,
): LowerHex<T> {
  return {
    fmt: (value, formatter) =>
      writeBase(spec, value, formatter, 16, false, "0x"),
  };
}

export function upperHex<T extends Integer>(
  spec: IntegerState<T>,
): UpperHex<T> {
  return {
    fmt: (value, formatter) =>
      writeBase(spec, value, formatter, 16, true, "0x"),
  };
}

export function octal<T extends Integer>(spec: IntegerState<T>): Octal<T> {
  return {
    fmt: (value, formatter) =>
      writeBase(spec, value, formatter, 8, false, "0o"),
  };
}

export function binary<T extends Integer>(spec: IntegerState<T>): Binary<T> {
  return {
    fmt: (value, formatter) =>
      writeBase(spec, value, formatter, 2, false, "0b"),
  };
}

/** An integer hashes a slice of them as one write of all their bytes, as Rust's does. */
export function hash<T extends Integer>(spec: IntegerState<T>) {
  return {
    hash: (value: T, hasher: Hasher) => hashValue(spec, value, hasher),
    hashSlice: (values: readonly T[], hasher: Hasher) => {
      const bytes: number[] = [];
      for (const value of values) {
        bytes.push(...littleEndian(bigintValue(spec, value), spec.bits / 8));
      }
      return hasher.write(bytes);
    },
    primitiveKey: true,
  };
}

export function namespaceCountOnes<T extends Integer>(
  spec: IntegerState<T>,
  value: T,
): number {
  let unsigned = bigintValue(spec, value) & spec.mask;
  let count = 0;
  while (unsigned !== 0n) {
    count += Number(unsigned & 1n);
    unsigned >>= 1n;
  }
  return count;
}

/**
 * An integer in exponent notation, as Rust's `exp_u64` renders it: its coefficient, the zeros the
 * precision asks for past its digits, and its exponent.
 */
export function exponential<T extends Integer>(
  spec: IntegerState<T>,
  value: T,
  upper: boolean,
  precision: number | null,
): {
  readonly nonNegative: boolean;
  readonly coefficient: string;
  readonly zeros: number;
  readonly exponent: string;
} {
  const raw = bigintValue(spec, value).toString();
  const negative = raw.startsWith("-");
  let digits = negative ? raw.slice(1) : raw;
  let exponent = digits.length - 1;
  let zeros = 0;
  if (precision !== null) {
    const wanted = precision + 1;
    if (digits.length > wanted) {
      let kept = BigInt(digits.slice(0, wanted));
      const firstDiscarded = Number(digits[wanted] ?? "0");
      const laterNonZero = [...digits.slice(wanted + 1)].some((digit) =>
        digit !== "0"
      );
      if (
        firstDiscarded > 5 ||
        firstDiscarded === 5 && (laterNonZero || (kept & 1n) === 1n)
      ) kept += 1n;
      digits = kept.toString();
      if (digits.length > wanted) {
        exponent += 1;
        digits = digits.slice(0, wanted);
      }
    } else zeros = wanted - digits.length;
  } else {
    // Without a precision, no zero ends the fraction: 10 is 1e1.
    digits = digits.replace(/(?<=.)0+$/, "");
  }
  const fraction = digits.slice(1);
  // A point follows the first digit where any digit or zero comes after it.
  const coefficient = fraction.length === 0 && zeros === 0
    ? digits[0] ?? "0"
    : `${digits[0] ?? "0"}.${fraction}`;
  return {
    nonNegative: !negative,
    coefficient,
    zeros,
    exponent: `${upper ? "E" : "e"}${exponent}`,
  };
}
