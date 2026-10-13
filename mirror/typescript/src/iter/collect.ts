import { HashMap, extend as extendHashMap, newHashMap } from "../collections/hash-map/hash-map.ts";
import { HashSet, extend as extendHashSet, newHashSet } from "../collections/hash-set/hash-set.ts";
import { BTreeMap, extend as extendBTreeMap, newBTreeMap } from "../collections/btree-map/btree-map.ts";
import { BTreeSet, extend as extendBTreeSet, newBTreeSet } from "../collections/btree-set/btree-set.ts";
import { VecDeque, from as fromVecDeque } from "../collections/vec-deque/vec-deque.ts";
import { BinaryHeap, from as fromBinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import type { Hash, Ord, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { Iter, isPresent } from "./iter.ts";
import { fold } from "./consumers.ts";
import { of } from "./sources.ts";

export function collectVec<T>(self: Iter<T>): T[] {
  const values: T[] = [];
  while (true) {
    const value = self.next();
    if (!isPresent(value)) {
      self.drop();
      return values;
    }
    values.push(unwrapSome(value));
  }
}

export function collectString(self: Iter<string>): string {
  return fold(self, "", (text, part) => text + part);
}

export function collectHashMap<K, V>(self: Iter<[K, V]>, hash: Hash<K>, eq: PartialEq<K>): HashMap<K, V> {
  const map = newHashMap<K, V>(hash, eq);
  extendHashMap(map, self);
  self.drop();
  return map;
}

export function collectHashSet<T>(self: Iter<T>, hash: Hash<T>, eq: PartialEq<T>): HashSet<T> {
  const set = newHashSet(hash, eq);
  extendHashSet(set, self);
  self.drop();
  return set;
}

export function collectBTreeMap<K, V>(self: Iter<[K, V]>, ord: Ord<K>): BTreeMap<K, V> {
  const map = newBTreeMap<K, V>(ord);
  extendBTreeMap(map, self);
  self.drop();
  return map;
}

export function collectBTreeSet<T>(self: Iter<T>, ord: Ord<T>): BTreeSet<T> {
  const set = newBTreeSet(ord);
  extendBTreeSet(set, self);
  self.drop();
  return set;
}

export function collectVecDeque<T>(self: Iter<T>): VecDeque<T> {
  return fromVecDeque(self);
}

export function collectBinaryHeap<T>(self: Iter<T>, ord: Ord<T>): BinaryHeap<T> {
  return fromBinaryHeap(self, ord);
}

export function collectUnit<T>(self: Iter<T>): undefined {
  while (isPresent(self.next())) {
    // Consuming the iterator is the observable behavior.
  }
  return self.drop();
}

/**
 * Collects until an item is `None`. Stopping there drops the rest of the iterator and then
 * what was gathered, in order.
 */
export function collectOption<U>(self: Iter<Option<U>>, dropItem?: (value: U) => void): Option<U[]> {
  const values: U[] = [];
  while (true) {
    const next = self.next();
    if (!isPresent(next)) return some(values);
    const value = unwrapSome(next);
    if (!isPresent(value)) {
      stopCollecting(self, values, dropItem);
      return null;
    }
    values.push(unwrapSome(value));
  }
}

export function stopCollecting<T, U>(self: Iter<T>, gathered: U[], dropItem?: (value: U) => void): undefined {
  try {
    self.drop();
  } finally {
    if (dropItem !== undefined) {
      for (const value of gathered) dropItem(value);
    }
  }
}

export function collectOptionVec<U>(self: Iter<Option<U>>, dropItem?: (value: U) => void): Option<U[]> {
  return collectOption(self, dropItem);
}

export function collectOptionString(self: Iter<Option<string>>): Option<string> {
  const values = collectOption(self);
  return isPresent(values) ? some(unwrapSome(values).join("")) : null;
}

export function collectOptionHashMap<K, V>(self: Iter<Option<[K, V]>>, hash: Hash<K>, eq: PartialEq<K>): Option<HashMap<K, V>> {
  const values = collectOption(self);
  return isPresent(values)
    ? some(collectHashMap(of(unwrapSome(values)), hash, eq))
    : null;
}

export function collectOptionHashSet<T>(self: Iter<Option<T>>, hash: Hash<T>, eq: PartialEq<T>): Option<HashSet<T>> {
  const values = collectOption(self);
  return isPresent(values)
    ? some(collectHashSet(of(unwrapSome(values)), hash, eq))
    : null;
}

export function collectOptionBTreeMap<K, V>(self: Iter<Option<[K, V]>>, ord: Ord<K>): Option<BTreeMap<K, V>> {
  const values = collectOption(self);
  return isPresent(values)
    ? some(collectBTreeMap(of(unwrapSome(values)), ord))
    : null;
}

export function collectOptionBTreeSet<T>(self: Iter<Option<T>>, ord: Ord<T>): Option<BTreeSet<T>> {
  const values = collectOption(self);
  return isPresent(values)
    ? some(collectBTreeSet(of(unwrapSome(values)), ord))
    : null;
}

export function collectOptionVecDeque<T>(self: Iter<Option<T>>): Option<VecDeque<T>> {
  const values = collectOption(self);
  return isPresent(values) ? some(fromVecDeque(unwrapSome(values))) : null;
}

export function collectOptionUnit(self: Iter<Option<void>>): Option<void> {
  while (true) {
    const next = self.next();
    if (!isPresent(next)) return some<void>(undefined);
    if (!isPresent(unwrapSome(next))) return null;
  }
}

export function collectOptionBinaryHeap<T>(self: Iter<Option<T>>, ord: Ord<T>): Option<BinaryHeap<T>> {
  const values = collectOption(self);
  return isPresent(values)
    ? some(fromBinaryHeap(unwrapSome(values), ord))
    : null;
}

/**
 * Collects until an item is an `Err`. Stopping there drops the rest of the iterator and
 * then what was gathered, in order.
 */
export function collectResult<U, E>(self: Iter<Result<U, E>>, dropItem?: (value: U) => void): Result<U[], E> {
  const values: U[] = [];
  while (true) {
    const next = self.next();
    if (!isPresent(next)) return { ok: true, value: values };
    const result = unwrapSome(next);
    if (!result.ok) {
      stopCollecting(self, values, dropItem);
      return result;
    }
    values.push(result.value);
  }
}

export function collectResultVec<U, E>(self: Iter<Result<U, E>>, dropItem?: (value: U) => void): Result<U[], E> {
  return collectResult(self, dropItem);
}

export function collectResultString<E>(self: Iter<Result<string, E>>): Result<string, E> {
  const result = collectResult(self);
  return result.ok ? { ok: true, value: result.value.join("") } : result;
}

export function collectResultHashMap<K, V, E>(self: Iter<Result<[K, V], E>>, hash: Hash<K>, eq: PartialEq<K>): Result<HashMap<K, V>, E> {
  const result = collectResult(self);
  return result.ok
    ? { ok: true, value: collectHashMap(of(result.value), hash, eq) }
    : result;
}

export function collectResultHashSet<T, E>(self: Iter<Result<T, E>>, hash: Hash<T>, eq: PartialEq<T>): Result<HashSet<T>, E> {
  const result = collectResult(self);
  return result.ok
    ? { ok: true, value: collectHashSet(of(result.value), hash, eq) }
    : result;
}

export function collectResultBTreeMap<K, V, E>(self: Iter<Result<[K, V], E>>, ord: Ord<K>): Result<BTreeMap<K, V>, E> {
  const result = collectResult(self);
  return result.ok
    ? { ok: true, value: collectBTreeMap(of(result.value), ord) }
    : result;
}

export function collectResultBTreeSet<T, E>(self: Iter<Result<T, E>>, ord: Ord<T>): Result<BTreeSet<T>, E> {
  const result = collectResult(self);
  return result.ok
    ? { ok: true, value: collectBTreeSet(of(result.value), ord) }
    : result;
}

export function collectResultVecDeque<T, E>(self: Iter<Result<T, E>>): Result<VecDeque<T>, E> {
  const result = collectResult(self);
  return result.ok
    ? { ok: true, value: fromVecDeque(result.value) }
    : result;
}

export function collectResultUnit<E>(self: Iter<Result<void, E>>): Result<void, E> {
  while (true) {
    const next = self.next();
    if (!isPresent(next)) return { ok: true, value: undefined };
    const result = unwrapSome(next);
    if (!result.ok) return result;
  }
}

export function collectResultBinaryHeap<T, E>(self: Iter<Result<T, E>>, ord: Ord<T>): Result<BinaryHeap<T>, E> {
  const result = collectResult(self);
  return result.ok
    ? { ok: true, value: fromBinaryHeap(result.value, ord) }
    : result;
}
