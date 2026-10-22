import { unwinding } from "../lang/panic.ts";
import type { Ord, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import type { Ordering } from "../cmp/index.ts";
import { Iter, Peekable, isPresent, lend, pullBack, type ControlFlow, type ProductOps, type SumOps } from "./iter.ts";
import { of } from "./sources.ts";

/**
 * Drops an item that a method consumed without handing it on: with the glue the caller
 * gave, or as the source of the items would.
 */
export function release<T>(self: Iter<T>, value: T, dropItem: ((value: T) => void) | undefined): undefined {
  if (dropItem === undefined) return self.discard(value);
  dropItem(value);
  return undefined;
}

/**
 * Calls `call` in a method that took `self` by value: a panic that ends the call drops `held`,
 * then what `self` still holds, before it goes on, as Rust unwinds the method's frame.
 */
function owning<T, R>(self: Iter<T>, call: () => R, held?: () => void): R {
  try {
    return call();
  } catch (error) {
    unwinding(error, () => {
      held?.();
      self.drop();
    });
    throw error;
  }
}

export function nthBack<T>(self: Iter<T>, index: number, dropItem?: (value: T) => void): Option<T> {
  return self.nthBack(index, dropItem);
}

export function count<T>(self: Iter<T>, dropItem?: (value: T) => void): number {
  let total = 0;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return total;
    }
    release(self, unwrapSome(value), dropItem);
    total += 1;
  }
}

export function last<T>(self: Iter<T>, dropItem?: (value: T) => void): Option<T> {
  let last: Option<T> = null;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return last;
    }
    if (isPresent(last)) release(self, unwrapSome(last), dropItem);
    last = some(unwrapSome(value));
  }
}

export function nth<T>(self: Iter<T>, index: number, dropItem?: (value: T) => void): Option<T> {
  return self.nth(index, dropItem);
}

export function fold<T, U>(self: Iter<T>, initial: U, folder: (accumulator: U, value: T) => U): U {
  let accumulator = initial;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return accumulator;
    }
    const item = unwrapSome(value);
    accumulator = owning(self, () => folder(accumulator, item));
  }
}

export function reduce<T>(self: Iter<T>, reducer: (accumulator: T, value: T) => T): Option<T> {
  const first = self.next();
  if (!isPresent(first)) return null;
  return some(fold(self, unwrapSome(first), reducer));
}

export function forEach<T>(self: Iter<T>, visitor: (value: T) => void): undefined {
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return self.drop();
    const item = unwrapSome(value);
    owning(self, () => visitor(item));
  }
}

export function all<T>(self: Iter<T>, predicate: (value: T) => boolean): boolean {
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return true;
    if (!predicate(unwrapSome(value))) return false;
  }
}

export function any<T>(self: Iter<T>, predicate: (value: T) => boolean): boolean {
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return false;
    if (predicate(unwrapSome(value))) return true;
  }
}

export function find<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): Option<T> {
  while (true) {
    const value = self.next();
    if (!isPresent(value) || lend(unwrapSome(value), (held) => release(self, held, dropItem), predicate)) return value;
    release(self, unwrapSome(value), dropItem);
  }
}

export function findMap<T, U>(self: Iter<T>, mapper: (value: T) => Option<U>): Option<U> {
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return null;
    const mapped = mapper(unwrapSome(value));
    if (isPresent(mapped)) return mapped;
  }
}

export function position<T>(self: Iter<T>, predicate: (value: T) => boolean): Option<number> {
  let index = 0;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return null;
    if (predicate(unwrapSome(value))) return some(index);
    index += 1;
  }
}

export function rposition<T>(self: Iter<T>, predicate: (value: T) => boolean): Option<number> {
  const length = self.len();
  for (let index = length; index > 0; index -= 1) {
    const value = pullBack(self);
    if (isPresent(value) && predicate(unwrapSome(value))) return some(index - 1);
  }
  return null;
}

export function rfind<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): Option<T> {
  while (true) {
    const value = pullBack(self);
    if (!isPresent(value) || lend(unwrapSome(value), (held) => release(self, held, dropItem), predicate)) return value;
    release(self, unwrapSome(value), dropItem);
  }
}

export function rfold<T, U>(self: Iter<T>, initial: U, folder: (accumulator: U, value: T) => U): U {
  let accumulator = initial;
  while (true) {
    const value = pullBack(self);
    if (!isPresent(value)) return accumulator;
    const item = unwrapSome(value);
    accumulator = owning(self, () => folder(accumulator, item));
  }
}

export function max<T>(self: Iter<T>, ord: Ord<T>, dropItem?: (value: T) => void): Option<T> {
  return maxBy(self, (left, right) => ord.cmp(left, right), dropItem);
}

export function min<T>(self: Iter<T>, ord: Ord<T>, dropItem?: (value: T) => void): Option<T> {
  return minBy(self, (left, right) => ord.cmp(left, right), dropItem);
}

export function maxBy<T>(self: Iter<T>, compare: (left: T, right: T) => Ordering, dropItem?: (value: T) => void): Option<T> {
  const first = self.next();
  if (!isPresent(first)) return null;
  let best = unwrapSome(first);
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return some(best);
    }
    const inner = unwrapSome(value);
    const held = best;
    const ordering = owning(
      self,
      () => lend(inner, (lent) => release(self, lent, dropItem), (lent) => compare(held, lent)),
      () => release(self, held, dropItem),
    );
    if (ordering !== "Greater") {
      release(self, best, dropItem);
      best = inner;
    } else release(self, inner, dropItem);
  }
}

export function minBy<T>(self: Iter<T>, compare: (left: T, right: T) => Ordering, dropItem?: (value: T) => void): Option<T> {
  const first = self.next();
  if (!isPresent(first)) return null;
  let best = unwrapSome(first);
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return some(best);
    }
    const inner = unwrapSome(value);
    const held = best;
    const ordering = owning(
      self,
      () => lend(inner, (lent) => release(self, lent, dropItem), (lent) => compare(held, lent)),
      () => release(self, held, dropItem),
    );
    if (ordering === "Greater") {
      release(self, best, dropItem);
      best = inner;
    } else release(self, inner, dropItem);
  }
}

/** A key `key` makes is dropped with its item when the item loses, and once the method returns when it wins. */
export function maxByKey<T, K>(self: Iter<T>, key: (value: T) => K, ord: Ord<K>, dropItem?: (value: T) => void, dropKey?: (key: K) => void): Option<T> {
  const first = self.next();
  if (!isPresent(first)) return null;
  let best = unwrapSome(first);
  const drop = (lent: T) => release(self, lent, dropItem);
  let bestKey = owning(self, () => lend(best, drop, key));
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      dropKey?.(bestKey);
      return some(best);
    }
    const inner = unwrapSome(value);
    const held = best;
    const heldKey = bestKey;
    const dropBest = () => {
      dropKey?.(heldKey);
      drop(held);
    };
    const valueKey = owning(self, () => lend(inner, drop, key), dropBest);
    const ordering = owning(self, () => ord.cmp(heldKey, valueKey), () => {
      dropKey?.(valueKey);
      drop(inner);
      dropBest();
    });
    if (ordering !== "Greater") {
      dropBest();
      best = inner;
      bestKey = valueKey;
    } else {
      dropKey?.(valueKey);
      drop(inner);
    }
  }
}

/** A key `key` makes is dropped with its item when the item loses, and once the method returns when it wins. */
export function minByKey<T, K>(self: Iter<T>, key: (value: T) => K, ord: Ord<K>, dropItem?: (value: T) => void, dropKey?: (key: K) => void): Option<T> {
  const first = self.next();
  if (!isPresent(first)) return null;
  let best = unwrapSome(first);
  const drop = (lent: T) => release(self, lent, dropItem);
  let bestKey = owning(self, () => lend(best, drop, key));
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      dropKey?.(bestKey);
      return some(best);
    }
    const inner = unwrapSome(value);
    const held = best;
    const heldKey = bestKey;
    const dropBest = () => {
      dropKey?.(heldKey);
      drop(held);
    };
    const valueKey = owning(self, () => lend(inner, drop, key), dropBest);
    const ordering = owning(self, () => ord.cmp(heldKey, valueKey), () => {
      dropKey?.(valueKey);
      drop(inner);
      dropBest();
    });
    if (ordering === "Greater") {
      dropBest();
      best = inner;
      bestKey = valueKey;
    } else {
      dropKey?.(valueKey);
      drop(inner);
    }
  }
}

export function sum<T>(self: Iter<T>, numeric: SumOps<T>): T {
  return fold(self, numeric.sumIdentity, numeric.add);
}

export function product<T>(self: Iter<T>, numeric: ProductOps<T>): T {
  return fold(self, numeric.productIdentity, numeric.mul);
}

/** A fold of what the options hold, which ends at the first `None` and is `None`. */
function foldSome<T>(self: Iter<Option<T>>, initial: T, combine: (total: T, value: T) => T): Option<T> {
  let total = initial;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return some(total);
    }
    const held = unwrapSome(value);
    if (!isPresent(held)) {
      self.drop();
      return null;
    }
    total = combine(total, unwrapSome(held));
  }
}

/** A fold of what the results hold, which ends at the first `Err` and is that error. */
function foldOk<T, E>(self: Iter<Result<T, E>>, initial: T, combine: (total: T, value: T) => T): Result<T, E> {
  let total = initial;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return { ok: true, value: total };
    }
    const held = unwrapSome(value);
    if (!held.ok) {
      self.drop();
      return held;
    }
    total = combine(total, held.value);
  }
}

export function sumOptions<T>(self: Iter<Option<T>>, numeric: SumOps<T>): Option<T> {
  return foldSome(self, numeric.sumIdentity, numeric.add);
}

export function productOptions<T>(self: Iter<Option<T>>, numeric: ProductOps<T>): Option<T> {
  return foldSome(self, numeric.productIdentity, numeric.mul);
}

export function sumResults<T, E>(self: Iter<Result<T, E>>, numeric: SumOps<T>): Result<T, E> {
  return foldOk(self, numeric.sumIdentity, numeric.add);
}

export function productResults<T, E>(self: Iter<Result<T, E>>, numeric: ProductOps<T>): Result<T, E> {
  return foldOk(self, numeric.productIdentity, numeric.mul);
}

/** A panic of `predicate` drops the item it was lent, then what `self` still holds, then the two collections, the second first, as Rust unwinds the fold and then `partition`. */
export function partition<T>(self: Iter<T>, predicate: (value: T) => boolean, dropItem?: (value: T) => void): [T[], T[]] {
  const accepted: T[] = [];
  const rejected: T[] = [];
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return [accepted, rejected];
    }
    const inner = unwrapSome(value);
    let accepts: boolean;
    try {
      accepts = lend(inner, (held) => release(self, held, dropItem), predicate);
    } catch (error) {
      unwinding(error, () => {
        self.drop();
        for (const held of [...rejected, ...accepted]) release(self, held, dropItem);
      });
      throw error;
    }
    (accepts ? accepted : rejected).push(inner);
  }
}

export function unzip<A, B>(self: Iter<[A, B]>): [A[], B[]] {
  const left: A[] = [];
  const right: B[] = [];
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return [left, right];
    }
    const pair = unwrapSome(value);
    left.push(pair[0]);
    right.push(pair[1]);
  }
}

export function unzipWith<A, B, C, D>(self: Iter<[A, B]>, leftCollector: (values: Iter<A>) => C, rightCollector: (values: Iter<B>) => D): [C, D] {
  const [left, right] = unzip(self);
  return [leftCollector(of(left)), rightCollector(of(right))];
}

export function tryFoldOption<T, U>(self: Iter<T>, initial: U, folder: (accumulator: U, value: T) => Option<U>): Option<U> {
  let accumulator = initial;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return some(accumulator);
    const result = folder(accumulator, unwrapSome(value));
    if (!isPresent(result)) return null;
    accumulator = unwrapSome(result);
  }
}

export function tryFoldResult<T, U, E>(self: Iter<T>, initial: U, folder: (accumulator: U, value: T) => Result<U, E>): Result<U, E> {
  let accumulator = initial;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return { ok: true, value: accumulator };
    const result = folder(accumulator, unwrapSome(value));
    if (!result.ok) return result;
    accumulator = result.value;
  }
}

export function tryForEachOption<T>(self: Iter<T>, visitor: (value: T) => Option<undefined>): Option<undefined> {
  return tryFoldOption<T, undefined>(self,
    undefined,
    (_state, value) => visitor(value),
  );
}

export function tryForEachResult<T, E>(self: Iter<T>, visitor: (value: T) => Result<undefined, E>): Result<undefined, E> {
  return tryFoldResult<T, undefined, E>(self,
    undefined,
    (_state, value) => visitor(value),
  );
}

export function tryFoldControlFlow<T, U, B>(self: Iter<T>, initial: U, folder: (accumulator: U, value: T) => ControlFlow<B, U>): ControlFlow<B, U> {
  let accumulator = initial;
  while (true) {
    const value = self.next();
    if (!isPresent(value)) return { tag: "Continue", "0": accumulator };
    const result = folder(accumulator, unwrapSome(value));
    if (result.tag === "Break") return result;
    accumulator = result["0"];
  }
}

export function tryForEachControlFlow<T, B>(self: Iter<T>, visitor: (value: T) => ControlFlow<B, void>): ControlFlow<B, void> {
  return tryFoldControlFlow<T, void, B>(self,
    undefined,
    (_state, value) => visitor(value),
  );
}

export function next<T>(self: Iter<T>): Option<T> {
  return self.next();
}

export function nextBack<T>(self: Iter<T>): Option<T> {
  return self.nextBack();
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
