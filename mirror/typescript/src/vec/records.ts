import { cloneEach } from "./element.ts";
import type {
  Clone,
  Debug,
  Default,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Ordering } from "../cmp/index.ts";
import { checked } from "./indexing.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../fmt/builders.ts";
import { writeLengthPrefix as writeLengthPrefixHasher } from "../hash/hash.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { layoutOf, made } from "./capacity.ts";

function lexCmp<T>(
  left: readonly T[],
  right: readonly T[],
  compare: (left: T, right: T) => Ordering,
): Ordering {
  const common = Math.min(left.length, right.length);
  for (let index = 0; index < common; index += 1) {
    const leftValue = checked(Array.from(left), index);
    const rightValue = checked(Array.from(right), index);
    const ordering = compare(leftValue, rightValue);
    if (ordering !== "Equal") return ordering;
  }
  return left.length < right.length
    ? "Less"
    : left.length > right.length
    ? "Greater"
    : "Equal";
}

export function map<T, U>(values: readonly T[], mapper: (value: T) => U): U[] {
  return values.map(mapper);
}

export function PartialEq<T, U = T>(element: PartialEq<T, U>): PartialEq<T[], U[]> {
  return {
    eq: (left, right) =>
      left.length === right.length &&
      left.every((value, index) => element.eq(value, checked(right, index))),
  };
}

export function PartialOrd<T>(element: PartialOrd<T>): PartialOrd<T[]> {
  return {
    partialCmp: (left, right) => {
      const common = Math.min(left.length, right.length);
      for (let index = 0; index < common; index += 1) {
        const ordering = element.partialCmp(
          checked(left, index),
          checked(right, index),
          stdLocations().slices.slicePartialCompareElement,
        );
        if (ordering === null || ordering !== "Equal") return ordering;
      }
      return left.length < right.length
        ? "Less"
        : left.length > right.length
        ? "Greater"
        : "Equal";
    },
  };
}

export function Ord<T>(element: Ord<T>): Ord<T[]> {
  return { cmp: (left, right) => lexCmp(left, right, element.cmp) };
}

export function Hash<T>(element: Hash<T>): Hash<T[]> {
  return {
    hash: (values, state: Hasher) => {
      writeLengthPrefixHasher(state, values.length);
      if (element.hashSlice) return element.hashSlice(values, state);
      for (const value of values) element.hash(value, state);
      return undefined;
    },
  };
}

/** Each element cloned in order; a clone that panics drops the clones already made. */
/** A clone has room for exactly what it holds, as `to_vec` makes it. */
export function Clone<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<T[]> {
  return {
    clone: (values) => made(cloneEach(values, (value) => element.clone(value), dropElement), layoutOf(values)),
  };
}

export function Debug<T>(element: Debug<T>): Debug<T[]> {
  return {
    fmt: (values, formatter: Formatter) => {
      const builder = debugListFormatter(formatter);
      entriesDebugList(builder, values, element);
      finishDebugList(builder);
    },
  };
}

/** `Vec::default`, which grows by `layout`, where the code that asked for it handed one. */
export function Default<T>(layout?: SortLayout): Default<T[]> {
  return { default: () => made([], layout, 0) };
}
