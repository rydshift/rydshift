// `BTreeMap`, over a port of Rust's B-tree (`tree/`): a key is compared with the keys a search
// in Rust's tree of the same shape compares it with, in the same order, so a key type's `cmp`
// is called exactly as Rust calls it.

import type { Ord, PartialEq, PartialOrd } from "../../lang/traits.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import { ref } from "../../lang/ref.ts";
import type { ArrayIter, UncountedIter } from "../../iter/iter.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { type Bound, endOf, startOf } from "../../ops/bound.ts";
import { FORMATTED, LITERAL, panic, unwinding, withCleanup } from "../../lang/panic.ts";
import type { Location } from "../../lang/location.ts";
import { stdLocations } from "../../lang/std-locations.ts";
import { greaterThan } from "../../cmp/cmp.ts";
import { of, uncounted } from "../../iter/sources.ts";
import { dropEach } from "../../vec/element.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { entriesByValue, keysByValue, type MapHalf, valuesByValue } from "../map-half.ts";
import {
  type Handle,
  Node,
  at,
  firstLeafEdge,
  insertRecursing,
  keyAt,
  lastLeafEdge,
  len as nodeLen,
  nextBackKv,
  nextKv,
  nextLeafEdge,
  pairsInDropOrder,
  popInternalLevel,
  push,
  pushInternalLevel,
  valueAt,
} from "./tree/node.ts";
import { removeKvTracking } from "./tree/remove.ts";
import { type Compare, type SearchBound, leafEdgesSpanning, searchTree } from "./tree/search.ts";
import { countPairs, splitOff as splitTree } from "./tree/bulk.ts";
import { consume } from "../../iter/consume.ts";

export class BTreeMap<K, V> implements Iterable<[K, V]> {
  root: Node<K, V> | null = null;
  length = 0;
  constructor(public readonly keyOrd: Ord<K>) {}
  [Symbol.iterator](): Iterator<[K, V]> {
    return pairs(this)[Symbol.iterator]();
  }
}

export type Borrow<Value, Borrowed> = { borrow(value: Value): Borrowed };

export function newBTreeMap<K, V>(keyOrd: Ord<K>): BTreeMap<K, V> {
  return new BTreeMap(keyOrd);
}

/** How a key sought compares with a stored one: Rust's `key.cmp(stored)`. */
export function compareOf<K, V>(self: BTreeMap<K, V>): Compare<K> {
  return (sought, stored) => self.keyOrd.cmp(sought, stored);
}

/** The pairs right of `from` up to the edge `to`, in order. */
function between<K, V>(from: Handle<K, V>, to: Handle<K, V> | null): Handle<K, V>[] {
  const found: Handle<K, V>[] = [];
  let edge = from;
  while (to === null || edge.node !== to.node || edge.index !== to.index) {
    const kv = nextKv(edge);
    if (kv === null) break;
    found.push(kv);
    edge = nextLeafEdge(kv);
  }
  return found;
}

/** Every pair of the map, in order. */
export function handles<K, V>(self: BTreeMap<K, V>): Handle<K, V>[] {
  return self.root === null ? [] : between(firstLeafEdge(self.root), null);
}

export function pairs<K, V>(self: BTreeMap<K, V>): [K, V][] {
  return handles(self).map((kv): [K, V] => [keyAt(kv), valueAt(kv)]);
}

export function place<K, V>(kv: Handle<K, V>): Ref<V> {
  return ref(() => at(kv.node.values, kv.index), (value) => {
    kv.node.values[kv.index] = value;
  });
}

/** The pair of `key`, or the leaf edge it would go at; null for a map with no tree yet. */
export function search<K, V>(
  self: BTreeMap<K, V>,
  key: K,
): { found: true; kv: Handle<K, V> } | { found: false; edge: Handle<K, V> | null } {
  if (self.root === null) return { found: false, edge: null };
  return searchTree(self.root, key, compareOf(self));
}

export function searchBorrowed<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
): ReturnType<typeof searchTree<K, V, Q>> | { found: false; edge: null } {
  if (self.root === null) return { found: false, edge: null };
  return searchTree(self.root, key, (sought, stored) => ordered.cmp(sought, borrowing.borrow(stored)));
}

/** Inserts a pair at the leaf edge `edge`, or into a new root where there is no tree. */
export function insertAtEdge<K, V>(self: BTreeMap<K, V>, edge: Handle<K, V> | null, key: K, value: V): Handle<K, V> {
  self.length += 1;
  if (edge === null || self.root === null) {
    const leaf = new Node<K, V>(0);
    self.root = leaf;
    return push(leaf, key, value);
  }
  return insertRecursing(edge, key, value, (split) => {
    const root = pushInternalLevel(split.left);
    push(root, split.key, split.value, split.right);
    self.root = root;
  });
}

/** Removes the pair `kv`, and says where the leaf edge it leaves is. */
export function removeAt<K, V>(self: BTreeMap<K, V>, kv: Handle<K, V>): { key: K; value: V; position: Handle<K, V> } {
  let emptied = false;
  const removed = removeKvTracking(kv, () => {
    emptied = true;
  });
  self.length -= 1;
  if (emptied && self.root !== null) self.root = popInternalLevel(self.root);
  return removed;
}

export function storedKey<K, V>(self: BTreeMap<K, V>, key: K): Option<K> {
  const result = search(self, key);
  return result.found ? some(keyAt(result.kv)) : null;
}

export function storedKeyBorrowed<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
): Option<K> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  return result.found ? some(keyAt(result.kv)) : null;
}

/** Inserts the pair, or replaces the value of an equal key, which keeps its key. */
export function insertUndropped<K, V>(self: BTreeMap<K, V>, key: K, value: V): Option<V> {
  const result = search(self, key);
  if (result.found) {
    const previous = valueAt(result.kv);
    result.kv.node.values[result.kv.index] = value;
    return some(previous);
  }
  insertAtEdge(self, result.edge, key, value);
  return null;
}

/**
 * Inserts the pair, or replaces the value of an equal key, which keeps its key: the key given
 * is dropped when the entry is made, before the value is set, and a panic of that drop drops the
 * value as it unwinds. A comparison that panics drops the key given, then the value.
 */
export function insert<K, V>(self: BTreeMap<K, V>, key: K, value: V, drops?: EntryDrops<K, V>): Option<V> {
  const result = searching(self, key, () => {
    withCleanup(() => drops?.key?.(key), () => drops?.value?.(value));
  });
  if (result.found) {
    try {
      drops?.key?.(key);
    } catch (error) {
      unwinding(error, () => drops?.value?.(value));
      throw error;
    }
    const previous = valueAt(result.kv);
    result.kv.node.values[result.kv.index] = value;
    return some(previous);
  }
  insertAtEdge(self, result.edge, key, value);
  return null;
}

/** Searches for `key`; a comparison that panics runs `unwound` as it unwinds. */
export function searching<K, V>(self: BTreeMap<K, V>, key: K, unwound: () => void): ReturnType<typeof search<K, V>> {
  try {
    return search(self, key);
  } catch (error) {
    unwinding(error, unwound);
    throw error;
  }
}


export function get<K, V>(self: BTreeMap<K, V>, key: K): Option<V> {
  const result = search(self, key);
  return result.found ? some(valueAt(result.kv)) : null;
}

export function getBorrowed<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
): Option<V> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  return result.found ? some(valueAt(result.kv)) : null;
}

export function getMut<K, V>(self: BTreeMap<K, V>, key: K): Option<Ref<V>> {
  const result = search(self, key);
  return result.found ? some(place(result.kv)) : null;
}

export function getMutBorrowed<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
): Option<Ref<V>> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  return result.found ? some(place(result.kv)) : null;
}

export function removeEntry<K, V>(self: BTreeMap<K, V>, key: K): Option<[K, V]> {
  const result = search(self, key);
  if (!result.found) return null;
  const removed = removeAt(self, result.kv);
  return some([removed.key, removed.value]);
}

export function removeEntryBorrowed<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
): Option<[K, V]> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  if (!result.found) return null;
  const removed = removeAt(self, result.kv);
  return some([removed.key, removed.value]);
}

export function removeBorrowed<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
  drops?: EntryDrops<K, V>,
): Option<V> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  if (!result.found) return null;
  const removed = removeAt(self, result.kv);
  drops?.key?.(removed.key);
  return some(removed.value);
}

/**
 * Removes the pair of `key`, dropping its key, and gives back its value. A key whose destructor
 * panics loses the value with it, as Rust's closure that drops it loses its return.
 */
export function remove<K, V>(self: BTreeMap<K, V>, key: K, drops?: EntryDrops<K, V>): Option<V> {
  const result = search(self, key);
  if (!result.found) return null;
  const removed = removeAt(self, result.kv);
  drops?.key?.(removed.key);
  return some(removed.value);
}

export function indexBTreeMap<K, V>(self: BTreeMap<K, V>, key: K, at?: Location): V {
  const result = search(self, key);
  if (!result.found) panic("no entry found for key", LITERAL, "report", at);
  return valueAt(result.kv);
}

export function containsKey<K, V>(self: BTreeMap<K, V>, key: K): boolean {
  return search(self, key).found;
}

export function containsKeyBorrowed<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
): boolean {
  return searchBorrowed(self, key, borrowing, ordered).found;
}

export function len<K, V>(self: BTreeMap<K, V>): number {
  return self.length;
}

export function isEmpty<K, V>(self: BTreeMap<K, V>): boolean {
  return self.length === 0;
}

/** Drops a pair as Rust drops a tuple: its value goes even when its key's destructor panics. */
export function dropPair<K, V>(drops: EntryDrops<K, V> | undefined): ((pair: [K, V]) => void) | undefined {
  if (drops === undefined) return undefined;
  return ([key, value]) => withCleanup(() => drops.key?.(key), () => drops.value?.(value));
}

/** The map's pairs in the order dropping it drops them. */
export function dropOrder<K, V>(self: BTreeMap<K, V>): [K, V][] {
  return self.root === null ? [] : pairsInDropOrder(self.root);
}

/** Empties the map, dropping its pairs as dropping the map does. */
export function clear<K, V>(self: BTreeMap<K, V>, drops?: EntryDrops<K, V>): undefined {
  const taken = dropOrder(self);
  self.root = null;
  self.length = 0;
  const dropped = dropPair(drops);
  if (dropped !== undefined) dropEach(taken, dropped);
}

export function keys<K, V>(self: BTreeMap<K, V>): ArrayIter<K> {
  return of(handles(self).map(keyAt));
}

export function valuesBTreeMap<K, V>(self: BTreeMap<K, V>): ArrayIter<V> {
  return of(handles(self).map(valueAt));
}

export function valuesMut<K, V>(self: BTreeMap<K, V>): ArrayIter<Ref<V>> {
  return of(handles(self).map(place));
}

export function iter<K, V>(self: BTreeMap<K, V>): ArrayIter<[K, V]> {
  return of(pairs(self));
}

/** The map turned into an iterator of its pairs, which drops by `drops` those it still holds as it drops. */
export function intoIter<K, V>(self: BTreeMap<K, V>, drops?: EntryDrops<K, V>): ArrayIter<[K, V]> {
  return entriesByValue(pairs(self), drops);
}

/** `into_keys`: the map's keys by value, each value dropped as its key is taken. */
export function intoKeys<K, V>(self: BTreeMap<K, V>, drops?: EntryDrops<K, V>): MapHalf<K, V, K> {
  return keysByValue(intoIter(self, drops), drops);
}

/** `into_values`: the map's values by value, each key dropped as its value is taken. */
export function intoValues<K, V>(self: BTreeMap<K, V>, drops?: EntryDrops<K, V>): MapHalf<K, V, V> {
  return valuesByValue(intoIter(self, drops), drops);
}

export function iterMut<K, V>(self: BTreeMap<K, V>): ArrayIter<[K, Ref<V>]> {
  return of(handles(self).map((kv): [K, Ref<V>] => [keyAt(kv), place(kv)]));
}

export function valuesMutValue<K, V>(self: BTreeMap<K, V>): ArrayIter<V> {
  return valuesBTreeMap(self);
}

export function iterMutValue<K, V>(self: BTreeMap<K, V>): ArrayIter<[K, V]> {
  return iter(self);
}

export function drain<K, V>(self: BTreeMap<K, V>, dropEntry?: (entry: [K, V]) => void): ArrayIter<[K, V]> {
  const taken = pairs(self);
  self.root = null;
  self.length = 0;
  return of(taken, dropEntry);
}

/**
 * Removes the pairs `keep` says not to keep, front to back, as `extract_if` over the whole map
 * does, and drops each as it goes. A panic of `keep` or of a destructor stops it there.
 */
function extracting<K, V>(
  self: BTreeMap<K, V>,
  keep: (kv: Handle<K, V>) => boolean,
  drops?: EntryDrops<K, V>,
): undefined {
  if (self.root === null) return;
  const dropped = dropPair(drops);
  let edge: Handle<K, V> | null = firstLeafEdge(self.root);
  while (edge !== null) {
    const kv: Handle<K, V> | null = nextKv(edge);
    if (kv === null) return;
    if (keep(kv)) {
      edge = nextLeafEdge(kv);
      continue;
    }
    const removed: { key: K; value: V; position: Handle<K, V> } = removeAt(self, kv);
    edge = removed.position;
    dropped?.([removed.key, removed.value]);
  }
}

export function retain<K, V>(self: BTreeMap<K, V>, predicate: (key: K, value: Ref<V>) => boolean, drops?: EntryDrops<K, V>): undefined {
  extracting(self, (kv) => predicate(keyAt(kv), place(kv)), drops);
}

export function retainValue<K, V>(self: BTreeMap<K, V>, predicate: (key: K, value: V) => boolean, drops?: EntryDrops<K, V>): undefined {
  extracting(self, (kv) => predicate(keyAt(kv), valueAt(kv)), drops);
}

/**
 * Inserts each pair in turn; one whose key is there replaces its value, which is dropped. A
 * comparison that panics drops the pair it was inserting, then the pairs left in `entries`.
 */
export function extend<K, V>(self: BTreeMap<K, V>, entries: Iterable<[K, V]>, drops?: EntryDrops<K, V>): undefined {
  return consume(entries, ([key, value]) => {
    const previous = insert(self, key, value, drops);
    if (previous !== null && drops?.value !== undefined) drops.value(unwrapSome<V>(previous));
  });
}

/**
 * The pairs in `bounds`. Ends that are both excluded and equal, by `PartialEq::eq`, panic, then a
 * start past the end, as `PartialOrd::gt` of the bounds says; then the tree is searched for both
 * ends at once, comparing nothing once they part.
 */
export function range<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  order: PartialOrd<K>,
  equal: PartialEq<K>,
): UncountedIter<[K, V]> {
  return rangeIn(self, bounds, "BTreeMap", order, equal);
}

/** `range` of the map, or of the set it holds the elements of, whose name a panic says. */
export function rangeIn<K, V>(
  self: BTreeMap<K, V>,
  bounds: RangeBounds<K>,
  collectionName: "BTreeMap" | "BTreeSet",
  order: PartialOrd<K>,
  equal: PartialEq<K>,
): UncountedIter<[K, V]> {
  // A map that has never held a pair has no tree, and its range checks nothing.
  if (self.root === null) return uncounted<[K, V]>([]);
  const start = startOf(bounds);
  const end = endOf(bounds);
  const sites = stdLocations().collections;
  const map = collectionName === "BTreeMap";
  if (start.tag === "Excluded" && end.tag === "Excluded" && equal.eq(start[0], end[0], sites.btreeRangeEqualCompare)) {
    panic(`range start and end are equal and excluded in ${collectionName}`, FORMATTED, "report", map ? sites.btreeRangeEqualExcluded : sites.btreeSetRangeEqualExcluded);
  }
  if (start.tag !== "Unbounded" && end.tag !== "Unbounded" && greaterThan(order, start[0], end[0], sites.btreeRangeGreaterCompare)) {
    panic(`range start is greater than range end in ${collectionName}`, FORMATTED, "report", map ? sites.btreeRangeReversed : sites.btreeSetRangeReversed);
  }
  const edges = leafEdgesSpanning(self.root, searchBound(start), searchBound(end), compareOf(self));
  if (edges === null) return uncounted<[K, V]>([]);
  return uncounted(between(edges[0], edges[1]).map((kv): [K, V] => [keyAt(kv), valueAt(kv)]));
}

/** What the tree is searched for at one end of a range. */
function searchBound<K>(bound: Bound<K>): SearchBound<K> {
  if (bound.tag === "Unbounded") return { kind: "all included" };
  return bound.tag === "Included" ? { kind: "included", key: bound[0] } : { kind: "excluded", key: bound[0] };
}

function firstKv<K, V>(self: BTreeMap<K, V>): Handle<K, V> | null {
  if (self.root === null) return null;
  const edge = firstLeafEdge(self.root);
  return edge.index < nodeLen(edge.node) ? edge : null;
}

function lastKv<K, V>(self: BTreeMap<K, V>): Handle<K, V> | null {
  if (self.root === null) return null;
  return nextBackKv(lastLeafEdge(self.root));
}

export function firstKeyValue<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const kv = firstKv(self);
  return kv === null ? null : some([keyAt(kv), valueAt(kv)]);
}

export function lastKeyValue<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const kv = lastKv(self);
  return kv === null ? null : some([keyAt(kv), valueAt(kv)]);
}

export function popFirst<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const kv = firstKv(self);
  if (kv === null) return null;
  const removed = removeAt(self, kv);
  return some([removed.key, removed.value]);
}

export function popLast<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const kv = lastKv(self);
  if (kv === null) return null;
  const removed = removeAt(self, kv);
  return some([removed.key, removed.value]);
}

/** Moves the pairs from `key` on into a new map. */
export function splitOff<K, V>(self: BTreeMap<K, V>, key: K): BTreeMap<K, V> {
  const upper = new BTreeMap<K, V>(self.keyOrd);
  if (self.root === null || self.length === 0) return upper;
  const total = self.length;
  const [left, right] = splitTree(self.root, key, compareOf(self));
  self.root = left;
  upper.root = right;
  upper.length = countPairs(right);
  self.length = total - upper.length;
  return upper;
}
