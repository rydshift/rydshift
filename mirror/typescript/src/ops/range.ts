import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Option } from "../option/index.ts";
import { some } from "../option/option.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type {
  Clone,
  Debug,
  Default,
  Hash,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import {
  type Access,
  type ControlFlow,
  type DoubleEndedIter,
  Iter,
  proceed,
  USIZE_MAX,
} from "../iter/iter.ts";
import type {
  Range,
  RangeFrom,
  RangeFull,
  RangeInclusive,
  RangeTo,
  RangeToInclusive,
} from "./index.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { writeU8 as writeU8Hasher } from "../hash/hash.ts";
import { lessOrEqual, lessThan } from "../cmp/cmp.ts";
import { contains as containsBounded, RangeRangeBounds } from "./bound.ts";
import {
  bigintStep,
  CHAR_MAX,
  charStep,
  integerBy,
  type IntegerStep,
  isBigintIntegerStep,
  isNumberIntegerStep,
  numberStep,
  type Step,
} from "../iter/step.ts";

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

export class RangeImpl<T> extends Iter<T>
  implements Range<T>, DoubleEndedIter<T> {
  readonly inclusive = false;
  get exhausted(): boolean {
    return this.step === null ? false : this.distance() <= 0;
  }
  constructor(
    public start: T,
    public end: T,
    private readonly step: Step<T> | null,
  ) {
    super();
  }
  next(): Option<T> {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    if (this.distance() <= 0) return null;
    const value = this.start;
    this.start = this.step.forward(this.start);
    return some(value);
  }
  override nextBack(): Option<T> {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    if (this.distance() <= 0) return null;
    this.end = this.step.backward(this.end);
    return some(this.end);
  }
  override sizeHint(): [number, Option<number>] {
    const length = this.len();
    return [length, some(length)];
  }
  override len(): number {
    return this.step === null ? 0 : Math.max(0, this.distance());
  }
  override get trustedLen(): boolean {
    return true;
  }
  /** Rust reads a range of integers by position, and one of characters not. */
  override get access(): Access {
    return this.step?.positional === true ? "coercible" : "sequential";
  }
  override get sideEffects(): boolean {
    return false;
  }
  override itemAt(index: number): T {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    return this.step.by(this.start, index)[0];
  }
  /** As Rust's: it steps as far as it holds, without giving what it passes. */
  override advanceBy(count: number): number {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    const taken = Math.min(count, this.len());
    this.start = this.step.by(this.start, taken)[0];
    return count - taken;
  }
  override advanceBackBy(count: number): number {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    const taken = Math.min(count, this.len());
    this.end = this.step.by(this.end, -taken)[0];
    return count - taken;
  }
  override count(): number {
    return this.len();
  }
  override last(): Option<T> {
    return this.nextBack();
  }
  cloneWith(element: Clone<T>): Range<T> {
    return new RangeImpl(
      element.clone(this.start, stdLocations().library.rangeCloneStart),
      element.clone(this.end, stdLocations().library.rangeCloneEnd),
      this.step,
    );
  }
  private distance(): number {
    return this.step === null ? 0 : this.step.distance(this.start, this.end);
  }
}

export class RangeInclusiveImpl<T> extends Iter<T>
  implements RangeInclusive<T>, DoubleEndedIter<T> {
  readonly inclusive = true;
  private done: boolean;
  get exhausted(): boolean {
    return this.done;
  }
  constructor(
    private currentStart: T,
    private currentEnd: T,
    private readonly step: Step<T> | null,
    exhausted = false,
  ) {
    super();
    this.done = exhausted;
  }
  get start(): T {
    return this.currentStart;
  }
  get end(): T {
    return this.currentEnd;
  }
  // As Rust's: each end steps past what it gives, and the range is exhausted only where that
  // passed the type's end, so that `1..=3` taken whole is `4..=3`.
  next(): Option<T> {
    return this.nth(0);
  }
  override nextBack(): Option<T> {
    return this.nthBack(0);
  }
  override nth(index: number): Option<T> {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    if (this.empty()) return null;
    const [value, passedValue] = this.step.by(this.currentStart, index);
    const [after, passedAfter] = this.step.by(value, 1);
    this.currentStart = after;
    this.done = passedValue || passedAfter;
    return !passedValue && this.step.distance(value, this.currentEnd) >= 0
      ? some(value)
      : null;
  }
  override nthBack(index: number): Option<T> {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    if (this.empty()) return null;
    const [value, passedValue] = this.step.by(this.currentEnd, -index);
    const [before, passedBefore] = this.step.by(value, -1);
    this.currentEnd = before;
    this.done = passedValue || passedBefore;
    return !passedValue && this.step.distance(this.currentStart, value) >= 0
      ? some(value)
      : null;
  }
  override sizeHint(): [number, Option<number>] {
    const length = this.len();
    return [length, some(length)];
  }
  override len(): number {
    return this.step === null || this.empty() ? 0 : this.distance() + 1;
  }
  override get trustedLen(): boolean {
    return true;
  }
  override count(): number {
    return this.len();
  }
  override last(): Option<T> {
    return this.nextBack();
  }
  /** As Rust's: each item but the last steps its start, and the last exhausts it. */
  override tryFold<A, B>(
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
  ): ControlFlow<B, A> {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    if (this.empty()) return proceed(initial);
    let accumulated = initial;
    while (this.distance() > 0) {
      const value = this.currentStart;
      this.currentStart = this.step.forward(value);
      const flow = folder(accumulated, value);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.done = true;
    return this.distance() === 0
      ? folder(accumulated, this.currentStart)
      : proceed(accumulated);
  }
  override tryRfold<A, B>(
    initial: A,
    folder: (accumulated: A, value: T) => ControlFlow<B, A>,
  ): ControlFlow<B, A> {
    if (this.step === null) {
      throw new TypeError("this range is not an iterator");
    }
    if (this.empty()) return proceed(initial);
    let accumulated = initial;
    while (this.distance() > 0) {
      const value = this.currentEnd;
      this.currentEnd = this.step.backward(value);
      const flow = folder(accumulated, value);
      if (flow.tag === "Break") return flow;
      accumulated = flow[0];
    }
    this.done = true;
    return this.distance() === 0
      ? folder(accumulated, this.currentStart)
      : proceed(accumulated);
  }
  override fold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return this.tryFold<A, never>(
      initial,
      (accumulated, value) => proceed(folder(accumulated, value)),
    )[0];
  }
  override rfold<A>(initial: A, folder: (accumulated: A, value: T) => A): A {
    return this.tryRfold<A, never>(
      initial,
      (accumulated, value) => proceed(folder(accumulated, value)),
    )[0];
  }
  cloneWith(element: Clone<T>): RangeInclusive<T> {
    return new RangeInclusiveImpl(
      element.clone(
        this.start,
        stdLocations().library.rangeInclusiveCloneStart,
      ),
      element.clone(this.end, stdLocations().library.rangeInclusiveCloneEnd),
      this.step,
      this.done,
    );
  }
  private distance(): number {
    return this.step === null
      ? 0
      : this.step.distance(this.currentStart, this.currentEnd);
  }
  private empty(): boolean {
    return this.done || (this.step !== null && this.distance() < 0);
  }
}

export class RangeFromImpl<T> extends Iter<T> implements RangeFrom<T> {
  readonly end = null;
  readonly inclusive = false;
  readonly exhausted = false;
  constructor(
    public start: T,
    private readonly maximum: T | undefined,
    private readonly forward: ((value: T) => T) | null,
    private readonly overflowMessage: string,
  ) {
    super();
  }
  /** Endless, as Rust's says. */
  override sizeHint(): [number, Option<number>] {
    return [USIZE_MAX, null];
  }
  next(): Option<T> {
    if (this.forward === null) {
      throw new TypeError("this range is not an iterator");
    }
    if (this.maximum !== undefined && this.start === this.maximum) {
      panic(
        this.overflowMessage,
        LITERAL,
        "report",
        stdLocations().iterators.stepForward,
      );
    }
    const value = this.start;
    this.start = this.forward(this.start);
    return some(value);
  }
  cloneWith(element: Clone<T>): RangeFrom<T> {
    return new RangeFromImpl(
      element.clone(this.start, stdLocations().library.rangeFromCloneStart),
      this.maximum,
      this.forward,
      this.overflowMessage,
    );
  }
}

export class RangeToImpl<T> implements RangeTo<T> {
  readonly start = null;
  readonly inclusive = false;
  readonly exhausted = false;
  constructor(public end: T) {}
}

export class RangeToInclusiveImpl<T> implements RangeToInclusive<T> {
  readonly start = null;
  readonly inclusive = true;
  readonly exhausted = false;
  constructor(public end: T) {}
}

export class RangeFullImpl implements RangeFull {
  readonly start = null;
  readonly end = null;
  readonly inclusive = false;
  readonly exhausted = false;
}

/** Canonical pointer-sized range stepping: numbers while safe, bigints otherwise. */
function hybridValue(value: bigint): RangeValue {
  return value >= BigInt(Number.MIN_SAFE_INTEGER) &&
      value <= BigInt(Number.MAX_SAFE_INTEGER)
    ? Number(value)
    : value;
}

function hybridStep(integer?: IntegerStep<RangeValue>): Step<RangeValue> {
  return {
    forward: (value) =>
      integer === undefined
        ? hybridValue(BigInt(value) + 1n)
        : integer.wrappingAdd(value, integer.productIdentity),
    backward: (value) =>
      integer === undefined
        ? hybridValue(BigInt(value) - 1n)
        : integer.wrappingSub(value, integer.productIdentity),
    distance: (start, end) => Number(BigInt(end) - BigInt(start)),
    by: (value, count) =>
      integer === undefined
        ? [hybridValue(BigInt(value) + BigInt(count)), false]
        : integerBy(integer, value, count, hybridValue),
    positional: true,
  };
}

export function numericRange(start: number, end: number): Range<number>;
export function numericRange(start: bigint, end: bigint): Range<bigint>;
export function numericRange(
  start: RangeValue,
  end: RangeValue,
): Range<RangeValue>;
export function numericRange(
  start: RangeValue,
  end: RangeValue,
): Range<RangeValue> {
  if (typeof start === "number" && typeof end === "number") {
    return new RangeImpl(start, end, numberStep);
  }
  if (typeof start === "bigint" && typeof end === "bigint") {
    return new RangeImpl(start, end, bigintStep);
  }
  return new RangeImpl(start, end, hybridStep());
}

export function numericInclusive(
  start: number,
  end: number,
  integer?: IntegerStep<number>,
): RangeInclusive<number>;
export function numericInclusive(
  start: bigint,
  end: bigint,
  integer?: IntegerStep<bigint>,
): RangeInclusive<bigint>;
export function numericInclusive(
  start: RangeValue,
  end: RangeValue,
  integer?: IntegerStep<RangeValue>,
): RangeInclusive<RangeValue>;
export function numericInclusive(
  start: RangeValue,
  end: RangeValue,
  integer?: IntegerStep<RangeValue>,
): RangeInclusive<RangeValue> {
  if (typeof start === "number" && typeof end === "number") {
    const step = integer === undefined || !isNumberIntegerStep(integer)
      ? numberStep
      : {
        forward: (value: number) =>
          integer.wrappingAdd(value, integer.productIdentity),
        backward: (value: number) =>
          integer.wrappingSub(value, integer.productIdentity),
        distance: numberStep.distance,
        by: (value: number, count: number) =>
          integerBy(integer, value, count, Number),
        positional: true,
      };
    return new RangeInclusiveImpl(start, end, step);
  }
  if (typeof start === "bigint" && typeof end === "bigint") {
    const step = integer === undefined || !isBigintIntegerStep(integer)
      ? bigintStep
      : {
        forward: (value: bigint) =>
          integer.wrappingAdd(value, integer.productIdentity),
        backward: (value: bigint) =>
          integer.wrappingSub(value, integer.productIdentity),
        distance: bigintStep.distance,
        by: (value: bigint, count: number) =>
          integerBy(integer, value, count, (exact) => exact),
        positional: true,
      };
    return new RangeInclusiveImpl(start, end, step);
  }
  return new RangeInclusiveImpl(start, end, hybridStep(integer));
}

export function numericRangeFrom(
  start: number,
  maximum: number,
): RangeFrom<number>;
export function numericRangeFrom(
  start: bigint,
  maximum: bigint,
): RangeFrom<bigint>;
export function numericRangeFrom(
  start: RangeValue,
  maximum: RangeValue,
): RangeFrom<RangeValue>;
export function numericRangeFrom(
  start: RangeValue,
  maximum: RangeValue,
): RangeFrom<RangeValue> {
  if (typeof start === "number" && typeof maximum === "number") {
    return new RangeFromImpl(
      start,
      maximum,
      (value) => value + 1,
      "attempt to add with overflow",
    );
  }
  if (typeof start === "bigint" && typeof maximum === "bigint") {
    return new RangeFromImpl(
      start,
      maximum,
      (value) => value + 1n,
      "attempt to add with overflow",
    );
  }
  return new RangeFromImpl(
    start,
    maximum,
    hybridStep().forward,
    "attempt to add with overflow",
  );
}

export * from "./range_records.ts";
