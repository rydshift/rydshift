import { cloneEach, dropEach } from "./element.ts";
import { unwinding } from "../lang/panic.ts";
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
import type { Ordering } from "../cmp/cmp.ts";
import { checked, type Slice } from "./indexing.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../fmt/builders.ts";
import { writeLengthPrefix as writeLengthPrefixHasher } from "../hash/hash.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	PARTIAL_EQ_NE_EQ,
	SLICE_NE_ELEMENT,
	SLICE_PARTIAL_COMPARE_ELEMENT,
	VEC_CLONE_ELEMENT,
} from "../lang/std-locations.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { layoutOf, made } from "./capacity.ts";
import type { Location } from "../lang/location.ts";
import type { SliceMut } from "./slice-mut.ts";

function lexCmp<T>(
  left: Slice<T>,
  right: Slice<T>,
  compare: (left: T, right: T) => Ordering,
): Ordering {
  const common = Math.min(left.length, right.length);
  for (let index = 0; index < common; index += 1) {
    const ordering = compare(checked(left, index), checked(right, index));
    if (ordering !== "Equal") return ordering;
  }
  return left.length < right.length
    ? "Less"
    : left.length > right.length
    ? "Greater"
    : "Equal";
}

/**
 * `array::map`: each value moved into `mapper` in order. A panic of it drops what it made so far, then the values it
 * had not reached, as Rust's guard and the rest of its iterator do.
 */
export function map<T, U>(
  values: T[],
  mapper: (value: T) => U,
  dropValue?: (value: T) => void,
  dropMade?: (value: U) => void,
): U[] {
  const made: U[] = [];
  let index = 0;
  try {
    for (; index < values.length; index += 1) made.push(mapper(checked(values, index)));
  } catch (error) {
    unwinding(error, () => {
      if (dropMade !== undefined) dropEach(made, dropMade);
      if (dropValue !== undefined) dropEach(values.slice(index + 1), dropValue);
    });
    throw error;
  }
  return made;
}

/** A slice's, an array's or a vector's `==`, of either form a slice is held in. */
export function PartialEq<T, U = T>(
  element: PartialEq<T, U>,
  site: Location = stdAt(SLICE_NE_ELEMENT),
): PartialEq<Slice<T>, Slice<U>> {
  return {
    eq: (left, right) => {
      if (left.length !== right.length) return false;
      for (let index = 0; index < left.length; index += 1) {
        const value = checked(left, index);
        const other = checked(right, index);
        const differs = element.ne === undefined
          ? !element.eq(value, other, stdAt(PARTIAL_EQ_NE_EQ))
          : element.ne(value, other, site);
        if (differs) return false;
      }
      return true;
    },
  };
}

export function PartialOrd<T>(element: PartialOrd<T>): PartialOrd<Slice<T>> {
  return {
    partialCmp: (left, right) => {
      const common = Math.min(left.length, right.length);
      for (let index = 0; index < common; index += 1) {
        const ordering = element.partialCmp(
          checked(left, index),
          checked(right, index),
          stdAt(SLICE_PARTIAL_COMPARE_ELEMENT),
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

export function Ord<T>(element: Ord<T>): Ord<Slice<T>> {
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
export function Clone<T>(element: Clone<T>, dropElement?: (value: T) => void, site: Location = stdAt(VEC_CLONE_ELEMENT)): Clone<T[]> {
  return {
    clone: (values) => made(cloneEach(values, (value) => element.clone(value, site), dropElement), layoutOf(values)),
  };
}

export function Debug<T>(element: Debug<T>): Debug<T[] | SliceMut<T>> {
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

/** An array's default, making each element in order and dropping those made before a panic. */
export function ArrayDefault<T>(element: Default<T>, length: number, dropElement?: (value: T) => void): Default<T[]> {
  return {
    default: () => {
      const values: T[] = [];
      try {
        for (let index = 0; index < length; index += 1) values.push(element.default());
      } catch (error) {
        // What was made drops in the reverse of the order it was made, as Rust's does.
        unwinding(error, () => {
          if (dropElement !== undefined) dropEach(values.slice().reverse(), dropElement);
        });
        throw error;
      }
      return values;
    },
  };
}
