import { cloneEach, dropEach } from "./element.ts";
import { cloneIntoSlice, copyIntoSlice } from "../borrow/clone-into.ts";
import { placed, replacedByClone } from "../mem/clone-from.ts";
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
import { checked, cloneFromSlice, type Slice } from "./indexing.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../fmt/builders.ts";
import { writeLengthPrefix as writeLengthPrefixHasher } from "../hash/hash.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	ARRAY_CLONE_ELEMENT,
	ARRAY_CLONE_FROM_ELEMENT,
	BOX_SLICE_CLONE_FROM_ELEMENT,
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

/** A record of what compares by its elements, which says nothing of which of two it gives back. */
export function Ord<T>(element: Ord<T>): Pick<Ord<Slice<T>>, "cmp"> {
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

/** `Clone` of a vector: its `clone_from` Rust's, the `clone_into` of the source's elements. */
export function CloneVec<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<T[]> {
  return {
    ...Clone(element, dropElement),
    cloneFrom: (target, source) => cloneIntoSlice(element, source, target, dropElement),
  };
}

/** `Clone` of an array: its `clone_from` Rust's, `clone_from_slice`, each element's in place. */
export function CloneArray<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<T[]> {
  return {
    ...Clone(element, dropElement, stdAt(ARRAY_CLONE_ELEMENT)),
    cloneFrom: (target, source) =>
      cloneFromSlice(placed(target), source, element, dropElement, stdAt(ARRAY_CLONE_FROM_ELEMENT)),
  };
}

/**
 * `Clone` of an array of elements that are `Copy`, which the library's specializations copy
 * without their `clone`, by `copy` where a copy is not the value itself.
 */
export function CloneArrayCopies<T>(copy?: (value: T) => T): Clone<T[]> {
  const copied = (values: readonly T[]): T[] => copy === undefined ? [...values] : values.map(copy);
  return {
    clone: (values) => made(copied(values), layoutOf(values)),
    cloneFrom: (target, source) => {
      const values = placed(target);
      copied(source).forEach((value, index) => {
        values[index] = value;
      });
      return undefined;
    },
  };
}

/**
 * `Clone` of a boxed slice, its `to_vec`: its `clone_from` Rust's, of the source's length each
 * element's in place, otherwise the clone written over the place and its elements dropped.
 */
export function CloneBoxedSlice<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<T[]> {
  const record = Clone(element, dropElement);
  return {
    ...record,
    cloneFrom: (target, source) => {
      const values = placed(target);
      if (values.length === source.length) {
        return cloneFromSlice(values, source, element, dropElement, stdAt(BOX_SLICE_CLONE_FROM_ELEMENT));
      }
      return replacedByClone(record, target, source, (replaced: T[]) => {
        if (dropElement !== undefined) dropEach(replaced, dropElement);
      });
    },
  };
}

/**
 * `Clone` of a vector of elements that are `Copy`, whose `clone_from` copies them, by `copy`
 * where a copy is not the value itself.
 */
export function CloneCopies<T>(element: Clone<T>, copy?: (value: T) => T): Clone<T[]> {
  return {
    ...Clone(element),
    cloneFrom: (target, source) => copyIntoSlice(source, target, copy),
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
