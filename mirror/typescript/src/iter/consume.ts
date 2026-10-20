// What takes an `impl IntoIterator` and consumes it: an `extend`, and a formatter's `entries`.

import { unwinding } from "../lang/panic.ts";
import { Iter } from "./iter.ts";

/**
 * Hands `each` every value `values` gives, after `start`. An iterator it is handed is its own,
 * dropped once it has given them all, or as a panic unwinds out of either.
 */
export function consume<T>(values: Iterable<T>, each: (value: T) => void, start?: () => void): undefined {
  try {
    start?.();
    for (const value of values) each(value);
  } catch (error) {
    if (values instanceof Iter) unwinding(error, () => values.drop());
    throw error;
  }
  if (values instanceof Iter) values.drop();
  return undefined;
}
