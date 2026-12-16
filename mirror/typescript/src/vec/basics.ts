import type { Clone, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { indexRef } from "../lang/ref.ts";
import { FORMATTED, panic, unwinding, withCleanup } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	DEDUP_BY_FIRST_CALLED,
	DEDUP_BY_REST_CALLED,
	SLICE_EXTEND_FROM_SLICE_CLONE,
	VEC_CLONE_ELEMENT,
	VEC_DEDUP_BY_KEY_EQ,
	VEC_DEDUP_EQ,
	VEC_DRAIN_RANGE,
	VEC_EXTEND_NEXT,
	VEC_EXTEND_SIZE_HINT,
	VEC_EXTEND_WITH_CLONE,
	VEC_SWAP_REMOVE,
} from "../lang/std-locations.ts";
import { at } from "../lang/tracked.ts";
import { cloneEach, dropEach } from "./element.ts";
import { type ArrayIter, ByRefIter, isPresent, Iter, type SpliceIter } from "../iter/iter.ts";
import { collectVec } from "../iter/collect.ts";
import { bufferOf, capacityOverflow, full, grownByOne, layoutOf, made, moved, reserved } from "./capacity.ts";
import { consume } from "../iter/consume.ts";
import { forEach } from "../iter/consumers.ts";
import {
  arrayOf,
  checked,
  length,
  type Slice,
} from "./indexing.ts";
import { of, splice as spliceIter } from "../iter/sources.ts";
import { type SliceRange, sliceRange } from "../slice/range.ts";

export function checkIndex<T>(values: Slice<T>, index: number): undefined {
  checked(values, index);
}

export function newVec<T>(): T[] {
  return [];
}

export function from<T>(values: Iterable<T>): T[] {
  return Array.from(values);
}

export function fromStringBytes(value: string): number[] {
  return Array.from(new TextEncoder().encode(value));
}

export function len<T>(values: Slice<T>): number {
  return length(values);
}

export function isEmpty<T>(values: Slice<T>): boolean {
  return length(values) === 0;
}

export function push<T>(values: T[], value: T): undefined {
  grownByOne(values);
  values.push(value);
}

export function pop<T>(values: T[]): Option<T> {
  if (values.length === 0) return null;
  const value = checked(values, values.length - 1);
  values.length -= 1;
  return some(value);
}

export function insert<T>(values: T[], index: number, value: T, at?: Location): undefined {
  if (index < 0 || index > values.length) {
    panic(
      `insertion index (is ${index}) should be <= len (is ${values.length})`,
      FORMATTED,
      "report",
      at,
    );
  }
  grownByOne(values);
  values.splice(index, 0, value);
}

export function remove<T>(values: T[], index: number, at?: Location): T {
  if (index < 0 || index >= values.length) {
    panic(
      `removal index (is ${index}) should be < len (is ${values.length})`,
      FORMATTED,
      "report",
      at,
    );
  }
  const removed = checked(values, index);
  values.splice(index, 1);
  return removed;
}

export function swapRemove<T>(values: T[], index: number): T {
  if (index < 0 || index >= values.length) {
    panic(
      `swap_remove index (is ${index}) should be < len (is ${values.length})`,
      FORMATTED,
      "report",
      stdAt(VEC_SWAP_REMOVE),
    );
  }
  const removed = checked(values, index);
  const last = checked(values, values.length - 1);
  values.length -= 1;
  if (index < values.length) values[index] = last;
  return removed;
}

export function truncate<T>(
  values: T[],
  newLength: number,
  dropValue?: (value: T) => void,
): undefined {
  if (newLength >= values.length) return undefined;
  if (dropValue === undefined) {
    values.length = Math.max(0, newLength);
    return undefined;
  }
  for (const value of values.splice(Math.max(0, newLength))) dropValue(value);
}

export function clear<T>(
  values: T[],
  dropValue?: (value: T) => void,
): undefined {
  truncate(values, 0, dropValue);
}

/**
 * `Vec::extend`: a `TrustedLen` iterator reserved for by its upper bound, any other pushed one
 * by one, its hint asked wherever the vector fills, as `extend_desugared` asks it.
 */
export function extend<T>(values: T[], iterable: Iterable<T>): undefined {
  if (!(iterable instanceof Iter)) return consume(iterable, (value) => push(values, value));
  if (iterable.trustedLen) {
    const upper = iterable.sizeHint()[1];
    if (!isPresent(upper)) capacityOverflow();
    reserved(values, unwrapSome(upper));
    // `extend_trusted` writes each item as `for_each` hands it, which folds the iterator.
    return forEach(iterable, (value) => {
      values.push(value);
    });
  }
  return consume(iterable, (value) => {
    if (full(values)) reserved(values, iterable.sizeHint(stdAt(VEC_EXTEND_SIZE_HINT))[0] + 1);
    values.push(value);
  }, undefined, VEC_EXTEND_NEXT);
}

export function extendFromSlice<T>(
  values: T[],
  extra: Slice<T>,
  clone?: Clone<T>,
): undefined {
  reserved(values, length(extra));
  for (const value of extra) {
    values.push(clone === undefined ? value : clone.clone(value, stdAt(SLICE_EXTEND_FROM_SLICE_CLONE)));
  }
}

export function append<T>(values: T[], other: T[]): undefined {
  reserved(values, other.length);
  values.push(...other);
  other.length = 0;
}

/**
 * Keeps the values `predicate` accepts, in place. When it panics, the vector is left whole, as
 * Rust's leaves it: what was kept, then the value being tested and every one after it.
 */
export function retain<T>(
  values: T[],
  predicate: (value: T) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  let output = 0;
  let index = 0;
  try {
    for (; index < values.length; index += 1) {
      const value = checked(values, index);
      if (predicate(value)) {
        values[output] = value;
        output += 1;
      } else dropValue?.(value);
    }
  } catch (error) {
    values.splice(output, index - output);
    throw error;
  }
  values.length = output;
}

export function retainMut<T>(
  values: T[],
  predicate: (value: Ref<T>) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  let index = 0;
  while (index < values.length) {
    const place = indexRef(values, index);
    if (predicate(place)) index += 1;
    else {
      const removed = values.splice(index, 1)[0];
      if (removed !== undefined) dropValue?.(removed);
    }
  }
}

export function retainMutObjects<T extends object>(
  values: T[],
  predicate: (value: T) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  retain(values, predicate, dropValue);
}

export function dedup<T>(
  values: T[],
  eq: PartialEq<T>,
  dropValue?: (value: T) => void,
): undefined {
  dedupBy(values, (left, right) => eq.eq(left.v, right.v, stdAt(VEC_DEDUP_EQ)), dropValue);
}

export function dedupBy<T>(
  values: T[],
  sameBucket: (left: Ref<T>, right: Ref<T>) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  // Rust's finds the first duplicate in one loop and moves what follows it in another.
  let compared = at(sameBucket, DEDUP_BY_FIRST_CALLED);
  let index = 1;
  while (index < values.length) {
    if (compared(indexRef(values, index), indexRef(values, index - 1))) {
      compared = at(sameBucket, DEDUP_BY_REST_CALLED);
      const removed = values.splice(index, 1)[0];
      if (removed !== undefined) dropValue?.(removed);
    } else index += 1;
  }
}

export function dedupByObjects<T extends object>(
  values: T[],
  sameBucket: (left: T, right: T) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  let index = 1;
  while (index < values.length) {
    if (sameBucket(checked(values, index), checked(values, index - 1))) {
      const removed = values.splice(index, 1)[0];
      if (removed !== undefined) dropValue?.(removed);
    } else index += 1;
  }
}

/**
 * Whether the keys of `left` and `right` are equal. The keys are temporaries of the comparison,
 * dropped as it ends, the later one made first, however it ends.
 */
function sameKey<T, K>(
  left: T,
  right: T,
  key: (value: T) => K,
  eq: PartialEq<K>,
  dropKey: ((key: K) => void) | undefined,
): boolean {
  const leftKey = key(left);
  return withCleanup(() => {
    const rightKey = key(right);
    return withCleanup(() => eq.eq(leftKey, rightKey, stdAt(VEC_DEDUP_BY_KEY_EQ)), () => dropKey?.(rightKey));
  }, () => dropKey?.(leftKey));
}

export function dedupByKey<T, K>(
  values: T[],
  key: (value: Ref<T>) => K,
  eq: PartialEq<K>,
  dropValue?: (value: T) => void,
  dropKey?: (key: K) => void,
): undefined {
  dedupBy(values, (left, right) => sameKey(left, right, key, eq, dropKey), dropValue);
}

export function dedupByKeyObjects<T extends object, K>(
  values: T[],
  key: (value: T) => K,
  eq: PartialEq<K>,
  dropValue?: (value: T) => void,
  dropKey?: (key: K) => void,
): undefined {
  dedupByObjects(values, (left, right) => sameKey(left, right, key, eq, dropKey), dropValue);
}

export function drain<T>(
  values: T[],
  range: SliceRange,
  dropValue?: (value: T) => void,
): ArrayIter<T> {
  const [start, end] = sliceRange(range, values.length, stdAt(VEC_DRAIN_RANGE));
  return of(values.splice(start, end - start), dropValue);
}

export function splice<T>(
  values: T[],
  range: SliceRange,
  replacements: Iterable<T>,
  dropValue?: (value: T) => void,
): SpliceIter<T> {
  const [start, end] = sliceRange(range, values.length, stdAt(VEC_DRAIN_RANGE));
  const removed = values.splice(start, end - start);
  return spliceIter(removed, () => placeSpliced(values, start, end - start, replacements, dropValue), dropValue);
}

/**
 * `Splice::drop` once the drained elements are gone: the replacements put into the places they
 * left, then into as many more as the replacements' hint says are left, reserved as `move_tail`
 * reserves them, then the rest gathered and put in at once; past the end as `extend` puts them.
 * A panic leaves what was placed, and drops the replacements as it unwinds.
 */
function placeSpliced<T>(
  values: T[],
  start: number,
  taken: number,
  replacements: Iterable<T>,
  dropValue?: (value: T) => void,
): undefined {
  const replacing = replacements instanceof Iter ? replacements : of(Array.from(replacements));
  let position = start;
  let gap = taken;
  const fill = (): boolean => {
    while (gap > 0) {
      const item = replacing.next();
      if (!isPresent(item)) return false;
      values.splice(position, 0, unwrapSome(item));
      position += 1;
      gap -= 1;
    }
    return true;
  };
  const moveTail = (additional: number): undefined => {
    reserved(values, additional);
    gap = additional;
    return undefined;
  };
  try {
    if (position === values.length) {
      extend(values, new ByRefIter(replacing));
    } else if (fill()) {
      const lower = replacing.sizeHint()[0];
      if (lower > 0) moveTail(lower);
      if (lower === 0 || fill()) {
        const collected = collectVec(new ByRefIter(replacing), dropValue, layoutOf(values));
        if (collected.length > 0) {
          moveTail(collected.length);
          values.splice(position, 0, ...collected);
        }
      }
    }
  } catch (error) {
    unwinding(error, () => replacing.drop());
    throw error;
  }
  replacing.drop();
  return undefined;
}

export function splitOff<T>(values: T[], atIndex: number, at?: Location): T[] {
  if (atIndex > values.length) {
    panic(
      `\`at\` split index (is ${atIndex}) should be <= len (is ${values.length})`,
      FORMATTED,
      "report",
      at,
    );
  }
  // Split at its start, the vector hands its buffer over and takes one of the same room.
  if (atIndex === 0) {
    const room = bufferOf(values)?.cap ?? 0;
    const taken = moved(values, values.splice(0));
    made(values, layoutOf(taken), room);
    return taken;
  }
  return made(values.splice(atIndex), layoutOf(values));
}

export function resize<T>(
  values: T[],
  newLength: number,
  value: T,
  clone?: Clone<T>,
  dropValue?: (value: T) => void,
): undefined {
  if (newLength < values.length) {
    truncate(values, newLength, dropValue);
    dropValue?.(value);
  } else {
    reserved(values, newLength - values.length);
    // A clone that panics drops the value; the clones already made stay in the vector.
    try {
      while (values.length + 1 < newLength) {
        values.push(clone === undefined ? value : clone.clone(value, stdAt(VEC_EXTEND_WITH_CLONE)));
      }
    } catch (error) {
      unwinding(error, () => dropValue?.(value));
      throw error;
    }
    if (values.length < newLength) values.push(value);
  }
}

export function resizeWith<T>(
  values: T[],
  newLength: number,
  makeValue: () => T,
  dropValue?: (value: T) => void,
): undefined {
  if (newLength < values.length) {
    truncate(values, newLength, dropValue);
    return;
  }
  reserved(values, newLength - values.length);
  while (values.length < newLength) values.push(makeValue());
}

/**
 * `vec![value; count]`: clones of `value`, then `value`. A clone that panics drops `value`, then
 * the clones already made.
 */
export function fromElem<T>(value: T, count: number, clone: Clone<T>, dropValue?: (value: T) => void): T[] {
  const values: T[] = [];
  try {
    while (values.length + 1 < count) values.push(clone.clone(value, stdAt(VEC_EXTEND_WITH_CLONE)));
  } catch (error) {
    unwinding(error, () => withCleanup(() => dropValue?.(value), () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
    }));
    throw error;
  }
  if (count !== 0) values.push(value);
  else dropValue?.(value);
  return values;
}

/**
 * `array::from_fn`: `make` called at each index from zero, in order. A call that panics drops the
 * elements made before it, in order, as the guard of `from_fn` does.
 */
export function fromFn<T>(count: number, make: (index: number) => T, dropValue?: (value: T) => void): T[] {
  const values: T[] = [];
  try {
    for (let index = 0; index < count; index += 1) values.push(make(index));
  } catch (error) {
    unwinding(error, () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
    });
    throw error;
  }
  return values;
}

/** The elements cloned in order, each clone called at `site`; a clone that panics drops the clones already made. */
export function toVec<T>(
  values: Slice<T>,
  clone?: Clone<T>,
  dropValue?: (value: T) => void,
  site: Location = stdAt(VEC_CLONE_ELEMENT),
): T[] {
  const array = arrayOf(values);
  return clone === undefined ? [...array] : cloneEach(array, (value) => clone.clone(value, site), dropValue);
}

export function repeat<T>(
  values: Slice<T>,
  count: number,
  clone?: Clone<T>,
): T[] {
  const result: T[] = [];
  for (let iteration = 0; iteration < count; iteration += 1) {
    extendFromSlice(result, arrayOf(values), clone);
  }
  return result;
}
