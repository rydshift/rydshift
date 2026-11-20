// What takes an `impl IntoIterator` and consumes it: an `extend`, and a formatter's `entries`.

import { unwinding } from "../lang/panic.ts";
import { stdAt, type StdSite } from "../lang/std-site.ts";
import { unwrapSome } from "../option/option.ts";
import { forEach } from "./consumers.ts";
import { isPresent, Iter } from "./iter.ts";

/**
 * Hands `each` every value `values` gives, after `start`. An iterator it is handed is its own,
 * dropped once it has given them all, or as a panic unwinds out of either.
 */
export function consume<T>(values: Iterable<T>, each: (value: T) => void, start?: () => void, site?: StdSite): undefined {
  try {
    start?.();
    if (values instanceof Iter && site !== undefined) {
      // Stepped where the standard library steps it, which an impl's own `next` that tracks its caller reports.
      for (let value = values.next(site); isPresent(value); value = values.next(site)) each(unwrapSome(value));
    } else {
      for (const value of values) each(value);
    }
  } catch (error) {
    if (values instanceof Iter) unwinding(error, () => values.drop());
    throw error;
  }
  if (values instanceof Iter) values.drop();
  return undefined;
}

/**
 * Hands `each` every value `values` gives, as the library's `for_each` of what it is handed: an
 * iterator's own, handed `site`, or Rust's default, a fold that drops it.
 */
export function consumeForEach<T>(values: Iterable<T>, each: (value: T) => void, site: StdSite): undefined {
  if (values instanceof Iter) return forEach(values, each, stdAt(site));
  for (const value of values) each(value);
  return undefined;
}
