/**
 * The record `make` makes of itself: an impl's record that a record it holds refers back to, as
 * the record of a supertrait reaches the blanket impl bounded by its subtrait. `make` is handed
 * the record before it is filled, which it may hold but not read until `make` returns.
 */
export function knot<Record extends object>(make: (itself: Record) => Record): Record {
  const itself: Record = Object.create(Object.prototype);
  Object.defineProperties(itself, Object.getOwnPropertyDescriptors(make(itself)));
  return itself;
}
