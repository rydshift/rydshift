import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { writeStr as writeStrFormatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import { writeU8 as writeU8Hasher } from "../hash/hash.ts";
import { lessOrEqual, lessThan } from "../cmp/cmp.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	RANGE_CLONE_END,
	RANGE_CLONE_START,
	RANGE_EQ_END,
	RANGE_EQ_START,
	RANGE_FROM_CLONE_START,
	RANGE_FROM_EQ_START,
	RANGE_INCLUSIVE_CLONE_END,
	RANGE_INCLUSIVE_CLONE_START,
	RANGE_INCLUSIVE_EQ_END,
	RANGE_INCLUSIVE_EQ_START,
	RANGE_TO_CLONE_END,
	RANGE_TO_EQ_END,
	RANGE_TO_INCLUSIVE_CLONE_END,
	RANGE_TO_INCLUSIVE_EQ_END,
} from "../lang/std-locations.ts";
import type {
  Clone,
  Debug,
  Default,
  Hash,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import { CHAR_MAX, charStep } from "../iter/step.ts";
import { RangeRangeBounds, traitContains } from "./bound.ts";
import type {
  Range,
  RangeFrom,
  RangeFull,
  RangeInclusive,
  RangeTo,
  RangeToInclusive,
} from "./range-types.ts";
import {
  type RangeBounds,
  RangeFromImpl,
  RangeFullImpl,
  RangeImpl,
  RangeInclusiveImpl,
  RangeToImpl,
  RangeToInclusiveImpl,
  type RangeValue,
} from "./range.ts";

/** `contains`, which Rust's ranges take from `RangeBounds`: the start, then the end, by `le` and `lt`. */
export function containsWith<T>(
  range: RangeBounds<T>,
  value: T,
  order: PartialOrd<T>,
): boolean {
  return traitContains(range, RangeRangeBounds<T>(), value, order, order);
}
function atMost<T>(left: T, right: T, order: PartialOrd<T>): boolean {
  return lessOrEqual(order, left, right);
}
function below<T>(left: T, right: T, order: PartialOrd<T>): boolean {
  return lessThan(order, left, right);
}
export function isEmptyWith<T>(
  range: RangeBounds<T>,
  order: PartialOrd<T>,
): boolean {
  if (range.start === null || range.end === null) return false;
  return range.exhausted ||
    !(range.inclusive
      ? atMost(range.start, range.end, order)
      : below(range.start, range.end, order));
}
export function contains<T extends RangeValue>(
  range: RangeBounds<T>,
  value: T,
): boolean {
  if (range.exhausted) return false;
  const afterStart = range.start === null || range.start <= value;
  const beforeEnd = range.end === null ||
    (range.inclusive ? value <= range.end : value < range.end);
  return afterStart && beforeEnd;
}
export function isEmpty<T extends RangeValue>(range: RangeBounds<T>): boolean {
  if (range.start === null || range.end === null) return false;
  return range.exhausted ||
    (range.inclusive
      ? !(range.start <= range.end)
      : !(range.start < range.end));
}
function hashBound<T>(value: T, record: Hash<T>, state: Hasher): undefined {
  record.hash(value, state);
  return undefined;
}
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

export function charsRange(start: string, end: string): Range<string> {
  return new RangeImpl(start, end, charStep);
}

export function boundsRange<T>(start: T, end: T): Range<T> {
  return new RangeImpl(start, end, null);
}

export function PartialEqRange<T>(element: PartialEq<T>): PartialEq<Range<T>> {
  return {
    eq: (left, right) =>
      element.eq(
        left.start,
        right.start,
        stdAt(RANGE_EQ_START),
      ) && element.eq(left.end, right.end, stdAt(RANGE_EQ_END)),
  };
}

export function CloneRange<T>(element: Clone<T>): Clone<Range<T>> {
  return {
    clone: (value) =>
      value instanceof RangeImpl ? value.cloneWith(element) : new RangeImpl(
        element.clone(value.start, stdAt(RANGE_CLONE_START)),
        element.clone(value.end, stdAt(RANGE_CLONE_END)),
        null,
      ),
  };
}

export function HashRange<T>(element: Hash<T>): Hash<Range<T>> {
  return {
    hash: (value, state) => {
      hashBound(value.start, element, state);
      return hashBound(value.end, element, state);
    },
  };
}

export function DebugRange<T>(element: Debug<T>): Debug<Range<T>> {
  return {
    fmt: (value, formatter) =>
      debugBounds(formatter, value.start, value.end, false, false, element),
  };
}

export function DefaultRange<T>(element: Default<T>): Default<Range<T>> {
  return {
    default: () => new RangeImpl(element.default(), element.default(), null),
  };
}

export function charsRangeInclusive(
  start: string,
  end: string,
): RangeInclusive<string> {
  return new RangeInclusiveImpl(start, end, charStep);
}

export function boundsRangeInclusive<T>(start: T, end: T): RangeInclusive<T> {
  return new RangeInclusiveImpl(start, end, null);
}

export function startRangeInclusive<T>(range: RangeInclusive<T>): T {
  return range.start;
}

export function endRangeInclusive<T>(range: RangeInclusive<T>): T {
  return range.end;
}

export function intoInnerRangeInclusive<T>(range: RangeInclusive<T>): [T, T] {
  return [range.start, range.end];
}

export function PartialEqRangeInclusive<T>(
  element: PartialEq<T>,
): PartialEq<RangeInclusive<T>> {
  return {
    eq: (left, right) =>
      element.eq(
        left.start,
        right.start,
        stdAt(RANGE_INCLUSIVE_EQ_START),
      ) &&
      element.eq(
        left.end,
        right.end,
        stdAt(RANGE_INCLUSIVE_EQ_END),
      ) && left.exhausted === right.exhausted,
  };
}

export function CloneRangeInclusive<T>(
  element: Clone<T>,
): Clone<RangeInclusive<T>> {
  return {
    clone: (value) =>
      value instanceof RangeInclusiveImpl
        ? value.cloneWith(element)
        : new RangeInclusiveImpl(
          element.clone(
            value.start,
            stdAt(RANGE_INCLUSIVE_CLONE_START),
          ),
          element.clone(
            value.end,
            stdAt(RANGE_INCLUSIVE_CLONE_END),
          ),
          null,
          value.exhausted,
        ),
  };
}

export function HashRangeInclusive<T>(
  element: Hash<T>,
): Hash<RangeInclusive<T>> {
  return {
    hash: (value, state) => {
      hashBound(value.start, element, state);
      hashBound(value.end, element, state);
      writeU8Hasher(state, value.exhausted ? 1 : 0);
      return undefined;
    },
  };
}

export function DebugRangeInclusive<T>(
  element: Debug<T>,
): Debug<RangeInclusive<T>> {
  return {
    fmt: (value, formatter) =>
      debugBounds(
        formatter,
        value.start,
        value.end,
        true,
        value.exhausted,
        element,
      ),
  };
}

export function charsRangeFrom(start: string): RangeFrom<string> {
  return new RangeFromImpl(
    start,
    String.fromCodePoint(CHAR_MAX),
    charStep.forward,
    "overflow in `Step::forward`",
  );
}

export function boundsRangeFrom<T>(start: T): RangeFrom<T> {
  return new RangeFromImpl(
    start,
    undefined,
    null,
    "overflow in `Step::forward`",
  );
}

export function PartialEqRangeFrom<T>(
  element: PartialEq<T>,
): PartialEq<RangeFrom<T>> {
  return {
    eq: (left, right) =>
      element.eq(
        left.start,
        right.start,
        stdAt(RANGE_FROM_EQ_START),
      ),
  };
}

export function CloneRangeFrom<T>(element: Clone<T>): Clone<RangeFrom<T>> {
  return {
    clone: (value) =>
      value instanceof RangeFromImpl
        ? value.cloneWith(element)
        : new RangeFromImpl(
          element.clone(
            value.start,
            stdAt(RANGE_FROM_CLONE_START),
          ),
          undefined,
          null,
          "overflow in `Step::forward`",
        ),
  };
}

export function HashRangeFrom<T>(element: Hash<T>): Hash<RangeFrom<T>> {
  return { hash: (value, state) => hashBound(value.start, element, state) };
}

export function DebugRangeFrom<T>(element: Debug<T>): Debug<RangeFrom<T>> {
  return {
    fmt: (value, formatter) =>
      debugBounds(formatter, value.start, null, false, false, element),
  };
}

export function newRangeTo<T>(end: T): RangeTo<T> {
  return new RangeToImpl(end);
}

export function PartialEqRangeTo<T>(
  element: PartialEq<T>,
): PartialEq<RangeTo<T>> {
  return {
    eq: (left, right) =>
      element.eq(left.end, right.end, stdAt(RANGE_TO_EQ_END)),
  };
}

export function CloneRangeTo<T>(element: Clone<T>): Clone<RangeTo<T>> {
  return {
    clone: (value) =>
      new RangeToImpl(
        element.clone(value.end, stdAt(RANGE_TO_CLONE_END)),
      ),
  };
}

export function HashRangeTo<T>(element: Hash<T>): Hash<RangeTo<T>> {
  return { hash: (value, state) => hashBound(value.end, element, state) };
}

export function DebugRangeTo<T>(element: Debug<T>): Debug<RangeTo<T>> {
  return {
    fmt: (value, formatter) =>
      debugBounds(formatter, null, value.end, false, false, element),
  };
}

export function newRangeToInclusive<T>(end: T): RangeToInclusive<T> {
  return new RangeToInclusiveImpl(end);
}

export function PartialEqRangeToInclusive<T>(
  element: PartialEq<T>,
): PartialEq<RangeToInclusive<T>> {
  return {
    eq: (left, right) =>
      element.eq(
        left.end,
        right.end,
        stdAt(RANGE_TO_INCLUSIVE_EQ_END),
      ),
  };
}

export function CloneRangeToInclusive<T>(
  element: Clone<T>,
): Clone<RangeToInclusive<T>> {
  return {
    clone: (value) =>
      new RangeToInclusiveImpl(
        element.clone(
          value.end,
          stdAt(RANGE_TO_INCLUSIVE_CLONE_END),
        ),
      ),
  };
}

export function HashRangeToInclusive<T>(
  element: Hash<T>,
): Hash<RangeToInclusive<T>> {
  return { hash: (value, state) => hashBound(value.end, element, state) };
}

export function DebugRangeToInclusive<T>(
  element: Debug<T>,
): Debug<RangeToInclusive<T>> {
  return {
    fmt: (value, formatter) =>
      debugBounds(formatter, null, value.end, true, false, element),
  };
}

export function newRangeFull(): RangeFull {
  return new RangeFullImpl();
}

export const PartialEqRangeFull = {
  eq: (_left: RangeFull, _right: RangeFull) => true,
} satisfies PartialEq<RangeFull>;

export const CloneRangeFull = {
  clone: (_value: RangeFull): RangeFull => new RangeFullImpl(),
} satisfies Clone<RangeFull>;

export const HashRangeFull = {
  hash: (_value: RangeFull, _state: Hasher) => undefined,
} satisfies Hash<RangeFull>;

export const DebugRangeFull = {
  fmt: (_value: RangeFull, formatter: Formatter): FmtResult =>
    writeStrFormatter(formatter, ".."),
} satisfies Debug<RangeFull>;

export const DefaultRangeFull = {
  default: (): RangeFull => new RangeFullImpl(),
} satisfies Default<RangeFull>;
