// `HashMap`: each operation hashes the key it is given once, with a hasher its state builds, and
// compares it with stored keys in the order Rust's does; the map grows, and hashes every key
// again, when Rust's does. Where its entries are kept is the store's (`store/`): in the order of
// insertion for a hasher no program sees, and in Rust's table for any other.

import type { Default, Hash, PartialEq } from "../../lang/traits.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import { ref } from "../../lang/ref.ts";
import { type ArrayIter, Iter, owning } from "../../iter/iter.ts";
import { forEach } from "../../iter/consumers.ts";
import { LITERAL, panic, unwinding, withCleanup } from "../../lang/panic.ts";
import type { Location } from "../../lang/location.ts";
import { of } from "../../iter/sources.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { entriesByValue, keysByValue, type MapHalf, valuesByValue } from "../map-half.ts";
import { type BuildHasher, hashOne } from "../../hash/build.ts";
import { stdAt, type StdSite } from "../../lang/std-site.ts";
import {
	HASH_MAP_EQUIVALENT_KEY,
	HASH_MAP_EXTEND_FOR_EACH,
	HASH_MAP_EXTEND_HALF_SIZE_HINT,
	HASH_MAP_EXTEND_SIZE_HINT,
} from "../../lang/std-locations.ts";
import { BuildHasherRandomState, type RandomState, newRandomState } from "../../hash/random.ts";
import { type HashDrain, drainStore } from "./drain.ts";
import type { Group } from "./raw/group.ts";
import { bucketMaskToCapacity, withCapacity as tableWithCapacity } from "./raw/table.ts";
import { bucketsFor, hashCapacityOverflow } from "./raw/capacity.ts";
import { type Count, exactCount } from "../../vec/capacity.ts";
import { reservation as reservationResult, type TryReserveError } from "../try-reserve-error/try-reserve-error.ts";
import type { Result } from "../../result/index.ts";
import { InsertedStore } from "./store/inserted.ts";
import { ProbedStore } from "./store/probed.ts";
import type { Located, Pair, Store } from "./store/store.ts";

export type { Pair } from "./store/store.ts";

export interface PrimitiveKeyRecord {
  readonly primitiveKey?: boolean;
}
declare module "../../lang/traits.ts" {
  interface Hash<T> extends PrimitiveKeyRecord {}
}

export class HashMap<K, V, S> implements Iterable<[K, V]> {
  constructor(
    public readonly keyHash: Hash<K>,
    public readonly keyEq: PartialEq<K>,
    /** What builds its hashers: the map's `S`. */
    public readonly state: S,
    public readonly build: BuildHasher<S>,
    public readonly store: Store<K, V>,
  ) {}

  [Symbol.iterator](): Iterator<[K, V]> {
    return this.store.entries().map(({ pair }): [K, V] => [pair.key, pair.value])[Symbol.iterator]();
  }
}

/** A map for `capacity` entries, kept where `build` says a map of its hashes keeps them. */
function made<K, V, S>(
  capacity: Count,
  state: S,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): HashMap<K, V, S> {
  const size = layout === undefined ? undefined : Number(layout.size);
  let store: Store<K, V>;
  if (build.random === true) {
    const empty = exactCount(capacity) === 0n;
    const buckets = empty ? 1 : bucketsFor(capacity, group, size);
    const room = empty ? 0 : bucketMaskToCapacity(buckets - 1);
    store = new InsertedStore<K, V>(group, size, keyHash.primitiveKey === true, buckets - 1, room);
  } else {
    store = new ProbedStore<K, V>(tableWithCapacity<Pair<K, V>>(capacity, group, size));
  }
  return new HashMap(keyHash, keyEq, state, build, store);
}

export function newHashMap<K, V>(keyHash: Hash<K>, keyEq: PartialEq<K>, layout: SortLayout | undefined, group: Group): HashMap<K, V, RandomState> {
  return made(0, newRandomState(), keyHash, keyEq, BuildHasherRandomState, layout, group);
}

export function withCapacity<K, V>(
  capacity: Count,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  layout: SortLayout | undefined,
  group: Group,
): HashMap<K, V, RandomState> {
  return made(capacity, newRandomState(), keyHash, keyEq, BuildHasherRandomState, layout, group);
}

export function withHasher<K, V, S>(
  state: S,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): HashMap<K, V, S> {
  return made(0, state, keyHash, keyEq, build, layout, group);
}

export function withCapacityAndHasher<K, V, S>(
  capacity: Count,
  state: S,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): HashMap<K, V, S> {
  return made(capacity, state, keyHash, keyEq, build, layout, group);
}

/** A map of a hasher `S::default()` makes. */
export function withDefaultHasher<K, V, S>(
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  stateDefault: Default<S>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): HashMap<K, V, S> {
  return made(0, stateDefault.default(), keyHash, keyEq, build, layout, group);
}

/** The hash of `key`: for a store that reads none, none, which nothing can see. */
export function hashOf<K, V, S>(self: HashMap<K, V, S>, key: K): bigint {
  return self.store.hashed ? hashOne(self.build, self.state, key, self.keyHash) : 0n;
}

/** What hashes a stored entry's key again when the store moves it. */
function rehash<K, V, S>(self: HashMap<K, V, S>): (pair: Pair<K, V>) => bigint {
  return (pair) => hashOf(self, pair.key);
}

/** Drops an entry the map drops itself, as Rust drops a tuple: its value goes even when its key's destructor panics. */
function pairDrop<K, V>(drops: EntryDrops<K, V> | undefined): ((pair: Pair<K, V>) => void) | undefined {
  if (drops === undefined) return undefined;
  return (pair) => withCleanup(() => drops.key?.(pair.key), () => drops.value?.(pair.value));
}

/** Makes room for `additional` entries, hashing every key again when entries move. */
export function reserveFor<K, V, S>(self: HashMap<K, V, S>, additional: Count, drops?: EntryDrops<K, V>): undefined {
  if (!self.store.tryReserve(additional, rehash(self), pairDrop(drops))) hashCapacityOverflow();
}

/** `try_reserve`: room as `reserve` makes it, or a `TryReserveError` and the map as it was. */
export function tryReserve<K, V, S>(self: HashMap<K, V, S>, additional: Count, drops?: EntryDrops<K, V>): Result<undefined, TryReserveError> {
  return reservationResult(self.store.tryReserve(additional, rehash(self), pairDrop(drops)));
}

/** Whether a stored key is `key`, asked of `key` (`equivalent_key`), as all but `entry` ask it. */
export function givenFirst<K, V, S>(self: HashMap<K, V, S>, key: K): (stored: K) => boolean {
  return (stored) => self.keyEq.eq(key, stored, stdAt(HASH_MAP_EQUIVALENT_KEY));
}

/** The entry of `key`, or null: an empty map hashes nothing (`get`, `contains_key`). */
export function located<K, V, S>(self: HashMap<K, V, S>, key: K): Pair<K, V> | null {
  if (self.store.len() === 0) return null;
  return self.store.find(hashOf(self, key), key, givenFirst(self, key))?.pair ?? null;
}

/** The hash of `key` and its entry, or null, which an empty map hashes for too. */
export function locate<K, V, S>(
  self: HashMap<K, V, S>,
  key: K,
  matches: (stored: K) => boolean = givenFirst(self, key),
): { hash: bigint; found: Located<K, V> | null } {
  const hash = hashOf(self, key);
  return { hash, found: self.store.find(hash, key, matches) };
}

/** Runs `step`; a panic in it, a hash or a comparison, runs `unwound` as it unwinds. */
export function guarded<R>(step: () => R, unwound: () => void): R {
  try {
    return step();
  } catch (error) {
    unwinding(error, unwound);
    throw error;
  }
}

/**
 * Inserts the pair, or replaces the value of an equal key, which keeps its key and drops the
 * one given. The key is hashed, the map makes room, and then the key is compared; a panic in
 * any of them drops the value, then the key, the parameters of the frame it unwinds, and one
 * out of the value's drop aborts before the key's runs.
 */
export function insert<K, V, S>(self: HashMap<K, V, S>, key: K, value: V, drops?: EntryDrops<K, V>): Option<V> {
  const { hash, placed } = guarded(() => {
    const hash = hashOf(self, key);
    reserveFor(self, 1, drops);
    return { hash, placed: self.store.findOrPlace(hash, key, givenFirst(self, key)) };
  }, () => {
    drops?.value?.(value);
    drops?.key?.(key);
  });
  if (typeof placed !== "number") {
    const previous = placed.pair.value;
    placed.pair.value = value;
    drops?.key?.(key);
    return some(previous);
  }
  self.store.insertAt(hash, placed, { key, value, hash });
  return null;
}

/** Inserts an entry the map has made room for (`insert_no_grow`). */
export function insertNoGrow<K, V, S>(self: HashMap<K, V, S>, hash: bigint, key: K, value: V): Located<K, V> {
  return self.store.insertNoGrow(hash, { key, value, hash });
}

/** Inserts an entry, making room only when its bucket would take room the map lacks (`RawTable::insert`). */
export function insertGrowing<K, V, S>(self: HashMap<K, V, S>, hash: bigint, key: K, value: V, drops?: EntryDrops<K, V>): Located<K, V> {
  return self.store.insert(hash, { key, value, hash }, rehash(self), pairDrop(drops));
}

export function storedKeyHashMap<K, V, S>(self: HashMap<K, V, S>, key: K): Option<K> {
  const pair = located(self, key);
  return pair === null ? null : some(pair.key);
}

export function get<K, V, S>(self: HashMap<K, V, S>, key: K): Option<V> {
  const pair = located(self, key);
  return pair === null ? null : some(pair.value);
}

export function placeOf<K, V>(pair: Pair<K, V>): Ref<V> {
  return ref(() => pair.value, (value) => {
    pair.value = value;
  });
}

export function getMut<K, V, S>(self: HashMap<K, V, S>, key: K): Option<Ref<V>> {
  const pair = located(self, key);
  return pair === null ? null : some(placeOf(pair));
}

/** Removes the entry of `key`, dropping its key, and gives back its value. */
export function remove<K, V, S>(self: HashMap<K, V, S>, key: K, drops?: EntryDrops<K, V>): Option<V> {
  const removed = removeEntry(self, key);
  if (removed === null) return null;
  const [stored, value] = unwrapSome<[K, V]>(removed);
  drops?.key?.(stored);
  return some(value);
}

/** Removes the entry of `key`, which even an empty map hashes, and gives it back. */
export function removeEntry<K, V, S>(self: HashMap<K, V, S>, key: K): Option<[K, V]> {
  const { found } = locate(self, key);
  if (found === null) return null;
  self.store.remove(found);
  return some([found.pair.key, found.pair.value]);
}

export function indexHashMap<K, V, S>(self: HashMap<K, V, S>, key: K, at?: Location): V {
  const pair = located(self, key);
  if (pair === null) panic("no entry found for key", LITERAL, "report", at);
  return pair.value;
}

export function containsKey<K, V, S>(self: HashMap<K, V, S>, key: K): boolean {
  return located(self, key) !== null;
}

export function len<K, V, S>(self: HashMap<K, V, S>): number {
  return self.store.len();
}

export function isEmpty<K, V, S>(self: HashMap<K, V, S>): boolean {
  return len(self) === 0;
}

export function capacity<K, V, S>(self: HashMap<K, V, S>): number {
  return self.store.capacity();
}

export function hasher<K, V, S>(self: HashMap<K, V, S>): S {
  return self.state;
}

/** Makes room for `additional` more entries (`HashMap::reserve`). */
export function reserve<K, V, S>(self: HashMap<K, V, S>, additional: Count, drops?: EntryDrops<K, V>): undefined {
  reserveFor(self, additional, drops);
}

export function shrinkTo<K, V, S>(self: HashMap<K, V, S>, minimum: number): undefined {
  self.store.shrinkTo(minimum, rehash(self));
}

export function shrinkToFit<K, V, S>(self: HashMap<K, V, S>): undefined {
  shrinkTo(self, 0);
}

/** Drops a pair as Rust drops a tuple: its value goes even when its key's destructor panics. */
export function dropPair<K, V>(drops: EntryDrops<K, V> | undefined): ((pair: [K, V]) => void) | undefined {
  if (drops === undefined) return undefined;
  return ([key, value]) => withCleanup(() => drops.key?.(key), () => drops.value?.(value));
}

/**
 * Empties the map, which keeps its room, dropping each entry in the order the map iterates. A
 * destructor that panics leaves the rest undropped, and the map empty.
 */
export function clear<K, V, S>(self: HashMap<K, V, S>, drops?: EntryDrops<K, V>): undefined {
  if (len(self) === 0) return;
  const dropped = pairDrop(drops);
  guarded(() => {
    if (dropped !== undefined) for (const { pair } of self.store.entries()) dropped(pair);
  }, () => self.store.clearNoDrop());
  self.store.clearNoDrop();
}

function pairs<K, V, S>(self: HashMap<K, V, S>): Pair<K, V>[] {
  return self.store.entries().map(({ pair }) => pair);
}

export function keys<K, V, S>(self: HashMap<K, V, S>): ArrayIter<K> {
  return of(Array.from(self, ([key]) => key));
}

export function values<K, V, S>(self: HashMap<K, V, S>): ArrayIter<V> {
  return of(Array.from(self, ([, value]) => value));
}

export function valuesMut<K, V, S>(self: HashMap<K, V, S>): ArrayIter<Ref<V>> {
  return of(pairs(self).map(placeOf));
}

export function iter<K, V, S>(self: HashMap<K, V, S>): ArrayIter<[K, V]> {
  return of(Array.from(self));
}

export function iterMut<K, V, S>(self: HashMap<K, V, S>): ArrayIter<[K, Ref<V>]> {
  return of(pairs(self).map((pair): [K, Ref<V>] => [pair.key, placeOf(pair)]));
}

export function valuesMutValue<K, V, S>(self: HashMap<K, V, S>): ArrayIter<V> {
  return values(self);
}

export function iterMutValue<K, V, S>(self: HashMap<K, V, S>): ArrayIter<[K, V]> {
  return iter(self);
}

/** Takes every entry out, in the order the map iterates; the map keeps its room unless the drain's drop panics. */
export function drain<K, V, S>(self: HashMap<K, V, S>, dropEntry?: (entry: [K, V]) => void): HashDrain<[K, V]> {
  return drainStore(self.store, Array.from(self), dropEntry);
}

/**
 * Removes the entries `keep` says not to keep, in the order the map iterates, dropping each as it
 * goes; a panic of `keep` or of a destructor stops it there.
 */
function retaining<K, V, S>(self: HashMap<K, V, S>, keep: (pair: Pair<K, V>) => boolean, drops?: EntryDrops<K, V>): undefined {
  const dropped = pairDrop(drops);
  for (const entry of self.store.entries()) {
    if (keep(entry.pair)) continue;
    self.store.remove(entry);
    dropped?.(entry.pair);
  }
}

export function retain<K, V, S>(self: HashMap<K, V, S>, predicate: (key: K, value: Ref<V>) => boolean, drops?: EntryDrops<K, V>): undefined {
  retaining(self, (pair) => predicate(pair.key, placeOf(pair)), drops);
}

export function retainValue<K, V, S>(self: HashMap<K, V, S>, predicate: (key: K, value: V) => boolean, drops?: EntryDrops<K, V>): undefined {
  retaining(self, (pair) => predicate(pair.key, pair.value), drops);
}

/**
 * What `extend` turns `items` into: an iterator is itself, and a collection the iterator of what
 * it holds, which drops with `dropItem` what it has not given.
 */
function intoIterator<T>(items: Iterable<T>, dropItem: ((item: T) => void) | undefined): Iter<T> {
  return items instanceof Iter ? items : of(Array.from(items), dropItem);
}

/**
 * Reserves for what `items` holds, as `extend` does: all of its hint into an empty map, half
 * otherwise. Then folds it, inserting the entry of each item; an equal key keeps its key and
 * drops the value it held. The fold drops the iterator once it ends, and as a panic unwinds.
 */
export function extendFrom<K, V, S, T>(
  self: HashMap<K, V, S>,
  items: Iterable<T>,
  entryOf: (item: T) => [K, V],
  dropItem: ((item: T) => void) | undefined,
  drops: EntryDrops<K, V> | undefined,
  sites: ExtendSites,
): undefined {
  const iterator = intoIterator(items, dropItem);
  owning(iterator, () => {
    const empty = len(self) === 0;
    const hint = iterator.sizeHint(stdAt(empty ? sites.sizeHint : sites.halfSizeHint))[0];
    reserveFor(self, empty ? hint : Math.ceil(hint / 2), drops);
  });
  const inserted = (item: T): undefined => {
    const [key, value] = entryOf(item);
    const previous = insert(self, key, value, drops);
    if (previous !== null) drops?.value?.(unwrapSome<V>(previous));
    return undefined;
  };
  if ("forEach" in sites.consumed) return forEach(iterator, inserted, stdAt(sites.consumed.forEach));
  iterator.fold(undefined, (_unit, item) => inserted(item), undefined, stdAt(sites.consumed.fold));
  return undefined;
}

/**
 * Where an `extend` of a map calls the iterator's `size_hint`, into an empty map and into one that
 * holds entries, and its `for_each`, or, through a set's `map` of its values, where that `map`'s
 * `fold` calls the iterator's.
 */
export interface ExtendSites {
  readonly sizeHint: StdSite;
  readonly halfSizeHint: StdSite;
  readonly consumed: { readonly forEach: StdSite } | { readonly fold: StdSite };
}

/** `hashbrown`'s: the hint, then a `for_each`. */
const MAP_EXTEND: ExtendSites = {
  sizeHint: HASH_MAP_EXTEND_SIZE_HINT,
  halfSizeHint: HASH_MAP_EXTEND_HALF_SIZE_HINT,
  consumed: { forEach: HASH_MAP_EXTEND_FOR_EACH },
};

/**
 * `extend_reserve`, as `hashbrown`'s: all of what is asked for into an empty map, half of it, rounded
 * up, into one that holds entries.
 */
export function extendReserve<K, V, S>(self: HashMap<K, V, S>, additional: Count): undefined {
  const asked = exactCount(additional);
  return reserveFor(self, len(self) === 0 ? asked : (asked + 1n) / 2n, undefined);
}

export function extend<K, V, S>(self: HashMap<K, V, S>, entries: Iterable<[K, V]>, drops?: EntryDrops<K, V>): undefined {
  extendFrom(self, entries, (entry) => entry, dropPair(drops), drops, MAP_EXTEND);
}

export function from<K, V>(
  entries: Iterable<[K, V]>,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  layout: SortLayout | undefined,
  group: Group,
  drops?: EntryDrops<K, V>,
): HashMap<K, V, RandomState> {
  const map = newHashMap<K, V>(keyHash, keyEq, layout, group);
  extend(map, entries, drops);
  return map;
}

/** Its impl's bound, `S: Default`, then what an empty map is built with. */
export function DefaultHashMap<K, V, S>(
  stateDefault: Default<S>,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): Default<HashMap<K, V, S>> {
  return { default: () => withDefaultHasher(keyHash, keyEq, stateDefault, build, layout, group) };
}

/**
 * The map turned into an iterator of its entries, which drops the state that made its hashers,
 * and by `drops` the entries it still holds as it drops; a panic of the state's drop drops them.
 */
export function intoIter<K, V, S>(
  self: HashMap<K, V, S>,
  dropState?: (state: S) => void,
  drops?: EntryDrops<K, V>,
): ArrayIter<[K, V]> {
  const entries = entriesByValue(Array.from(self), drops);
  try {
    dropState?.(self.state);
  } catch (thrown) {
    unwinding(thrown, () => entries.drop());
    throw thrown;
  }
  return entries;
}

/** `into_keys`: the map's keys by value, each value dropped as its key is taken. */
export function intoKeys<K, V, S>(self: HashMap<K, V, S>, dropState?: (state: S) => void, drops?: EntryDrops<K, V>): MapHalf<K, V, K> {
  return keysByValue(intoIter(self, dropState, drops), drops);
}

/** `into_values`: the map's values by value, each key dropped as its value is taken. */
export function intoValues<K, V, S>(self: HashMap<K, V, S>, dropState?: (state: S) => void, drops?: EntryDrops<K, V>): MapHalf<K, V, V> {
  return valuesByValue(intoIter(self, dropState, drops), drops);
}
