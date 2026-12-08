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

/**
 * A record another refers to before it is made, as the records of impls that reach one another
 * are: held, but not read, until `fill` gives it what it is made of.
 */
export function unfilled<Record extends object>(): Record {
  const record: Record = Object.create(Object.prototype);
  return record;
}

/** Gives `record`, made by `unfilled`, the members of `made`. */
export function fill<Record extends object>(record: Record, made: Record): void {
  Object.defineProperties(record, Object.getOwnPropertyDescriptors(made));
}
