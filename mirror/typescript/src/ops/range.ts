import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Option } from "../option/index.ts";
import { some } from "../option/option.ts";
import { panic } from "../lang/panic.ts";
import type { Clone, Debug, Default, Hash, PartialEq, PartialOrd } from "../lang/traits.ts";
import { type DoubleEndedIter, Iter, USIZE_MAX } from "../iter/iter.ts";
import type { Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive } from "./index.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { writeU8 as writeU8Hasher } from "../hash/hash.ts";
import { lessOrEqual, lessThan } from "../cmp/cmp.ts";
import { contains as containsBounded, RangeRangeBounds } from "./bound.ts";

export type RangeValue = number | bigint;

export interface RangeBounds<T> {
  readonly start: T | null;
  readonly end: T | null;
  readonly inclusive: boolean;
  readonly exhausted: boolean;
  /** Where the range is a pair of bounds whose start is excluded. */
  readonly startExcluded?: boolean;
  /** Where the range is a pair of bounds, which every use checks as `slice::range` does. */
  readonly pair?: boolean;
}

type Step<T> = {
  readonly forward: (value: T) => T;
  readonly backward: (value: T) => T;
  readonly distance: (start: T, end: T) => number;
  /**
   * `value` stepped `count` times forward, or backward when `count` is negative, and whether
   * that passed the type's end, where an integer wraps and a `char` stays at its last value.
   */
  readonly by: (value: T, count: number) => [T, boolean];
};

type IntegerStep<T extends RangeValue> = {
  readonly productIdentity: T;
  readonly MIN: T;
  readonly MAX: T;
  readonly BITS: number;
  wrappingAdd(left: T, right: T): T;
  wrappingSub(left: T, right: T): T;
};

/** `value` plus `count` in the integer type `integer` names, wrapped into it as Rust's `Step` does. */
function integerBy<T extends RangeValue>(integer: IntegerStep<T>, value: T, count: number, make: (exact: bigint) => T): [T, boolean] {
  const minimum = BigInt(integer.MIN);
  const exact = BigInt(value) + BigInt(count);
  const modulus = 1n << BigInt(integer.BITS);
  const wrapped = ((exact - minimum) % modulus + modulus) % modulus + minimum;
  return [make(wrapped), exact < minimum || exact > BigInt(integer.MAX)];
}

function isNumberIntegerStep(
  integer: IntegerStep<number> | IntegerStep<bigint>,
): integer is IntegerStep<number> {
  return typeof integer.productIdentity === "number";
}

function isBigintIntegerStep(
  integer: IntegerStep<number> | IntegerStep<bigint>,
): integer is IntegerStep<bigint> {
  return typeof integer.productIdentity === "bigint";
}

class RangeImpl<T> extends Iter<T> implements Range<T>, DoubleEndedIter<T> {
  readonly inclusive = false;
  get exhausted(): boolean { return this.step === null ? false : this.distance() <= 0; }
  constructor(public start: T, public end: T, private readonly step: Step<T> | null) { super(); }
  next(): Option<T> {
    if (this.step === null) throw new TypeError("this range is not an iterator");
    if (this.distance() <= 0) return null;
    const value = this.start;
    this.start = this.step.forward(this.start);
    return some(value);
  }
  override nextBack(): Option<T> {
    if (this.step === null) throw new TypeError("this range is not an iterator");
    if (this.distance() <= 0) return null;
    this.end = this.step.backward(this.end);
    return some(this.end);
  }
  override sizeHint(): [number, Option<number>] { const length = this.len(); return [length, some(length)]; }
  override len(): number { return this.step === null ? 0 : Math.max(0, this.distance()); }
  cloneWith(element: Clone<T>): Range<T> {
    return new RangeImpl(element.clone(this.start), element.clone(this.end), this.step);
  }
  private distance(): number { return this.step === null ? 0 : this.step.distance(this.start, this.end); }
}

class RangeInclusiveImpl<T> extends Iter<T> implements RangeInclusive<T>, DoubleEndedIter<T> {
  readonly inclusive = true;
  private done: boolean;
  get exhausted(): boolean { return this.done; }
  constructor(
    private currentStart: T,
    private currentEnd: T,
    private readonly step: Step<T> | null,
    exhausted = false,
  ) { super(); this.done = exhausted; }
  get start(): T { return this.currentStart; }
  get end(): T { return this.currentEnd; }
  // As Rust's: each end steps past what it gives, and the range is exhausted only where that
  // passed the type's end, so that `1..=3` taken whole is `4..=3`.
  next(): Option<T> {
    return this.nth(0);
  }
  override nextBack(): Option<T> {
    return this.nthBack(0);
  }
  override nth(index: number): Option<T> {
    if (this.step === null) throw new TypeError("this range is not an iterator");
    if (this.empty()) return null;
    const [value, passedValue] = this.step.by(this.currentStart, index);
    const [after, passedAfter] = this.step.by(value, 1);
    this.currentStart = after;
    this.done = passedValue || passedAfter;
    return !passedValue && this.step.distance(value, this.currentEnd) >= 0 ? some(value) : null;
  }
  override nthBack(index: number): Option<T> {
    if (this.step === null) throw new TypeError("this range is not an iterator");
    if (this.empty()) return null;
    const [value, passedValue] = this.step.by(this.currentEnd, -index);
    const [before, passedBefore] = this.step.by(value, -1);
    this.currentEnd = before;
    this.done = passedValue || passedBefore;
    return !passedValue && this.step.distance(this.currentStart, value) >= 0 ? some(value) : null;
  }
  override sizeHint(): [number, Option<number>] { const length = this.len(); return [length, some(length)]; }
  override len(): number { return this.step === null || this.empty() ? 0 : this.distance() + 1; }
  cloneWith(element: Clone<T>): RangeInclusive<T> {
    return new RangeInclusiveImpl(element.clone(this.start), element.clone(this.end), this.step, this.done);
  }
  private distance(): number { return this.step === null ? 0 : this.step.distance(this.currentStart, this.currentEnd); }
  private empty(): boolean { return this.done || (this.step !== null && this.distance() < 0); }
}

class RangeFromImpl<T> extends Iter<T> implements RangeFrom<T> {
  readonly end = null;
  readonly inclusive = false;
  readonly exhausted = false;
  constructor(
    public start: T,
    private readonly maximum: T | undefined,
    private readonly forward: ((value: T) => T) | null,
    private readonly overflowMessage: string,
  ) { super(); }
  /** Endless, as Rust's says. */
  override sizeHint(): [number, Option<number>] {
    return [USIZE_MAX, null];
  }
  next(): Option<T> {
    if (this.forward === null) throw new TypeError("this range is not an iterator");
    if (this.maximum !== undefined && this.start === this.maximum) panic(this.overflowMessage);
    const value = this.start;
    this.start = this.forward(this.start);
    return some(value);
  }
  cloneWith(element: Clone<T>): RangeFrom<T> {
    return new RangeFromImpl(element.clone(this.start), this.maximum, this.forward, this.overflowMessage);
  }
}

class RangeToImpl<T> implements RangeTo<T> {
  readonly start = null;
  readonly inclusive = false;
  readonly exhausted = false;
  constructor(public end: T) {}
}

class RangeToInclusiveImpl<T> implements RangeToInclusive<T> {
  readonly start = null;
  readonly inclusive = true;
  readonly exhausted = false;
  constructor(public end: T) {}
}

class RangeFullImpl implements RangeFull {
  readonly start = null;
  readonly end = null;
  readonly inclusive = false;
  readonly exhausted = false;
}

const SURROGATE_FIRST = 0xd800;
const SURROGATE_LAST = 0xdfff;
const CHAR_MAX = 0x10ffff;

function scalarOf(character: string): number { return character.codePointAt(0) ?? 0; }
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
  const packed = (scalar > SURROGATE_LAST ? scalar - SURROGATES : scalar) + count;
  const last = CHAR_MAX - SURROGATES;
  if (packed < 0) return [0, true];
  if (packed > last) return [CHAR_MAX, true];
  return [packed >= SURROGATE_FIRST ? packed + SURROGATES : packed, false];
}

const numberStep: Step<number> = {
  forward: (value) => value + 1,
  backward: (value) => value - 1,
  distance: (start, end) => end - start,
  by: (value, count) => [value + count, false],
};
const bigintStep: Step<bigint> = {
  forward: (value) => value + 1n,
  backward: (value) => value - 1n,
  distance: (start, end) => Number(end - start),
  by: (value, count) => [value + BigInt(count), false],
};
const charStep: Step<string> = {
  forward: (value) => String.fromCodePoint(scalarAfter(scalarOf(value))),
  backward: (value) => String.fromCodePoint(scalarBefore(scalarOf(value))),
  distance: (start, end) => scalarsBetween(scalarOf(start), scalarOf(end)),
  by: (value, count) => {
    const [scalar, passed] = scalarBy(scalarOf(value), count);
    return [String.fromCodePoint(scalar), passed];
  },
};

export function numericRange(start: number, end: number): Range<number>;
export function numericRange(start: bigint, end: bigint): Range<bigint>;
export function numericRange(start: RangeValue, end: RangeValue): Range<RangeValue> {
  if (typeof start === "number" && typeof end === "number") return new RangeImpl(start, end, numberStep);
  if (typeof start === "bigint" && typeof end === "bigint") return new RangeImpl(start, end, bigintStep);
  throw new TypeError("range bounds must have the same numeric type");
}

export function numericInclusive(start: number, end: number, integer?: IntegerStep<number>): RangeInclusive<number>;
export function numericInclusive(start: bigint, end: bigint, integer?: IntegerStep<bigint>): RangeInclusive<bigint>;
export function numericInclusive(
  start: RangeValue,
  end: RangeValue,
  integer?: IntegerStep<number> | IntegerStep<bigint>,
): RangeInclusive<RangeValue> {
  if (typeof start === "number" && typeof end === "number") {
    const step = integer === undefined || !isNumberIntegerStep(integer)
      ? numberStep
      : {
        forward: (value: number) => integer.wrappingAdd(value, integer.productIdentity),
        backward: (value: number) => integer.wrappingSub(value, integer.productIdentity),
        distance: numberStep.distance,
        by: (value: number, count: number) => integerBy(integer, value, count, Number),
      };
    return new RangeInclusiveImpl(start, end, step);
  }
  if (typeof start === "bigint" && typeof end === "bigint") {
    const step = integer === undefined || !isBigintIntegerStep(integer)
      ? bigintStep
      : {
        forward: (value: bigint) => integer.wrappingAdd(value, integer.productIdentity),
        backward: (value: bigint) => integer.wrappingSub(value, integer.productIdentity),
        distance: bigintStep.distance,
        by: (value: bigint, count: number) => integerBy(integer, value, count, (exact) => exact),
      };
    return new RangeInclusiveImpl(start, end, step);
  }
  throw new TypeError("range bound and maximum must have the same numeric type");
}

export function numericRangeFrom(start: number, maximum: number): RangeFrom<number>;
export function numericRangeFrom(start: bigint, maximum: bigint): RangeFrom<bigint>;
export function numericRangeFrom(start: RangeValue, maximum: RangeValue): RangeFrom<RangeValue> {
  if (typeof start === "number" && typeof maximum === "number") {
    return new RangeFromImpl(start, maximum, (value) => value + 1, "attempt to add with overflow");
  }
  if (typeof start === "bigint" && typeof maximum === "bigint") {
    return new RangeFromImpl(start, maximum, (value) => value + 1n, "attempt to add with overflow");
  }
  throw new TypeError("range bound and maximum must have the same numeric type");
}

/** `contains`, which Rust's ranges take from `RangeBounds`: the start, then the end, by `le` and `lt`. */
export function containsWith<T>(range: RangeBounds<T>, value: T, order: PartialOrd<T>): boolean {
  return containsBounded(range, RangeRangeBounds<T>(), value, order, order);
}
function atMost<T>(left: T, right: T, order: PartialOrd<T>): boolean { return lessOrEqual(order, left, right); }
function below<T>(left: T, right: T, order: PartialOrd<T>): boolean { return lessThan(order, left, right); }
export function isEmptyWith<T>(range: RangeBounds<T>, order: PartialOrd<T>): boolean {
  if (range.start === null || range.end === null) return false;
  return range.exhausted || !(range.inclusive ? atMost(range.start, range.end, order) : below(range.start, range.end, order));
}
export function contains<T extends RangeValue>(range: RangeBounds<T>, value: T): boolean {
  if (range.exhausted) return false;
  const afterStart = range.start === null || range.start <= value;
  const beforeEnd = range.end === null || (range.inclusive ? value <= range.end : value < range.end);
  return afterStart && beforeEnd;
}
export function isEmpty<T extends RangeValue>(range: RangeBounds<T>): boolean {
  if (range.start === null || range.end === null) return false;
  return range.exhausted || (range.inclusive ? !(range.start <= range.end) : !(range.start < range.end));
}
function hashBound<T>(value: T, record: Hash<T>, state: Hasher): undefined { record.hash(value, state); return undefined; }
function debugBounds<T>(
  formatter: Formatter,
  start: T | null,
  end: T | null,
  inclusive: boolean,
  exhausted: boolean,
  record: Debug<T>,
): undefined {
  if (start !== null) record.fmt(start, formatter);
  writeStrFormatter(formatter, inclusive ? "..=" : "..");
  if (end !== null) record.fmt(end, formatter);
  if (exhausted) writeStrFormatter(formatter, " (exhausted)");
  return undefined;
}

export function charsRange(start: string, end: string): Range<string> { return new RangeImpl(start, end, charStep); }

export function boundsRange<T>(start: T, end: T): Range<T> { return new RangeImpl(start, end, null); }

export function PartialEqRange<T>(element: PartialEq<T>): PartialEq<Range<T>> {
    return { eq: (left, right) => element.eq(left.start, right.start) && element.eq(left.end, right.end) };
  }

export function CloneRange<T>(element: Clone<T>): Clone<Range<T>> {
    return { clone: (value) => value instanceof RangeImpl
      ? value.cloneWith(element)
      : new RangeImpl(element.clone(value.start), element.clone(value.end), null) };
  }

export function HashRange<T>(element: Hash<T>): Hash<Range<T>> {
    return { hash: (value, state) => { hashBound(value.start, element, state); return hashBound(value.end, element, state); } };
  }

export function DebugRange<T>(element: Debug<T>): Debug<Range<T>> {
    return { fmt: (value, formatter) => debugBounds(formatter, value.start, value.end, false, false, element) };
  }

export function DefaultRange<T>(element: Default<T>): Default<Range<T>> {
    return { default: () => new RangeImpl(element.default(), element.default(), null) };
  }

export function charsRangeInclusive(start: string, end: string): RangeInclusive<string> { return new RangeInclusiveImpl(start, end, charStep); }

export function boundsRangeInclusive<T>(start: T, end: T): RangeInclusive<T> { return new RangeInclusiveImpl(start, end, null); }

export function startRangeInclusive<T>(range: RangeInclusive<T>): T { return range.start; }

export function endRangeInclusive<T>(range: RangeInclusive<T>): T { return range.end; }

export function intoInnerRangeInclusive<T>(range: RangeInclusive<T>): [T, T] { return [range.start, range.end]; }

export function PartialEqRangeInclusive<T>(element: PartialEq<T>): PartialEq<RangeInclusive<T>> {
    return { eq: (left, right) => element.eq(left.start, right.start) && element.eq(left.end, right.end) && left.exhausted === right.exhausted };
  }

export function CloneRangeInclusive<T>(element: Clone<T>): Clone<RangeInclusive<T>> {
    return { clone: (value) => value instanceof RangeInclusiveImpl
      ? value.cloneWith(element)
      : new RangeInclusiveImpl(element.clone(value.start), element.clone(value.end), null, value.exhausted) };
  }

export function HashRangeInclusive<T>(element: Hash<T>): Hash<RangeInclusive<T>> {
    return { hash: (value, state) => {
      hashBound(value.start, element, state);
      hashBound(value.end, element, state);
      writeU8Hasher(state, value.exhausted ? 1 : 0);
      return undefined;
    } };
  }

export function DebugRangeInclusive<T>(element: Debug<T>): Debug<RangeInclusive<T>> {
    return { fmt: (value, formatter) => debugBounds(formatter, value.start, value.end, true, value.exhausted, element) };
  }

export function charsRangeFrom(start: string): RangeFrom<string> {
    return new RangeFromImpl(start, String.fromCodePoint(CHAR_MAX), charStep.forward, "overflow in `Step::forward`");
  }

export function boundsRangeFrom<T>(start: T): RangeFrom<T> { return new RangeFromImpl(start, undefined, null, "overflow in `Step::forward`"); }

export function PartialEqRangeFrom<T>(element: PartialEq<T>): PartialEq<RangeFrom<T>> { return { eq: (left, right) => element.eq(left.start, right.start) }; }

export function CloneRangeFrom<T>(element: Clone<T>): Clone<RangeFrom<T>> {
    return { clone: (value) => value instanceof RangeFromImpl
      ? value.cloneWith(element)
      : new RangeFromImpl(element.clone(value.start), undefined, null, "overflow in `Step::forward`") };
  }

export function HashRangeFrom<T>(element: Hash<T>): Hash<RangeFrom<T>> { return { hash: (value, state) => hashBound(value.start, element, state) }; }

export function DebugRangeFrom<T>(element: Debug<T>): Debug<RangeFrom<T>> {
    return { fmt: (value, formatter) => debugBounds(formatter, value.start, null, false, false, element) };
  }

export function newRangeTo<T>(end: T): RangeTo<T> { return new RangeToImpl(end); }

export function PartialEqRangeTo<T>(element: PartialEq<T>): PartialEq<RangeTo<T>> { return { eq: (left, right) => element.eq(left.end, right.end) }; }

export function CloneRangeTo<T>(element: Clone<T>): Clone<RangeTo<T>> { return { clone: (value) => new RangeToImpl(element.clone(value.end)) }; }

export function HashRangeTo<T>(element: Hash<T>): Hash<RangeTo<T>> { return { hash: (value, state) => hashBound(value.end, element, state) }; }

export function DebugRangeTo<T>(element: Debug<T>): Debug<RangeTo<T>> {
    return { fmt: (value, formatter) => debugBounds(formatter, null, value.end, false, false, element) };
  }

export function newRangeToInclusive<T>(end: T): RangeToInclusive<T> { return new RangeToInclusiveImpl(end); }

export function PartialEqRangeToInclusive<T>(element: PartialEq<T>): PartialEq<RangeToInclusive<T>> { return { eq: (left, right) => element.eq(left.end, right.end) }; }

export function CloneRangeToInclusive<T>(element: Clone<T>): Clone<RangeToInclusive<T>> { return { clone: (value) => new RangeToInclusiveImpl(element.clone(value.end)) }; }

export function HashRangeToInclusive<T>(element: Hash<T>): Hash<RangeToInclusive<T>> { return { hash: (value, state) => hashBound(value.end, element, state) }; }

export function DebugRangeToInclusive<T>(element: Debug<T>): Debug<RangeToInclusive<T>> {
    return { fmt: (value, formatter) => debugBounds(formatter, null, value.end, true, false, element) };
  }

export function newRangeFull(): RangeFull { return new RangeFullImpl(); }

export const PartialEqRangeFull = { eq: (_left: RangeFull, _right: RangeFull) => true } satisfies PartialEq<RangeFull>;

export const CloneRangeFull = { clone: (_value: RangeFull) => new RangeFullImpl() } satisfies Clone<RangeFull>;

export const HashRangeFull = { hash: (_value: RangeFull, _state: Hasher) => undefined } satisfies Hash<RangeFull>;

export const DebugRangeFull = { fmt: (_value: RangeFull, formatter: Formatter) => writeStrFormatter(formatter, "..") } satisfies Debug<RangeFull>;

export const DefaultRangeFull = { default: () => new RangeFullImpl() } satisfies Default<RangeFull>;
