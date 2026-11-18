import type { Location } from "../lang/location.ts";
import { narrow } from "../num/integer/crossing.ts";
import type { Clone, Default } from "../lang/traits.ts";
import type { Dyn } from "../lang/index.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { ArrayIter, BoxedIter, isPresent, proceed, type ControlFlow, type ErasedIteratorRecord, type FoldCodecs, FromFnIter, UncountedIter, Iter, IterableIter, RecordIter, RepeatIter, RepeatNIter, SpliceIter, SuccessorsIter, type Access, type IteratorRecord } from "./iter.ts";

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

/** The empty state shared by the standard iterator types that implement `Default`. */
export function defaultRecord<T>(): Default<ArrayIter<T>> {
  return { default: empty<T> };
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

/**
 * The record of `impl Iterator for &mut I`, of `record`, `I`'s: Rust's forwards `next`, `size_hint`, `nth` and
 * `try_fold`, which its `fold` runs through, and its double-ended and exact-size impls forward `next_back` and `len`;
 * Rust's defaults stand for the rest, which never reach an override of `count`, `last` or `fold` of `I`'s.
 */
export function mutRefRecord<I, T, P extends number | bigint>(record: IteratorRecord<I, T, P>): IteratorRecord<I, T, P> {
  const { tryFold } = record;
  return {
    next: (iterator) => record.next(iterator),
    sizeHint: record.sizeHint,
    nextBack: record.nextBack,
    len: record.len,
    nth: record.nth,
    tryFold,
    ...(tryFold === undefined
      ? {}
      : {
        fold: <A>(iterator: I, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs): A =>
          tryFold<A, never>(iterator, initial, (accumulated, value) => proceed(folder(accumulated, value)), codecs)["0"],
      }),
    Item_drop: record.Item_drop,
  };
}

/** A `dyn Iterator`: the value it was made of, and the record of that value's impl its vtable holds. */
export type IteratorObject<T, P extends number | bigint> = Dyn<{ readonly Iterator: ErasedIteratorRecord<T, P> }>;

/**
 * The record of `dyn Iterator`: each method of the value the object holds, through the record its vtable holds, as
 * Rust's calls of an object reach each through its vtable, an override among them, and Rust's default over `next`
 * where the value's impl writes none. `widen` and `narrow` cross a count out of the runtime and into it, as the
 * program holds a `usize`; `dropItem` is the glue of an item it passes over.
 */
export function objectRecord<O extends IteratorObject<T, P>, T, P extends number | bigint>(
  widen: (count: number) => P,
  narrow: (count: P) => number,
  dropItem?: (value: T) => void,
): IteratorRecord<O, T, P> {
  const stepped = (object: O) => fromRecordHybrid(object.data, object.vtable.Iterator);
  return {
    next: (object, at) => object.vtable.Iterator.next(object.data, at),
    sizeHint: (object, at) => {
      const [lower, upper] = stepped(object).sizeHint(at);
      return [widen(lower), isPresent(upper) ? some(widen(unwrapSome(upper))) : null];
    },
    nextBack: (object, at) => stepped(object).nextBack(at),
    len: (object, at) => widen(stepped(object).len(at)),
    last: (object, at) => stepped(object).last(dropItem, at),
    nth: (object, index, at) => stepped(object).nth(narrow(index), dropItem, at),
    // The value's own `fold`, `rfold` and `try_fold`, as its vtable reaches them, or Rust's.
    fold: <A>(object: O, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A =>
      stepped(object).fold(initial, folder, codecs, at),
    rfold: <A>(object: O, initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A =>
      stepped(object).rfold(initial, folder, at),
    tryRfold: <A, B>(object: O, initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>, at?: Location): ControlFlow<B, A> =>
      stepped(object).tryRfold(initial, folder, at),
    tryFold: <A, B>(
      object: O,
      initial: A,
      folder: (accumulated: A, value: T) => ControlFlow<B, A>,
      codecs?: FoldCodecs,
      at?: Location,
    ): ControlFlow<B, A> => stepped(object).tryFold(initial, folder, codecs, at),
    Item_drop: dropItem,
  };
}

/** A shared or mutable cell guard, both of which expose what they guard as `v`. */
export interface BorrowGuard<I> {
  readonly v: I;
}

/** An iterator record called with the mutable guard that guards its iterator. */
export function borrowedRecord<I, T, P extends number | bigint>(
  record: IteratorRecord<I, T, P>,
): IteratorRecord<BorrowGuard<I>, T, P> {
  const { sizeHint, nextBack, len, count, last, nth, fold, rfold, tryFold, tryRfold } = record;
  return {
    next: (guard, at) => record.next(guard.v, at),
    sizeHint: sizeHint === undefined ? undefined : (guard, at) => sizeHint(guard.v, at),
    nextBack: nextBack === undefined ? undefined : (guard, at) => nextBack(guard.v, at),
    len: len === undefined ? undefined : (guard, at) => len(guard.v, at),
    count: count === undefined ? undefined : (guard, at) => count(guard.v, at),
    last: last === undefined ? undefined : (guard, at) => last(guard.v, at),
    nth: nth === undefined ? undefined : (guard, index, at) => nth(guard.v, index, at),
    ...(fold === undefined
      ? {}
      : {
        fold: <A>(guard: BorrowGuard<I>, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A =>
          fold(guard.v, initial, folder, codecs, at),
      }),
    ...(rfold === undefined
      ? {}
      : {
        rfold: <A>(guard: BorrowGuard<I>, initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A => rfold(guard.v, initial, folder, at),
      }),
    tryFold: tryFold === undefined
      ? undefined
      : <A, B>(
        guard: BorrowGuard<I>,
        initial: A,
        folder: (accumulated: A, value: T) => ControlFlow<B, A>,
        codecs?: FoldCodecs,
        at?: Location,
      ): ControlFlow<B, A> => tryFold(guard.v, initial, folder, codecs, at),
    tryRfold: tryRfold === undefined
      ? undefined
      : <A, B>(guard: BorrowGuard<I>, initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>, at?: Location): ControlFlow<B, A> =>
        tryRfold(guard.v, initial, folder, at),
    Item_drop: record.Item_drop,
  };
}

export interface DoubleEndedRecord<I, T> {
  readonly nextBack?: ((iterator: I) => Option<T>) | undefined;
}

/** A double-ended iterator extension called with its iterator's mutable guard. */
export function borrowedDoubleEndedRecord<I, T>(
  record: DoubleEndedRecord<I, T>,
): DoubleEndedRecord<BorrowGuard<I>, T> {
  const { nextBack } = record;
  return { nextBack: nextBack === undefined ? undefined : (guard) => nextBack(guard.v) };
}

export interface ExactSizeRecord<I, P extends number | bigint> {
  readonly len?: ((iterator: I, at?: Location) => P) | undefined;
}

/** An exact-size iterator extension called with its iterator's mutable guard. */
export function borrowedExactSizeRecord<I, P extends number | bigint>(
  record: ExactSizeRecord<I, P>,
): ExactSizeRecord<BorrowGuard<I>, P> {
  const { len } = record;
  return { len: len === undefined ? undefined : (guard, at) => len(guard.v, at) };
}

export function fromRecord<I, T>(iterator: I, record: IteratorRecord<I, T>, dropIterator?: (iterator: I) => void): RecordIter<I, T> {
  return new RecordIter(iterator, record, dropIterator);
}

/** `fromRecord`, for the exact number-or-bigint representation of `usize`. */
export function fromRecordHybrid<I, T>(
  iterator: I,
  record: ErasedIteratorRecord<T, number | bigint>,
  dropIterator?: (iterator: I) => void,
): RecordIter<I, T> {
  const { sizeHint, len, count, last, nth, tryFold } = record;
  const own = record.fold?.bind(record);
  const ownBack = record.rfold?.bind(record);
  const counted: IteratorRecord<I, T> = {
    next: (target, at) => record.next(target, at),
    nextBack: record.nextBack,
    count: count === undefined ? undefined : (target, at) => hybridCount(count(target, at)),
    last,
    nth: nth === undefined ? undefined : (target, index, at) => nth(target, index, at),
    tryFold,
    tryForEach: record.tryForEach,
    tryFind: record.tryFind,
    tryReduce: record.tryReduce,
    tryRfold: record.tryRfold,
    ...(own === undefined
      ? {}
      : {
        fold: <A>(target: I, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A =>
          own(target, initial, folder, codecs, at),
      }),
    ...(ownBack === undefined
      ? {}
      : { rfold: <A>(target: I, initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A => ownBack(target, initial, folder, at) }),
    sizeHint: sizeHint === undefined
      ? undefined
      : (target, at) => {
        const [lower, upper] = sizeHint(target, at);
        return [hybridCount(lower), upper === null ? null : hybridCount(upper)];
      },
    len: len === undefined ? undefined : (target, at) => hybridCount(len(target, at)),
    ...ownConsumers<I, T, number | bigint>(record, hybridCount, (index) => index),
  };
  return new RecordIter(iterator, counted, dropIterator);
}

/** The consumers whose own the record's impl writes, with an index `counted` as the runtime counts one and `widened` as the record takes one. */
function ownConsumers<I, T, P extends number | bigint>(
  record: ErasedIteratorRecord<T, P>,
  counted: (value: P) => number,
  widened: (index: number) => P,
): Pick<
  IteratorRecord<I, T>,
  "any" | "all" | "find" | "rfind" | "position" | "rposition" | "forEach" | "reduce" | "maxBy" | "minBy" | "nthBack" | "findMap" | "advanceBy" | "advanceBackBy"
> {
  const { any, all, find, rfind, forEach, reduce, maxBy, minBy, position, rposition, nthBack, findMap, advanceBy, advanceBackBy } = record;
  const indexed = (found: Option<P>): Option<number> => (isPresent(found) ? some(counted(unwrapSome(found))) : null);
  const left = (stepped: Result<undefined, P>): Result<undefined, number> =>
    stepped.ok ? stepped : { ok: false, error: counted(stepped.error) };
  return {
    ...(any === undefined ? {} : { any }),
    ...(all === undefined ? {} : { all }),
    ...(find === undefined ? {} : { find }),
    ...(rfind === undefined ? {} : { rfind }),
    ...(forEach === undefined ? {} : { forEach }),
    ...(reduce === undefined ? {} : { reduce }),
    ...(maxBy === undefined ? {} : { maxBy }),
    ...(minBy === undefined ? {} : { minBy }),
    ...(position === undefined ? {} : { position: (target: I, predicate: (value: T) => boolean) => indexed(position(target, predicate)) }),
    ...(rposition === undefined ? {} : { rposition: (target: I, predicate: (value: T) => boolean) => indexed(rposition(target, predicate)) }),
    ...(nthBack === undefined ? {} : { nthBack: (target: I, index: number, at?: Location) => nthBack(target, widened(index), at) }),
    ...(findMap === undefined ? {} : { findMap: findMap.bind(record) }),
    ...(advanceBy === undefined
      ? {}
      : { advanceBy: (target: I, count: number, at?: Location) => left(advanceBy(target, widened(count), at)) }),
    ...(advanceBackBy === undefined
      ? {}
      : { advanceBackBy: (target: I, count: number, at?: Location) => left(advanceBackBy(target, widened(count), at)) }),
  };
}

function hybridCount(value: number | bigint): number {
  return typeof value === "bigint" ? narrow(value) : value;
}

/**
 * `fromRecord`, for a program whose `usize` is a bigint: what its record's `size_hint` and
 * `len` give is counted in numbers here.
 */
export function fromRecordWide<I, T>(iterator: I, record: ErasedIteratorRecord<T, bigint>, dropIterator?: (iterator: I) => void): RecordIter<I, T> {
  const { sizeHint, len, count, last, nth, tryFold } = record;
  const own = record.fold?.bind(record);
  const ownBack = record.rfold?.bind(record);
  const counted: IteratorRecord<I, T> = {
    next: (target, at) => record.next(target, at),
    nextBack: record.nextBack,
    count: count === undefined ? undefined : (target, at) => narrow(count(target, at)),
    last,
    nth: nth === undefined ? undefined : (target, index, at) => nth(target, BigInt(index), at),
    tryFold,
    tryForEach: record.tryForEach,
    tryFind: record.tryFind,
    tryReduce: record.tryReduce,
    tryRfold: record.tryRfold,
    ...(own === undefined
      ? {}
      : {
        fold: <A>(target: I, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A =>
          own(target, initial, folder, codecs, at),
      }),
    ...(ownBack === undefined
      ? {}
      : { rfold: <A>(target: I, initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A => ownBack(target, initial, folder, at) }),
    sizeHint: sizeHint === undefined
      ? undefined
      : (target, at) => {
        const [lower, upper] = sizeHint(target, at);
        return [narrow(lower), upper === null ? null : narrow(upper)];
      },
    len: len === undefined ? undefined : (target, at) => narrow(len(target, at)),
    ...ownConsumers<I, T, bigint>(record, narrow, (index) => BigInt(index)),
  };
  return new RecordIter(iterator, counted, dropIterator);
}

export function repeatN<T>(value: T, amount: number, cloneRecord: Clone<T>, dropValue?: (value: T) => void): RepeatNIter<T> {
  // Asked for no copies, it has nothing to hold the value for.
  if (amount === 0) dropValue?.(value);
  return new RepeatNIter(amount === 0 ? null : { value, remaining: amount }, cloneRecord, dropValue);
}
