import type { Clone } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { ArrayIter, FromFnIter, Iter, IterableIter, RecordIter, RepeatIter, RepeatNIter, SpliceIter, SuccessorsIter, type DoubleEndedIter, type IteratorRecord } from "./iter.ts";

export function from<T>(iterable: Iterable<T>): Iter<T> {
  if (iterable instanceof Iter) return iterable;
  if (Array.isArray(iterable)) return new ArrayIter(iterable);
  return new IterableIter(iterable[Symbol.iterator]());
}

export function of<T>(values: readonly T[], dropValue?: (value: T) => void): Iter<T> & DoubleEndedIter<T> {
  return new ArrayIter(values, dropValue);
}

export function splice<T>(values: T[], start: number, removed: T[], replacements: Iterable<T>, dropValue?: (value: T) => void): Iter<T> {
  return new SpliceIter(values, start, removed, replacements, dropValue);
}

export function once<T>(value: T): Iter<T> & DoubleEndedIter<T> {
  return new ArrayIter([value]);
}

export function repeat<T>(value: T, cloneRecord: Clone<T>): Iter<T> {
  return new RepeatIter(value, cloneRecord);
}

export function empty<T>(): Iter<T> & DoubleEndedIter<T> {
  return new ArrayIter([]);
}

export function successors<T>(first: Option<T>, successor: (value: T) => Option<T>): Iter<T> {
  return new SuccessorsIter(first, successor);
}

export function fromFn<T>(next: () => Option<T>): Iter<T> {
  return new FromFnIter(next);
}

export function fromRecord<I, T>(iterator: I, record: IteratorRecord<I, T>, dropIterator?: (iterator: I) => void): Iter<T> {
  return new RecordIter(iterator, record, dropIterator);
}

export function repeatN<T>(value: T, amount: number, cloneRecord: Clone<T>, dropValue?: (value: T) => void): Iter<T> {
  return new RepeatNIter(value, amount, cloneRecord, dropValue);
}
