import { narrow } from "../num/integer/crossing.ts";
import type { Clone } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { ArrayIter, BoxedIter, FromFnIter, UncountedIter, Iter, IterableIter, RecordIter, RepeatIter, RepeatNIter, SpliceIter, SuccessorsIter, type Access, type IteratorRecord } from "./iter.ts";

/**
 * `iterable` as an iterator. A collection handed over by value is owned by the iterator, which
 * drops what it has not yielded with `dropValue`; an iterator already owns what it holds.
 */
export function from<T>(iterable: Iterable<T>, dropValue?: (value: T) => void, reading?: Access): Iter<T> {
  if (iterable instanceof Iter) return iterable;
  if (Array.isArray(iterable)) return new ArrayIter(iterable, dropValue, reading);
  return new IterableIter(iterable[Symbol.iterator](), dropValue);
}

/** `values` as an iterator, which the standard library may read by position as `reading` says. */
export function of<T>(values: readonly T[], dropValue?: (value: T) => void, reading?: Access): ArrayIter<T> {
  return new ArrayIter(values, dropValue, reading);
}

/** `values` as an iterator whose size hint, as the Rust one it stands for, knows nothing. */
export function uncounted<T>(values: readonly T[], dropValue?: (value: T) => void): UncountedIter<T> {
  return new UncountedIter(values, dropValue);
}

export function splice<T>(removed: T[], place: () => undefined, dropValue?: (value: T) => void): SpliceIter<T> {
  return new SpliceIter(removed, place, dropValue);
}

export function once<T>(value: T): ArrayIter<T> {
  return new ArrayIter([value]);
}

export function repeat<T>(value: T, cloneRecord: Clone<T>, dropValue?: (value: T) => void): RepeatIter<T> {
  return new RepeatIter(value, cloneRecord, dropValue);
}

export function empty<T>(): ArrayIter<T> {
  return new ArrayIter<T>([]);
}

export function successors<T>(first: Option<T>, successor: (value: T) => Option<T>, dropValue?: (value: T) => void): SuccessorsIter<T> {
  return new SuccessorsIter(first, successor, dropValue);
}

/** A box of `source`, as Rust's `impl Iterator for Box<I>` steps it. */
export function boxed<T>(source: Iter<T>): BoxedIter<T> {
  return new BoxedIter(source);
}

export function fromFn<T>(next: () => Option<T>): FromFnIter<T> {
  return new FromFnIter(next);
}

/**
 * The record of `impl Iterator for Box<I>`, of `record`, `I`'s: a box is the value it holds, and
 * Rust's impl hands `next`, `size_hint`, `nth` and `last` to `I`'s, its other methods its
 * defaults over them, which never reach an override of `count` or `fold` of `I`'s.
 */
export function boxedRecord<I, T, P extends number | bigint>(record: IteratorRecord<I, T, P>): IteratorRecord<I, T, P> {
  return {
    next: (iterator) => record.next(iterator),
    sizeHint: record.sizeHint,
    nextBack: record.nextBack,
    len: record.len,
    last: record.last,
    nth: record.nth,
    Item_drop: record.Item_drop,
  };
}

export function fromRecord<I, T>(iterator: I, record: IteratorRecord<I, T>, dropIterator?: (iterator: I) => void): RecordIter<I, T> {
  return new RecordIter(iterator, record, dropIterator);
}

/**
 * `fromRecord`, for a program whose `usize` is a bigint: what its record's `size_hint` and
 * `len` give is counted in numbers here.
 */
export function fromRecordWide<I, T>(iterator: I, record: IteratorRecord<I, T, bigint>, dropIterator?: (iterator: I) => void): RecordIter<I, T> {
  const { sizeHint, len, count, last, nth, tryFold } = record;
  const own = record.fold?.bind(record);
  const counted: IteratorRecord<I, T> = {
    next: (target) => record.next(target),
    nextBack: record.nextBack,
    count: count === undefined ? undefined : (target) => narrow(count(target)),
    last,
    nth: nth === undefined ? undefined : (target, index) => nth(target, BigInt(index)),
    tryFold,
    ...(own === undefined
      ? {}
      : { fold: <A>(target: I, initial: A, folder: (accumulated: A, value: T) => A): A => own(target, initial, folder) }),
    sizeHint: sizeHint === undefined
      ? undefined
      : (target) => {
        const [lower, upper] = sizeHint(target);
        return [narrow(lower), upper === null ? null : narrow(upper)];
      },
    len: len === undefined ? undefined : (target) => narrow(len(target)),
  };
  return new RecordIter(iterator, counted, dropIterator);
}

export function repeatN<T>(value: T, amount: number, cloneRecord: Clone<T>, dropValue?: (value: T) => void): RepeatNIter<T> {
  // Asked for no copies, it has nothing to hold the value for.
  if (amount === 0) dropValue?.(value);
  return new RepeatNIter(amount === 0 ? null : { value, remaining: amount }, cloneRecord, dropValue);
}
