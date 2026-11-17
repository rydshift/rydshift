// The methods of `Iterator` that consume what an iterator gives, each as Rust's default writes
// it, over the methods an iterator may override (`fold`, `try_fold`, `count`, `last`, `nth`).

import type { Location } from "../lang/location.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { grownByOne, made, reserved } from "../vec/capacity.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { unwinding, withCleanup } from "../lang/panic.ts";
import type { Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import type { Ordering } from "../cmp/index.ts";
import { lessThan, max as ordMax, min as ordMin } from "../cmp/cmp.ts";
import { stdLocations } from "../lang/std-locations.ts";
import { cell, deref, type Ref } from "../lang/ref.ts";
import {
  Iter,
  Peekable,
  found,
  isPresent,
  lend,
  proceed,
  pullBack,
  stop,
  type ControlFlow,
  type FoldCodecs,
  type ProductOps,
  type SumOps,
} from "./iter.ts";
import { of } from "./sources.ts";

type DynamicExtend = {
  extend: (value: unknown, iterable: unknown[], record: typeof singletonRecord) => undefined;
};

const singletonRecord = {
  intoIter: (values: unknown[]) => of(values),
  intoIter_0: {
    next: (iterator: Iter<unknown>) => iterator.next(),
    sizeHint: (iterator: Iter<unknown>) => iterator.sizeHint(),
  },
};

function isDynamicExtend(value: unknown): value is DynamicExtend {
  return typeof value === "object" && value !== null && "extend" in value && typeof value.extend === "function";
}

function dynamicExtend(value: unknown): DynamicExtend {
  if (isDynamicExtend(value)) return value;
  throw new TypeError("an `Extend` record has no extend method");
}

/** `Extend` of a tuple: each field's record takes the corresponding field of every item. */
export function extendTuple<T extends unknown[]>(self: Iter<T>, target: unknown[] | Ref<unknown[]>, records: readonly unknown[]): undefined {
  const values = deref(target);
  forEach(self, (item) => {
    for (let index = 0; index < records.length; index += 1) {
      const current = values[index];
      const place = cell(current);
      dynamicExtend(records[index]).extend(place, [item[index]], singletonRecord);
      values[index] = place.v;
    }
  });
}

/** `FromIterator` of a tuple: its defaults, extended field by field. */
export function collectTuple<O extends unknown[], I extends unknown[] = unknown[]>(self: Iter<I>, target: O, records: readonly unknown[]): O {
  extendTuple(self, target, records);
  return target;
}

/** `Iterator::partition` into the two defaulted collections selected by its `Extend` records. */
export function partitionInto<O extends [unknown, unknown], T>(
  self: Iter<T>, predicate: (value: T) => boolean, target: O, records: readonly unknown[],
  dropItem?: (value: T) => void, dropLeft?: (value: O[0]) => void,
  dropRight?: (value: O[1]) => void,
): O {
  try {
    forEach(self, (value) => {
      const accepts = lend(value, (held) => self.release(held, dropItem), predicate);
      const index = accepts ? 0 : 1;
      const place = cell(target[index]);
      dynamicExtend(records[index]).extend(place, [value], singletonRecord);
      target[index] = place.v;
    });
  } catch (error) {
    unwinding(error, () => withCleanup(
      () => dropRight?.(target[1]),
      () => dropLeft?.(target[0]),
    ));
    throw error;
  }
  return target;
}

/**
 * Drops an item that a method consumed without handing it on: with the glue the caller
 * gave, or as the source of the items would.
 */
export function release<T>(self: Iter<T>, value: T, dropItem: ((value: T) => void) | undefined): undefined {
  return self.release(value, dropItem);
}

/** Runs `call`, which holds `first` and then `second`: a panic drops `second`, then `first`, as Rust drops a closure's parameters. */
function holdingTwo<R>(call: () => R, first: () => void, second: () => void): R {
  try {
    return call();
  } catch (error) {
    unwinding(error, () => withCleanup(second, first));
    throw error;
  }
}

export function nthBack<T>(self: Iter<T>, index: number, dropItem?: (value: T) => void): Option<T> {
  const own = self.ownNthBack(index);
  if (own !== undefined) return own;
  return self.nthBack(index, dropItem);
}

export function count<T>(self: Iter<T>, dropItem?: (value: T) => void, at?: Location): number {
  return self.count(dropItem, at);
}

export function last<T>(self: Iter<T>, dropItem?: (value: T) => void, at?: Location): Option<T> {
  return self.last(dropItem, at);
}

export function nth<T>(self: Iter<T>, index: number, dropItem?: (value: T) => void): Option<T> {
  return self.nth(index, dropItem);
}

/** `fold`, handing an impl's own the codecs `codecs` its call hands, where it hands any. */
export function fold<T, U>(self: Iter<T>, initial: U, folder: (accumulator: U, value: T) => U, codecs?: FoldCodecs): U {
  return self.fold(initial, folder, codecs);
}

export function rfold<T, U>(self: Iter<T>, initial: U, folder: (accumulator: U, value: T) => U): U {
  return self.rfold(initial, folder);
}

/** `reduce`: the first item, then a fold of the rest from it. */
export function reduce<T>(self: Iter<T>, reducer: (accumulator: T, value: T) => T): Option<T> {
  const own = self.ownReduce(reducer);
  if (own !== undefined) return own;
  const first = self.next();
  if (!isPresent(first)) {
    self.drop();
    return null;
  }
  return some(self.fold(unwrapSome(first), reducer));
}

export function forEach<T>(self: Iter<T>, visitor: (value: T) => void): undefined {
  const own = self.ownForEach(visitor);
  if (own !== undefined) return own;
  self.fold(undefined, (_unit, value) => {
    visitor(value);
    return undefined;
  });
  return undefined;
}

export function all<T>(self: Iter<T>, predicate: (value: T) => boolean): boolean {
  const own = self.ownAll(predicate);
  if (own !== undefined) return own;
  return self.tryFold<undefined, undefined>(undefined, (_unit, value) =>
    predicate(value) ? proceed(undefined) : stop(undefined)
  ).tag === "Continue";
}

export function any<T>(self: Iter<T>, predicate: (value: T) => boolean): boolean {
  const own = self.ownAny(predicate);
  if (own !== undefined) return own;
  return self.tryFold<undefined, undefined>(undefined, (_unit, value) =>
    predicate(value) ? stop(undefined) : proceed(undefined)
  ).tag === "Break";
}

export function find<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): Option<T> {
  const own = self.ownFind(predicate);
  if (own !== undefined) return own;
  return found(self.tryFold<undefined, T>(undefined, (_unit, value) => {
    if (lend(value, (held) => self.release(held, dropItem), predicate)) return stop(value);
    self.release(value, dropItem);
    return proceed(undefined);
  }));
}

export function rfind<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): Option<T> {
  const own = self.ownRfind(predicate);
  if (own !== undefined) return own;
  return found(self.tryRfold<undefined, T>(undefined, (_unit, value) => {
    if (lend(value, (held) => self.release(held, dropItem), predicate)) return stop(value);
    self.release(value, dropItem);
    return proceed(undefined);
  }));
}

export function findMap<T, U>(self: Iter<T>, mapper: (value: T) => Option<U>): Option<U> {
  const own = self.ownFindMap(mapper);
  if (own !== undefined) return own;
  return found(self.tryFold<undefined, U>(undefined, (_unit, value) => {
    const mapped = mapper(value);
    return isPresent(mapped) ? stop(unwrapSome(mapped)) : proceed(undefined);
  }));
}

export function position<T>(self: Iter<T>, predicate: (value: T) => boolean): Option<number> {
  const own = self.ownPosition(predicate);
  if (own !== undefined) return own;
  const flow = self.tryFold<number, number>(0, (index, value) => (predicate(value) ? stop(index) : proceed(index + 1)));
  return flow.tag === "Break" ? some(flow[0]) : null;
}

/** As Rust's: counted down from the length, from the back. */
export function rposition<T>(self: Iter<T>, predicate: (value: T) => boolean): Option<number> {
  const own = self.ownRposition(predicate);
  if (own !== undefined) return own;
  const flow = self.tryRfold<number, number>(self.len(), (index, value) => {
    const at = index - 1;
    return predicate(value) ? stop(at) : proceed(at);
  });
  return flow.tag === "Break" ? some(flow[0]) : null;
}

/** `reduce(Ord::max)`: the type's own `max`, or `other < self` keeping `self`, so of equal items the last. */
export function max<T>(self: Iter<T>, ord: Ord<T>, order: PartialOrd<T>, dropItem?: (value: T) => void): Option<T> {
  return reduce(self, (best, value) => ordMax(best, value, ord, order, dropItem));
}

/** `reduce(Ord::min)`: of equal items the first. */
export function min<T>(self: Iter<T>, ord: Ord<T>, order: PartialOrd<T>, dropItem?: (value: T) => void): Option<T> {
  return reduce(self, (best, value) => ordMin(best, value, ord, order, dropItem));
}

/** `max_by`: of equal items the last; the one it does not keep is dropped. */
export function maxBy<T>(self: Iter<T>, compare: (left: T, right: T) => Ordering, dropItem?: (value: T) => void): Option<T> {
  const own = self.ownMaxBy(compare);
  if (own !== undefined) return own;
  return reduce(self, (best, value) => {
    const ordering = holdingTwo(() => compare(best, value), () => self.release(best, dropItem), () => self.release(value, dropItem));
    if (ordering !== "Greater") {
      self.release(best, dropItem);
      return value;
    }
    self.release(value, dropItem);
    return best;
  });
}

/** `min_by`: of equal items the first. */
export function minBy<T>(self: Iter<T>, compare: (left: T, right: T) => Ordering, dropItem?: (value: T) => void): Option<T> {
  const own = self.ownMinBy(compare);
  if (own !== undefined) return own;
  return reduce(self, (best, value) => {
    const ordering = holdingTwo(() => compare(best, value), () => self.release(best, dropItem), () => self.release(value, dropItem));
    if (ordering === "Greater") {
      self.release(best, dropItem);
      return value;
    }
    self.release(value, dropItem);
    return best;
  });
}

/**
 * `max_by_key` and `min_by_key`: `max` or `min` of each item beside its key, which compares by
 * the key's `<`. A key is made as its item is reached, and dropped with its item when the item
 * loses, and once the method returns when it wins.
 */
function byKey<T, K>(
  self: Iter<T>,
  key: (value: T) => K,
  order: PartialOrd<K>,
  at: Location,
  keepsLater: (laterLess: boolean) => boolean,
  dropItem?: (value: T) => void,
  dropKey?: (key: K) => void,
): Option<T> {
  const drop = (lent: T) => self.release(lent, dropItem);
  const dropPair = (pair: { readonly key: K; readonly value: T }) =>
    withCleanup(() => dropKey?.(pair.key), () => drop(pair.value));
  const first = self.next();
  if (!isPresent(first)) {
    self.drop();
    return null;
  }
  const value = unwrapSome(first);
  let ownedFirst = true;
  try {
    const firstKey = lend(value, drop, key);
    ownedFirst = false;
    const best = self.fold({ key: firstKey, value }, (held, item) => {
      // A panic of the key drops the item, then the pair held so far.
      const itemKey = holdingTwo(() => key(item), () => dropPair(held), () => drop(item));
      const later = { key: itemKey, value: item };
      const laterLess = holdingTwo(() => lessThan(order, itemKey, held.key, at), () => dropPair(held), () => dropPair(later));
      if (keepsLater(laterLess)) {
        dropPair(held);
        return later;
      }
      dropPair(later);
      return held;
    });
    // Rust's adapter holds the closure the keys are made by, and drops it as the fold ends,
    // before the key of what it gives.
    dropClosure(key);
    dropKey?.(best.key);
    return some(best.value);
  } catch (error) {
    if (ownedFirst) unwinding(error, () => self.drop());
    throw error;
  }
}

export function maxByKey<T, K>(
  self: Iter<T>,
  key: (value: T) => K,
  _ord: Ord<K>,
  order: PartialOrd<K>,
  dropItem?: (value: T) => void,
  dropKey?: (key: K) => void,
): Option<T> {
  return byKey(self, key, order, stdLocations().library.iteratorMaxByKeyCompare, (laterLess) => !laterLess, dropItem, dropKey);
}

export function minByKey<T, K>(
  self: Iter<T>,
  key: (value: T) => K,
  _ord: Ord<K>,
  order: PartialOrd<K>,
  dropItem?: (value: T) => void,
  dropKey?: (key: K) => void,
): Option<T> {
  return byKey(self, key, order, stdLocations().library.iteratorMinByKeyCompare, (laterLess) => laterLess, dropItem, dropKey);
}

export function sum<T>(self: Iter<T>, numeric: SumOps<T>): T {
  const at = numeric.sumAt?.();
  return self.fold(numeric.sumIdentity, (total, value) => numeric.add(total, value, at));
}

export function product<T>(self: Iter<T>, numeric: ProductOps<T>): T {
  const at = numeric.productAt?.();
  return self.fold(numeric.productIdentity, (total, value) => numeric.mul(total, value, at));
}

/** A fold of what the options hold, as Rust's shunt folds them: it ends at the first `None`, which it is. */
function foldSome<T>(self: Iter<Option<T>>, initial: T, combine: (total: T, value: T) => T): Option<T> {
  const flow = withCleanup(
    () => self.tryFold<T, null>(initial, (total, item) => (isPresent(item) ? proceed(combine(total, unwrapSome(item))) : stop(null))),
    () => self.drop(),
  );
  return flow.tag === "Break" ? null : some(flow[0]);
}

/** A fold of what the results hold: it ends at the first `Err`, which it is. */
function foldOk<T, E>(self: Iter<Result<T, E>>, initial: T, combine: (total: T, value: T) => T): Result<T, E> {
  const flow = withCleanup(
    () => self.tryFold<T, Result<never, E>>(initial, (total, item) => (item.ok ? proceed(combine(total, item.value)) : stop(item))),
    () => self.drop(),
  );
  return flow.tag === "Break" ? flow[0] : { ok: true, value: flow[0] };
}

export function sumOptions<T>(self: Iter<Option<T>>, numeric: SumOps<T>): Option<T> {
  const at = numeric.sumAt?.();
  return foldSome(self, numeric.sumIdentity, (total, value) => numeric.add(total, value, at));
}

export function productOptions<T>(self: Iter<Option<T>>, numeric: ProductOps<T>): Option<T> {
  const at = numeric.productAt?.();
  return foldSome(self, numeric.productIdentity, (total, value) => numeric.mul(total, value, at));
}

export function sumResults<T, E>(self: Iter<Result<T, E>>, numeric: SumOps<T>): Result<T, E> {
  const at = numeric.sumAt?.();
  return foldOk(self, numeric.sumIdentity, (total, value) => numeric.add(total, value, at));
}

export function productResults<T, E>(self: Iter<Result<T, E>>, numeric: ProductOps<T>): Result<T, E> {
  const at = numeric.productAt?.();
  return foldOk(self, numeric.productIdentity, (total, value) => numeric.mul(total, value, at));
}

/** A panic of `predicate` drops the item it was lent, then what `self` still holds, then the two collections, the second first, as Rust unwinds the fold and then `partition`. */
/** Each vector is made empty and pushed to, as `Extend::extend_one` pushes, grown as `RawVec` grows. */
export function partition<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void, layout?: SortLayout): [T[], T[]] {
  const accepted: T[] = made([], layout, 0);
  const rejected: T[] = made([], layout, 0);
  try {
    forEach(self, (value) => {
      const accepts = lend(value, (held) => self.release(held, dropItem), predicate);
      const chosen = accepts ? accepted : rejected;
      grownByOne(chosen);
      chosen.push(value);
    });
  } catch (error) {
    unwinding(error, () => {
      for (const held of [...rejected, ...accepted]) self.release(held, dropItem);
    });
    throw error;
  }
  return [accepted, rejected];
}

/** `unzip` into two vectors, which reserve for the hint first. */
/** `Extend` of a pair of vectors: each reserves for the hint's lower bound, then is pushed to. */
export function unzip<A, B>(self: Iter<[A, B]>, leftLayout?: SortLayout, rightLayout?: SortLayout): [A[], B[]] {
  const left: A[] = made([], leftLayout, 0);
  const right: B[] = made([], rightLayout, 0);
  const lower = self.sizeHint()[0];
  if (lower > 0) {
    reserved(left, lower);
    reserved(right, lower);
  }
  forEach(self, (pair) => {
    grownByOne(left);
    left.push(pair[0]);
    grownByOne(right);
    right.push(pair[1]);
  });
  return [left, right];
}

export function unzipWith<A, B, C, D>(self: Iter<[A, B]>, leftCollector: (values: Iter<A>) => C, rightCollector: (values: Iter<B>) => D): [C, D] {
  const [left, right] = unzip(self);
  return [leftCollector(of(left)), rightCollector(of(right))];
}

export function tryFoldOption<T, U>(
  self: Iter<T>,
  initial: U,
  folder: (accumulator: U, value: T) => Option<U>,
  codecs?: FoldCodecs,
): Option<U> {
  const flow = self.tryFold<U, null>(initial, (accumulated, value) => {
    const result = folder(accumulated, value);
    return isPresent(result) ? proceed(unwrapSome(result)) : stop(null);
  }, codecs);
  return flow.tag === "Break" ? null : some(flow[0]);
}

export function tryFoldResult<T, U, E>(
  self: Iter<T>,
  initial: U,
  folder: (accumulator: U, value: T) => Result<U, E>,
  codecs?: FoldCodecs,
): Result<U, E> {
  const flow = self.tryFold<U, Result<never, E>>(initial, (accumulated, value) => {
    const result = folder(accumulated, value);
    return result.ok ? proceed(result.value) : stop(result);
  }, codecs);
  return flow.tag === "Break" ? flow[0] : { ok: true, value: flow[0] };
}

export function tryForEachOption<T>(self: Iter<T>, visitor: (value: T) => Option<undefined>): Option<undefined> {
  return tryFoldOption<T, undefined>(self, undefined, (_state, value) => visitor(value));
}

export function tryForEachResult<T, E>(self: Iter<T>, visitor: (value: T) => Result<undefined, E>): Result<undefined, E> {
  return tryFoldResult<T, undefined, E>(self, undefined, (_state, value) => visitor(value));
}

export function tryFoldControlFlow<T, U, B>(
  self: Iter<T>,
  initial: U,
  folder: (accumulator: U, value: T) => ControlFlow<B, U>,
  codecs?: FoldCodecs,
): ControlFlow<B, U> {
  return self.tryFold(initial, folder, codecs);
}

export function tryForEachControlFlow<T, B>(self: Iter<T>, visitor: (value: T) => ControlFlow<B, void>): ControlFlow<B, void> {
  return tryFoldControlFlow<T, void, B>(self, undefined, (_state, value) => visitor(value));
}

export function next<T>(self: Iter<T>): Option<T> {
  return self.next();
}

export function nextBack<T>(self: Iter<T>): Option<T> {
  return pullBack(self);
}

export function peek<T>(self: Iter<T>): Option<T> {
  return self.peek();
}

export function sizeHint<T>(self: Iter<T>): [number, Option<number>] {
  return self.sizeHint();
}

export function len<T>(self: Iter<T>): number {
  return self.len();
}

export function nextIf<T>(self: Peekable<T>, predicate: (value: T) => boolean): Option<T> {
  return self.nextIf(predicate);
}

export function nextIfEq<T>(self: Peekable<T>, expected: T, eq: PartialEq<T>): Option<T> {
  return self.nextIfEq(expected, eq);
}

export function drop<T>(self: Iter<T>): undefined {
  return self.drop();
}
