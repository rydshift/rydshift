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
