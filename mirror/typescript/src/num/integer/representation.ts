import { Formatter, alternate as alternateFormatter, padIntegral as padIntegralFormatter } from "../../fmt/fmt.ts";
import {
	Hasher,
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
import type { Ordering } from "../../cmp/index.ts";
import { FORMATTED, LITERAL, panic } from "../../lang/panic.ts";
import type { Result } from "../../result/index.ts";
import type {
  Binary,
  Display,
  LowerHex,
  Octal,
  Ord,
  PartialEq,
  UpperHex,
} from "../../lang/traits.ts";
import { ParseIntError } from "./errors.ts";
import type { Integer } from "./spec.ts";
import type { IntegerState } from "./state.ts";
import { fromStrRadixAt } from "./sites.ts";
import type { Location } from "../../lang/location.ts";
import { RustString } from "../../string/rust-string.ts";
import { textLength } from "../../str/utf8.ts";

export function ordering(left: bigint, right: bigint): Ordering {
  return left < right ? "Less" : left > right ? "Greater" : "Equal";
}

export function shiftAmount(value: number | bigint): bigint {
  return typeof value === "bigint" ? value : BigInt(value);
}

/** Whether `spec` is a type of 64 bits or more held as a number, whose bounds stand in. */
function standsIn<T extends Integer>(spec: IntegerState<T>): boolean {
  return !spec.useBigInt && spec.bits >= 64;
}

export function bigintValue<T extends Integer>(spec: IntegerState<T>, value: T): bigint {
  if (standsIn(spec) && value === spec.exposedMaximum) return spec.maximum;
  return BigInt(value);
}

export function represented<T extends Integer>(spec: IntegerState<T>, value: bigint): T {
  if (spec.useBigInt) return spec.convert(value);
  if (standsIn(spec) && value === spec.maximum) return spec.exposedMaximum;
  if (standsIn(spec) && spec.signed && value === spec.minimum) return spec.exposedMinimum;
  const numeric = Number(value);
  if (!Number.isSafeInteger(numeric)) {
    panic(
      `rydshift: ${spec.kind} value exceeds the exact range of a JavaScript number`,
    );
  }
  return spec.convert(BigInt(numeric));
}

export function unsignedRepresented<T extends Integer>(spec: IntegerState<T>, value: bigint): T {
  if (spec.useBigInt) return spec.convert(value);
  const numeric = Number(value);
  if (!Number.isSafeInteger(numeric)) {
    panic(
      `rydshift: ${spec.kind} value exceeds the exact range of a JavaScript number`,
    );
  }
  return spec.convertNumber(numeric);
}

export function inRange<T extends Integer>(spec: IntegerState<T>, value: bigint): boolean {
  return value >= spec.minimum && value <= spec.maximum;
}

/**
 * `value` to the `exponent`. Where that is as large as the width's modulus or larger, it is a
 * stand-in as far out of range on the same side, with the same low bits: what wraps,
 * saturates or checks the power answers the same for it, and nothing computes a power that
 * has billions of digits.
 */
export function power<T extends Integer>(spec: IntegerState<T>, value: T, exponent: number): bigint {
  const base = bigintValue(spec, value);
  const magnitude = base < 0n ? -base : base;
  const negative = base < 0n && exponent % 2 === 1;
  let exact = 1n;
  for (let step = 0; step < exponent && exact < spec.modulus; step += 1) {
    exact *= magnitude;
    if (magnitude <= 1n) break;
  }
  if (exact < spec.modulus) return negative ? -exact : exact;
  let residue = 1n;
  let square = base & spec.mask;
  for (let remaining = exponent; remaining > 0; remaining = Math.floor(remaining / 2)) {
    if (remaining % 2 === 1) residue = (residue * square) & spec.mask;
    square = (square * square) & spec.mask;
  }
  return negative ? residue - 2n * spec.modulus : residue + 2n * spec.modulus;
}

export function checked<T extends Integer>(spec: IntegerState<T>, value: bigint): T | null {
  return inRange(spec, value) ? represented(spec, value) : null;
}

export function panicking<T extends Integer>(spec: IntegerState<T>, value: bigint, operation: string, at?: Location): T {
  return checked(spec, value) ?? panic(`attempt to ${operation} with overflow`, LITERAL, "report", at);
}

export function wrapped<T extends Integer>(spec: IntegerState<T>, value: bigint): T {
  const unsigned = value & spec.mask;
  return represented(spec,
    spec.signed && unsigned >= spec.half
      ? unsigned - spec.modulus
      : unsigned,
  );
}

export function overflowed<T extends Integer>(spec: IntegerState<T>, value: bigint): [T, boolean] {
  return [wrapped(spec, value), !inRange(spec, value)];
}

export function bounded<T extends Integer>(spec: IntegerState<T>, value: bigint): T {
  return represented(spec,
    value < spec.minimum
      ? spec.minimum
      : value > spec.maximum
      ? spec.maximum
      : value,
  );
}

export function numberInRange<T extends Integer>(spec: IntegerState<T>, value: number): boolean {
  return value >= spec.minimumNumber && value <= spec.maximumNumber;
}

/**
 * `value`, a result computed in `number`s, as the type, or `null` past the type's range. A
 * result that is not a safe integer may be wrong in its last digits, so `exact`, the same
 * result in `bigint`s, decides: past the range is overflow, and a value in the range that a
 * `number` cannot hold is an answer this cannot give, which stops the program.
 */
export function numberChecked<T extends Integer>(spec: IntegerState<T>, value: number, exact: () => bigint): T | null {
  if (!Number.isSafeInteger(value)) return checked(spec, exact());
  return numberInRange(spec, value) ? spec.convertNumber(value) : null;
}

export function numberPanicking<T extends Integer>(spec: IntegerState<T>, value: number, operation: string, exact: () => bigint, at?: Location): T {
  return numberChecked(spec, value, exact) ??
    panic(`attempt to ${operation} with overflow`, LITERAL, "report", at);
}

export function exactNumberProduct<T extends Integer>(spec: IntegerState<T>, left: T, right: T): number | null {
  const first = Number(left);
  const second = Number(right);
  if (spec.bits <= 32) {
    const product = first * second;
    if (!numberInRange(spec, product)) return null;
    if (spec.bits === 32) {
      const low = Math.imul(first, second);
      const exact = spec.signed ? low : low >>> 0;
      if (product !== exact) return null;
    }
    return product;
  }
  const product = first * second;
  return Number.isSafeInteger(product) ? product : null;
}

export function checkedNumberProduct<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T | null {
  const product = exactNumberProduct(spec, left, right);
  const exact = (): bigint => bigintValue(spec, left) * bigintValue(spec, right);
  return product === null ? checked(spec, exact()) : numberChecked(spec, product, exact);
}

export function numberWrapped<T extends Integer>(spec: IntegerState<T>, value: number): T {
  const modulusNumber = 2 ** spec.bits;
  let unsigned = ((value % modulusNumber) + modulusNumber) % modulusNumber;
  if (spec.signed && unsigned >= 2 ** (spec.bits - 1)) {
    unsigned -= modulusNumber;
  }
  return spec.convertNumber(unsigned);
}

export function numberBounded<T extends Integer>(spec: IntegerState<T>, value: number): T {
  return spec.convertNumber(
    Math.min(Math.max(value, spec.minimumNumber), spec.maximumNumber),
  );
}

export function numberOverflowed<T extends Integer>(spec: IntegerState<T>, value: number): [T, boolean] {
  return [numberWrapped(spec, value), !numberInRange(spec, value)];
}

export function validShift<T extends Integer>(spec: IntegerState<T>, amount: number | bigint): boolean {
  if (!spec.useBigInt) {
    const numeric = Number(amount);
    return Number.isInteger(numeric) && numeric >= 0 && numeric < spec.bits;
  }
  const shift = shiftAmount(amount);
  return shift >= 0n && shift < spec.bitsWide;
}

export function shiftModulo<T extends Integer>(spec: IntegerState<T>, amount: number | bigint): bigint {
  const shift = shiftAmount(amount);
  return ((shift % spec.bitsWide) + spec.bitsWide) % spec.bitsWide;
}

export function numberShiftModulo<T extends Integer>(spec: IntegerState<T>, amount: number | bigint): number {
  const numeric = Number(amount);
  return ((numeric % spec.bits) + spec.bits) % spec.bits;
}

export function numberShl<T extends Integer>(spec: IntegerState<T>, value: T, amount: number): T {
  return numberWrapped(spec, Math.imul(Number(value), 2 ** amount));
}

export function numberShr<T extends Integer>(spec: IntegerState<T>, value: T, amount: number): T {
  const shifted = spec.signed
    ? Number(value) >> amount
    : Number(value) >>> amount;
  return numberWrapped(spec, shifted);
}

export function numberUnsigned<T extends Integer>(spec: IntegerState<T>, value: T): number {
  return spec.bits === 32
    ? Number(value) >>> 0
    : Number(value) & spec.maskNumber;
}

export function truncDiv(left: bigint, right: bigint): bigint {
  return left / right;
}

export function divGuard<T extends Integer>(spec: IntegerState<T>, left: bigint, right: bigint, at?: Location): undefined {
  if (right === 0n) panic("attempt to divide by zero", LITERAL, "report", at);
  if (spec.signed && left === spec.minimum && right === -1n) {
    panic("attempt to divide with overflow", LITERAL, "report", at);
  }
}

export function remGuard<T extends Integer>(spec: IntegerState<T>, left: bigint, right: bigint, at?: Location): undefined {
  if (right === 0n) {
    panic("attempt to calculate the remainder with a divisor of zero", LITERAL, "report", at);
  }
  if (spec.signed && left === spec.minimum && right === -1n) {
    panic("attempt to calculate the remainder with overflow", LITERAL, "report", at);
  }
}

export function parse<T extends Integer>(spec: IntegerState<T>, value: string, radix: number): Result<T, ParseIntError> {
  if (!Number.isInteger(radix) || radix < 2 || radix > 36) {
    panic(`from_ascii_bytes_radix: radix must lie in the range \`[2, 36]\` - found ${radix}`, FORMATTED, "report", fromStrRadixAt(spec.kind));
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
  let accumulated = 0n;
  for (; offset < value.length; offset += 1) {
    const code = value.charCodeAt(offset);
    const digit = code >= 48 && code <= 57
      ? code - 48
      : code >= 97 && code <= 122
      ? code - 87
      : code >= 65 && code <= 90
      ? code - 55
      : -1;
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

export function bytesOf<T extends Integer>(spec: IntegerState<T>, value: T, littleEndian: boolean): number[] {
  let raw = bigintValue(spec, value) & spec.mask;
  const bytes: number[] = [];
  for (let index = 0; index < spec.bits / 8; index += 1) {
    bytes.push(Number(raw & 0xffn));
    raw >>= 8n;
  }
  return littleEndian ? bytes : bytes.reverse();
}

export function fromBytes<T extends Integer>(spec: IntegerState<T>, bytes: number[], littleEndian: boolean): T {
  let raw = 0n;
  const byteCount = spec.bits / 8;
  for (let index = 0; index < byteCount; index += 1) {
    const sourceIndex = littleEndian ? byteCount - index - 1 : index;
    raw = (raw << 8n) | BigInt(bytes[sourceIndex] ?? 0);
  }
  return wrapped(spec, raw);
}

export function writeBase<T extends Integer>(spec: IntegerState<T>, value: T, formatter: Formatter, radix: number, upper: boolean, prefix: string): undefined {
  const raw = bigintValue(spec, value);
  const negative = radix === 10 && raw < 0n;
  const magnitude = radix === 10 ? (negative ? -raw : raw) : raw & spec.mask;
  let digits = magnitude.toString(radix);
  if (upper) digits = digits.toUpperCase();
  padIntegralFormatter(formatter,
    !negative,
    alternateFormatter(formatter) ? prefix : "",
    digits,
  );
}

export function hashValue<T extends Integer>(spec: IntegerState<T>, value: T, state: Hasher): undefined {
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
      writeIsizeHasher(state, spec.useBigInt ? raw : Number(raw));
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
      writeUsizeHasher(state, spec.useBigInt ? raw : Number(raw));
      break;
  }
  return undefined;
}

export function partialEq<T extends Integer>(spec: IntegerState<T>): PartialEq<T> {
  return {
    eq: (left, right) => bigintValue(spec, left) === bigintValue(spec, right),
  };
}

export function ord<T extends Integer>(spec: IntegerState<T>): Ord<T> {
  return {
    cmp: (left, right) => ordering(bigintValue(spec, left), bigintValue(spec, right)),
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
      const capacity = spec.signed ? maximumDigits + (raw < 0n ? 1 : 0) : length;
      return new RustString(text, length, capacity);
    },
  };
}

export function lowerHex<T extends Integer>(spec: IntegerState<T>): LowerHex<T> {
  return {
    fmt: (value, formatter) => writeBase(spec, value, formatter, 16, false, "0x"),
  };
}

export function upperHex<T extends Integer>(spec: IntegerState<T>): UpperHex<T> {
  return {
    fmt: (value, formatter) => writeBase(spec, value, formatter, 16, true, "0x"),
  };
}

export function octal<T extends Integer>(spec: IntegerState<T>): Octal<T> {
  return {
    fmt: (value, formatter) => writeBase(spec, value, formatter, 8, false, "0o"),
  };
}

export function binary<T extends Integer>(spec: IntegerState<T>): Binary<T> {
  return {
    fmt: (value, formatter) => writeBase(spec, value, formatter, 2, false, "0b"),
  };
}

/** An integer hashes a slice of them as one write of all their bytes, as Rust's does. */
export function hash<T extends Integer>(spec: IntegerState<T>) {
  return {
    hash: (value: T, hasher: Hasher) => hashValue(spec, value, hasher),
    hashSlice: (values: readonly T[], hasher: Hasher) => {
      const bytes: number[] = [];
      for (const value of values) bytes.push(...littleEndian(bigintValue(spec, value), spec.bits / 8));
      return hasher.write(bytes);
    },
    primitiveKey: true,
  };
}

export function namespaceCountOnes<T extends Integer>(spec: IntegerState<T>, value: T): number {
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
): { readonly nonNegative: boolean; readonly coefficient: string; readonly zeros: number; readonly exponent: string } {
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
  const coefficient = fraction.length === 0 && zeros === 0 ? digits[0] ?? "0" : `${digits[0] ?? "0"}.${fraction}`;
  return { nonNegative: !negative, coefficient, zeros, exponent: `${upper ? "E" : "e"}${exponent}` };
}
