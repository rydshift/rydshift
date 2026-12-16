import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	BOX_IS_EMPTY_IS_EMPTY,
	BOX_LAST_SOURCE,
	BOX_LEN_LEN,
	BOX_NEXT_BACK_NEXT_BACK,
	BOX_NEXT_NEXT,
	BOX_NTH_BACK_NTH_BACK,
	BOX_NTH_NTH,
	BOX_SIZE_HINT_SIZE_HINT,
	MUT_REF_ADVANCE_BACK_BY_ADVANCE_BACK_BY,
	MUT_REF_ADVANCE_BY_ADVANCE_BY,
	MUT_REF_IS_EMPTY_IS_EMPTY,
	MUT_REF_LEN_LEN,
	MUT_REF_NEXT_BACK_NEXT_BACK,
	MUT_REF_NEXT_NEXT,
	MUT_REF_NTH_BACK_NTH_BACK,
	MUT_REF_NTH_NTH,
	MUT_REF_SIZE_HINT_SIZE_HINT,
	MUT_REF_TRY_FOLD_TRY_FOLD,
	MUT_REF_TRY_RFOLD_TRY_RFOLD,
} from "../lang/std-locations.ts";
import { narrow } from "../num/integer/crossing.ts";
import type { Clone, Default } from "../lang/traits.ts";
import type { Dyn } from "../lang/dyn.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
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
 * Rust's impls hand `next`, `size_hint`, `nth`, `next_back`, `nth_back`, `len` and `is_empty` to
 * `I`'s, each where Rust's calls it, and `last` where `I` is `sized`; Rust's defaults over them
 * stand for the rest, which never reach an override of `count` or `fold` of `I`'s.
 */
export function boxedRecord<I, T, P extends number | bigint>(record: IteratorRecord<I, T, P>, sized: boolean): IteratorRecord<I, T, P> {
  const { sizeHint, nextBack, len, isEmpty, last, nth, nthBack } = record;
  return {
    next: (iterator) => record.next(iterator, stdAt(BOX_NEXT_NEXT)),
    sizeHint: sizeHint === undefined ? undefined : (iterator) => sizeHint(iterator, stdAt(BOX_SIZE_HINT_SIZE_HINT)),
    nextBack: nextBack === undefined ? undefined : (iterator) => nextBack(iterator, stdAt(BOX_NEXT_BACK_NEXT_BACK)),
    len: len === undefined ? undefined : (iterator) => len(iterator, stdAt(BOX_LEN_LEN)),
    isEmpty: isEmpty === undefined ? undefined : (iterator) => isEmpty(iterator, stdAt(BOX_IS_EMPTY_IS_EMPTY)),
    last: last === undefined || !sized ? undefined : (iterator) => last(iterator, stdAt(BOX_LAST_SOURCE)),
    nth: nth === undefined ? undefined : (iterator, index) => nth(iterator, index, stdAt(BOX_NTH_NTH)),
    ...(nthBack === undefined ? {} : { nthBack: (iterator: I, index: P) => nthBack(iterator, index, stdAt(BOX_NTH_BACK_NTH_BACK)) }),
    Item_drop: record.Item_drop,
  };
}

/**
 * The record of `impl Iterator for &mut I`, of `record`, `I`'s: Rust's impls hand `next`,
 * `size_hint`, `nth`, `advance_by`, `next_back`, `nth_back`, `advance_back_by`, `len` and
 * `is_empty` to `I`'s, each where Rust's calls it, and where `I` is `sized` its `try_fold` and
 * `try_rfold`, which its folds run through; Rust's defaults stand for the rest, which never reach
 * an override of `count`, `last` or `fold` of `I`'s.
 */
export function mutRefRecord<I, T, P extends number | bigint>(record: IteratorRecord<I, T, P>, sized: boolean): IteratorRecord<I, T, P> {
  const { sizeHint, nextBack, len, isEmpty, nth, nthBack, advanceBy, advanceBackBy } = record;
  const tryFold = sized ? record.tryFold : undefined;
  const tryRfold = sized ? record.tryRfold : undefined;
  return {
    next: (iterator) => record.next(iterator, stdAt(MUT_REF_NEXT_NEXT)),
    sizeHint: sizeHint === undefined ? undefined : (iterator) => sizeHint(iterator, stdAt(MUT_REF_SIZE_HINT_SIZE_HINT)),
    nextBack: nextBack === undefined ? undefined : (iterator) => nextBack(iterator, stdAt(MUT_REF_NEXT_BACK_NEXT_BACK)),
    len: len === undefined ? undefined : (iterator) => len(iterator, stdAt(MUT_REF_LEN_LEN)),
    isEmpty: isEmpty === undefined ? undefined : (iterator) => isEmpty(iterator, stdAt(MUT_REF_IS_EMPTY_IS_EMPTY)),
    nth: nth === undefined ? undefined : (iterator, index) => nth(iterator, index, stdAt(MUT_REF_NTH_NTH)),
    ...(nthBack === undefined ? {} : { nthBack: (iterator: I, index: P) => nthBack(iterator, index, stdAt(MUT_REF_NTH_BACK_NTH_BACK)) }),
    ...(advanceBy === undefined ? {} : { advanceBy: (iterator: I, count: P) => advanceBy(iterator, count, stdAt(MUT_REF_ADVANCE_BY_ADVANCE_BY)) }),
    ...(advanceBackBy === undefined
      ? {}
      : { advanceBackBy: (iterator: I, count: P) => advanceBackBy(iterator, count, stdAt(MUT_REF_ADVANCE_BACK_BY_ADVANCE_BACK_BY)) }),
    ...(tryFold === undefined
      ? {}
      : {
        tryFold: <A, B>(iterator: I, initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>, codecs?: FoldCodecs): ControlFlow<B, A> =>
          tryFold(iterator, initial, folder, codecs, stdAt(MUT_REF_TRY_FOLD_TRY_FOLD)),
        fold: <A>(iterator: I, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs): A =>
          tryFold<A, never>(iterator, initial, (accumulated, value) => proceed(folder(accumulated, value)), codecs, stdAt(MUT_REF_TRY_FOLD_TRY_FOLD))["0"],
      }),
    ...(tryRfold === undefined
      ? {}
      : {
        tryRfold: <A, B>(iterator: I, initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>): ControlFlow<B, A> =>
          tryRfold(iterator, initial, folder, stdAt(MUT_REF_TRY_RFOLD_TRY_RFOLD)),
        rfold: <A>(iterator: I, initial: A, folder: (accumulated: A, value: T) => A): A =>
          tryRfold<A, never>(iterator, initial, (accumulated, value) => proceed(folder(accumulated, value)), stdAt(MUT_REF_TRY_RFOLD_TRY_RFOLD))["0"],
      }),
    Item_drop: record.Item_drop,
  };
}

/** What a vtable holds of a double-ended or exact-size value's impl that Rust reaches through it. */
export type ObjectExtension<T, P extends number | bigint> = Pick<ErasedIteratorRecord<T, P>, "nextBack" | "nthBack" | "advanceBackBy" | "len" | "isEmpty">;

/**
 * The record a trait object steps its value by: of the records of the value's impls its vtable
 * holds, `iterator`'s and the double-ended or exact-size one (`extension`) where its trait has
 * one, only the methods Rust reaches through a vtable, those that do not need `Self: Sized`.
 * Rust's defaults over them stand for the rest, an override of `count` or `fold` among them.
 */
export function objectMembers<T, P extends number | bigint>(
  iterator: ErasedIteratorRecord<T, P>,
  extension?: ObjectExtension<T, P>,
): ErasedIteratorRecord<T, P> {
  const extended = extension ?? iterator;
  return {
    next: (target, at) => iterator.next(target, at),
    sizeHint: iterator.sizeHint,
    nth: iterator.nth,
    advanceBy: iterator.advanceBy,
    nextBack: extended.nextBack ?? iterator.nextBack,
    nthBack: extended.nthBack ?? iterator.nthBack,
    advanceBackBy: extended.advanceBackBy ?? iterator.advanceBackBy,
    len: extended.len ?? iterator.len,
    isEmpty: extended.isEmpty ?? iterator.isEmpty,
    Item_drop: iterator.Item_drop,
  };
}

/** The names a vtable holds the records of a double-ended and an exact-size impl by. */
const EXTENSIONS = ["DoubleEndedIterator", "ExactSizeIterator"] as const;

function hasMember<Key extends PropertyKey>(value: object, key: Key): value is Record<Key, unknown> {
  return key in value;
}

function isExtension<T, P extends number | bigint>(value: unknown): value is ObjectExtension<T, P> {
  return typeof value === "object" && value !== null;
}

/**
 * What a vtable holds of the double-ended and exact-size impls of the value it was made of, where
 * the object's trait has those as supertraits: one record of both where it has both.
 */
function extensionOf<T, P extends number | bigint>(vtable: object): ObjectExtension<T, P> | undefined {
  let extension: ObjectExtension<T, P> | undefined;
  for (const name of EXTENSIONS) {
    if (!hasMember(vtable, name)) continue;
    const record = vtable[name];
    if (isExtension<T, P>(record)) extension = extension === undefined ? record : { ...extension, ...record };
  }
  return extension;
}

/** A `dyn Iterator`: the value it was made of, and the record of that value's impl its vtable holds. */
export type IteratorObject<T, P extends number | bigint> = Dyn<{ readonly Iterator: ErasedIteratorRecord<T, P> }>;

/**
 * The record of `dyn Iterator`: the methods Rust reaches through a vtable, those that do not need `Self: Sized`, each
 * the value's own where its impl writes one and Rust's default over `next` where it does not. Only `?Sized` code
 * names `dyn Iterator`, and it can call no other. `widen` and `narrow` cross a count out of the runtime and into it, as the
 * program holds a `usize`; `dropItem` is the glue of an item it passes over.
 */
export function objectRecord<O extends IteratorObject<T, P>, T, P extends number | bigint>(
  widen: (count: number) => P,
  narrow: (count: P) => number,
  dropItem?: (value: T) => void,
): IteratorRecord<O, T, P> {
  const stepped = (object: O) => fromRecordHybrid(object.data, objectMembers(object.vtable.Iterator, extensionOf<T, P>(object.vtable)));
  const left = (unmet: number): Result<undefined, P> => (unmet === 0 ? { ok: true, value: undefined } : { ok: false, error: widen(unmet) });
  return {
    next: (object, at) => object.vtable.Iterator.next(object.data, at),
    sizeHint: (object, at) => {
      const [lower, upper] = stepped(object).sizeHint(at);
      return [widen(lower), isPresent(upper) ? some(widen(unwrapSome(upper))) : null];
    },
    nextBack: (object, at) => stepped(object).nextBack(at),
    len: (object, at) => widen(stepped(object).len(at)),
    isEmpty: (object, at) => stepped(object).isEmpty(at),
    nth: (object, index, at) => stepped(object).nth(narrow(index), dropItem, at),
    nthBack: (object, index, at) => stepped(object).nthBack(narrow(index), dropItem, at),
    advanceBy: (object, count, at) => left(stepped(object).advanceBy(narrow(count), dropItem, at)),
    advanceBackBy: (object, count, at) => left(stepped(object).advanceBackBy(narrow(count), dropItem, at)),
    Item_drop: dropItem,
  };
}

/** A shared or mutable cell guard or the place of a borrow, which expose what they hold as `v`. */
export interface BorrowGuard<I> {
  readonly v: I;
}

const guarded = <I>(guard: BorrowGuard<I>): I => guard.v;

/**
 * An iterator record called with what holds its iterator, which `reach` reads: a mutable guard,
 * the place of a `&mut`, or what generic code holds of a borrow.
 */
export function borrowedRecord<I, T, P extends number | bigint>(record: IteratorRecord<I, T, P>): IteratorRecord<BorrowGuard<I>, T, P>;
export function borrowedRecord<Held, I, T, P extends number | bigint>(
  record: IteratorRecord<I, T, P>,
  reach: (held: Held) => I,
): IteratorRecord<Held, T, P>;
export function borrowedRecord<I, T, P extends number | bigint>(
  record: IteratorRecord<I, T, P>,
  reach: (guard: BorrowGuard<I>) => I = guarded,
): IteratorRecord<BorrowGuard<I>, T, P> {
  const { sizeHint, nextBack, len, isEmpty, count, last, nth, nthBack, advanceBy, advanceBackBy, fold, rfold, tryFold, tryRfold } = record;
  return {
    next: (guard, at) => record.next(reach(guard), at),
    isEmpty: isEmpty === undefined ? undefined : (guard, at) => isEmpty(reach(guard), at),
    ...(nthBack === undefined ? {} : { nthBack: (guard: BorrowGuard<I>, index: P, at?: Location) => nthBack(reach(guard), index, at) }),
    ...(advanceBy === undefined ? {} : { advanceBy: (guard: BorrowGuard<I>, count: P, at?: Location) => advanceBy(reach(guard), count, at) }),
    ...(advanceBackBy === undefined ? {} : { advanceBackBy: (guard: BorrowGuard<I>, count: P, at?: Location) => advanceBackBy(reach(guard), count, at) }),
    sizeHint: sizeHint === undefined ? undefined : (guard, at) => sizeHint(reach(guard), at),
    nextBack: nextBack === undefined ? undefined : (guard, at) => nextBack(reach(guard), at),
    len: len === undefined ? undefined : (guard, at) => len(reach(guard), at),
    count: count === undefined ? undefined : (guard, at) => count(reach(guard), at),
    last: last === undefined ? undefined : (guard, at) => last(reach(guard), at),
    nth: nth === undefined ? undefined : (guard, index, at) => nth(reach(guard), index, at),
    ...(fold === undefined
      ? {}
      : {
        fold: <A>(guard: BorrowGuard<I>, initial: A, folder: (accumulated: A, value: T) => A, codecs?: FoldCodecs, at?: Location): A =>
          fold(reach(guard), initial, folder, codecs, at),
      }),
    ...(rfold === undefined
      ? {}
      : {
        rfold: <A>(guard: BorrowGuard<I>, initial: A, folder: (accumulated: A, value: T) => A, at?: Location): A => rfold(reach(guard), initial, folder, at),
      }),
    tryFold: tryFold === undefined
      ? undefined
      : <A, B>(
        guard: BorrowGuard<I>,
        initial: A,
        folder: (accumulated: A, value: T) => ControlFlow<B, A>,
        codecs?: FoldCodecs,
        at?: Location,
      ): ControlFlow<B, A> => tryFold(reach(guard), initial, folder, codecs, at),
    tryRfold: tryRfold === undefined
      ? undefined
      : <A, B>(guard: BorrowGuard<I>, initial: A, folder: (accumulated: A, value: T) => ControlFlow<B, A>, at?: Location): ControlFlow<B, A> =>
        tryRfold(reach(guard), initial, folder, at),
    Item_drop: record.Item_drop,
  };
}

/** The record of a `DoubleEndedIterator`, whose `next_back` every impl has. */
export type DoubleEndedRecord<I, T, P extends number | bigint> = Pick<IteratorRecord<I, T, P>, "nthBack" | "advanceBackBy"> & {
  readonly nextBack: NonNullable<IteratorRecord<I, T, P>["nextBack"]>;
};

/** A double-ended iterator extension called with what holds its iterator. */
export function borrowedDoubleEndedRecord<I, T, P extends number | bigint>(record: DoubleEndedRecord<I, T, P>): DoubleEndedRecord<BorrowGuard<I>, T, P>;
export function borrowedDoubleEndedRecord<Held, I, T, P extends number | bigint>(
  record: DoubleEndedRecord<I, T, P>,
  reach: (held: Held) => I,
): DoubleEndedRecord<Held, T, P>;
export function borrowedDoubleEndedRecord<I, T, P extends number | bigint>(
  record: DoubleEndedRecord<I, T, P>,
  reach: (guard: BorrowGuard<I>) => I = guarded,
): DoubleEndedRecord<BorrowGuard<I>, T, P> {
  const { nextBack, nthBack, advanceBackBy } = record;
  return {
    nextBack: (guard, at) => nextBack(reach(guard), at),
    ...(nthBack === undefined ? {} : { nthBack: (guard: BorrowGuard<I>, index: P, at?: Location) => nthBack(reach(guard), index, at) }),
    ...(advanceBackBy === undefined ? {} : { advanceBackBy: (guard: BorrowGuard<I>, count: P, at?: Location) => advanceBackBy(reach(guard), count, at) }),
  };
}

export type ExactSizeRecord<I, P extends number | bigint> = Pick<IteratorRecord<I, unknown, P>, "len" | "isEmpty">;

/** An exact-size iterator extension called with what holds its iterator. */
export function borrowedExactSizeRecord<I, P extends number | bigint>(record: ExactSizeRecord<I, P>): ExactSizeRecord<BorrowGuard<I>, P>;
export function borrowedExactSizeRecord<Held, I, P extends number | bigint>(
  record: ExactSizeRecord<I, P>,
  reach: (held: Held) => I,
): ExactSizeRecord<Held, P>;
export function borrowedExactSizeRecord<I, P extends number | bigint>(
  record: ExactSizeRecord<I, P>,
  reach: (guard: BorrowGuard<I>) => I = guarded,
): ExactSizeRecord<BorrowGuard<I>, P> {
  const { len, isEmpty } = record;
  return {
    len: len === undefined ? undefined : (guard, at) => len(reach(guard), at),
    isEmpty: isEmpty === undefined ? undefined : (guard, at) => isEmpty(reach(guard), at),
  };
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
    isEmpty: record.isEmpty,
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
    isEmpty: record.isEmpty,
    ...ownConsumers<I, T, bigint>(record, narrow, (index) => BigInt(index)),
  };
  return new RecordIter(iterator, counted, dropIterator);
}

export function repeatN<T>(value: T, amount: number, cloneRecord: Clone<T>, dropValue?: (value: T) => void): RepeatNIter<T> {
  // Asked for no copies, it has nothing to hold the value for.
  if (amount === 0) dropValue?.(value);
  return new RepeatNIter(amount === 0 ? null : { value, remaining: amount }, cloneRecord, dropValue);
}

/**
 * A method of an impl's record that the impl writes, which the record's type, shared by every
 * impl of its trait, marks optional: generated code reaches it only where the impl has it.
 */
export function own<F>(member: F | undefined): F {
  if (member === undefined) throw new Error("rydshift: a record without the impl's own method");
  return member;
}
