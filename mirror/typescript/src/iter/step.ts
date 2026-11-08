// `std::iter::Step` for the types a range of the runtime steps: integers and `char`.
import type { RangeValue } from "../ops/range.ts";

export type Step<T> = {
  readonly forward: (value: T) => T;
  readonly backward: (value: T) => T;
  readonly distance: (start: T, end: T) => number;
  /**
   * `value` stepped `count` times forward, or backward when `count` is negative, and whether
   * that passed the type's end, where an integer wraps and a `char` stays at its last value.
   */
  readonly by: (value: T, count: number) => [T, boolean];
  /** Whether Rust reads a range of it by position: one of integers, and not one of characters. */
  readonly positional: boolean;
};

export type IntegerStep<T extends RangeValue> = {
  readonly productIdentity: T;
  readonly MIN: T;
  readonly MAX: T;
  readonly BITS: number;
  wrappingAdd(left: T, right: T): T;
  wrappingSub(left: T, right: T): T;
};

/** `value` plus `count` in the integer type `integer` names, wrapped into it as Rust's `Step` does. */
export function integerBy<T extends RangeValue>(
  integer: IntegerStep<T>,
  value: T,
  count: number,
  make: (exact: bigint) => T,
): [T, boolean] {
  const minimum = BigInt(integer.MIN);
  const exact = BigInt(value) + BigInt(count);
  const modulus = 1n << BigInt(integer.BITS);
  const wrapped = ((exact - minimum) % modulus + modulus) % modulus + minimum;
  return [make(wrapped), exact < minimum || exact > BigInt(integer.MAX)];
}

export function isNumberIntegerStep(
  integer: IntegerStep<RangeValue>,
): integer is IntegerStep<number> {
  return typeof integer.MIN === "number" && typeof integer.MAX === "number";
}

export function isBigintIntegerStep(
  integer: IntegerStep<RangeValue>,
): integer is IntegerStep<bigint> {
  return typeof integer.MIN === "bigint" && typeof integer.MAX === "bigint";
}
const SURROGATE_FIRST = 0xd800;
const SURROGATE_LAST = 0xdfff;
export const CHAR_MAX = 0x10ffff;

function scalarOf(character: string): number {
  return character.codePointAt(0) ?? 0;
}
function scalarAfter(scalar: number): number {
  if (scalar === CHAR_MAX) return CHAR_MAX;
  return scalar === SURROGATE_FIRST - 1 ? SURROGATE_LAST + 1 : scalar + 1;
}
function scalarBefore(scalar: number): number {
  if (scalar === 0) return 0;
  return scalar === SURROGATE_LAST + 1 ? SURROGATE_FIRST - 1 : scalar - 1;
}
function scalarsBetween(low: number, high: number): number {
  const gap = low < SURROGATE_FIRST && high > SURROGATE_LAST ? SURROGATE_LAST - SURROGATE_FIRST + 1 : 0;
  return high - low - gap;
}
const SURROGATES = SURROGATE_LAST - SURROGATE_FIRST + 1;
/** The scalar `count` scalars from `scalar`, past the surrogates, and whether that passed the end. */
function scalarBy(scalar: number, count: number): [number, boolean] {
  // Counted as if the surrogates were not there, then put back.
  const packed = (scalar > SURROGATE_LAST ? scalar - SURROGATES : scalar) +
    count;
  const last = CHAR_MAX - SURROGATES;
  if (packed < 0) return [0, true];
  if (packed > last) return [CHAR_MAX, true];
  return [packed >= SURROGATE_FIRST ? packed + SURROGATES : packed, false];
}

export const numberStep: Step<number> = {
  forward: (value) => value + 1,
  backward: (value) => value - 1,
  distance: (start, end) => end - start,
  by: (value, count) => [value + count, false],
  positional: true,
};
export const bigintStep: Step<bigint> = {
  forward: (value) => value + 1n,
  backward: (value) => value - 1n,
  distance: (start, end) => Number(end - start),
  by: (value, count) => [value + BigInt(count), false],
  positional: true,
};
export const charStep: Step<string> = {
  forward: (value) => String.fromCodePoint(scalarAfter(scalarOf(value))),
  backward: (value) => String.fromCodePoint(scalarBefore(scalarOf(value))),
  distance: (start, end) => scalarsBetween(scalarOf(start), scalarOf(end)),
  by: (value, count) => {
    const [scalar, passed] = scalarBy(scalarOf(value), count);
    return [String.fromCodePoint(scalar), passed];
  },
  positional: false,
};
