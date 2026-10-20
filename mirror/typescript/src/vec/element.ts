import { unwinding } from "../lang/panic.ts";

/**
 * Whether `values` has an element at `index`. Indexing an array types the element as possibly
 * missing; this is the test that it is there, so one element is read in constant time.
 */
export function hasElement<T>(
  values: readonly T[],
  index: number,
  element: T | undefined,
): element is T {
  return index in values;
}

/**
 * Drops each of `values` in order, as Rust drops the elements of a collection: when one
 * destructor panics, the rest are still dropped while the panic unwinds.
 */
export function dropEach<T>(values: Iterable<T>, drop: (value: T) => void): void {
  const iterator = values[Symbol.iterator]();
  for (let step = iterator.next(); step.done !== true; step = iterator.next()) {
    const value = step.value;
    try {
      drop(value);
    } catch (error) {
      unwinding(error, () => {
        for (let rest = iterator.next(); rest.done !== true; rest = iterator.next()) drop(rest.value);
      });
      throw error;
    }
  }
}

/**
 * Clones each of `values` in order. When a clone panics, the clones already made are dropped,
 * in order, as Rust's guard around a cloning loop drops them.
 */
export function cloneEach<T>(values: Iterable<T>, clone: (value: T) => T, dropValue?: (value: T) => void): T[] {
  const made: T[] = [];
  try {
    for (const value of values) made.push(clone(value));
  } catch (error) {
    unwinding(error, () => {
      if (dropValue !== undefined) dropEach(made, dropValue);
    });
    throw error;
  }
  return made;
}

