// `HashSet`: a `HashMap` of its elements to nothing, as Rust's is, so it hashes and compares
// elements exactly as the map does keys. Its operations of two sets walk the set std walks for
// their lengths, and look each element up in the other.

import type { Clone, Debug, Default, Hash, PartialEq } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/option.ts";
import type { ArrayIter, ChainIter, FilterIter, Iter } from "../../iter/iter.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import { panic } from "../../lang/panic.ts";
import type { BuildHasher } from "../../hash/build.ts";
import type { RandomState } from "../../hash/random.ts";
import type { Group } from "../hash-map/raw/group.ts";
import {
  HashMap,
  capacity as capacityHashMap,
  clear as clearHashMap,
  containsKey as containsKeyHashMap,
  guarded,
  hasher as hasherHashMap,
  insert as insertHashMap,
  insertGrowing,
  keys as keysHashMap,
  len as lenHashMap,
  locate,
  newHashMap,
  remove as removeHashMap,
  reserveFor,
  tryReserve as tryReserveHashMap,
  retainValue as retainHashMap,
  shrinkTo as shrinkToHashMap,
  storedKeyHashMap,
  withCapacity as withCapacityHashMap,
  withCapacityAndHasher as withCapacityAndHasherHashMap,
  withDefaultHasher,
  withHasher as withHasherHashMap,
} from "../hash-map/hash-map.ts";
import { type ExtendSites, extendFrom, extendReserve as extendReserveHashMap } from "../hash-map/extend.ts";
import type { TryReserveError } from "../try-reserve-error/try-reserve-error.ts";
import type { Count } from "../../vec/capacity.ts";
import type { Result } from "../../result/result.ts";
import {
  type Borrow,
  containsKeyBorrowed,
  removeBorrowed as removeHashMapBorrowed,
  storedKeyBorrowed,
} from "../hash-map/borrowed.ts";
import { CloneHashMap } from "../hash-map/records.ts";
import { type HashDrain, drainStore } from "../hash-map/drain.ts";
import { type HashExtractIf, extractIfKeys } from "../hash-map/extract-if.ts";
import { chain, filter } from "../../iter/adapters.ts";
import { all } from "../../iter/consumers.ts";
import { cloneArray, cloneChain, cloneFilter } from "../../iter/clone.ts";
import { stdAt } from "../../lang/std-site.ts";
import { HASH_MAP_EQUIVALENT_KEY, MAP_FOLD_FOLD, MAP_SIZE_HINT_SIZE_HINT } from "../../lang/std-locations.ts";
import { cloneShared } from "../../lang/closure.ts";
import { placed } from "../../mem/clone-from.ts";
import { debugSet as debugSetFormatter, entriesDebugSet, finishDebugList } from "../../fmt/builders.ts";

export class HashSet<T, S> implements Iterable<T> {
  constructor(public readonly map: HashMap<T, true, S>) {}
  [Symbol.iterator](): Iterator<T> {
    return keysHashMap(this.map)[Symbol.iterator]();
  }
}

/** Where a set's `extend` calls the iterator's methods: through the `map` it extends its map by. */
const SET_EXTEND: ExtendSites = {
  sizeHint: MAP_SIZE_HINT_SIZE_HINT,
  halfSizeHint: MAP_SIZE_HINT_SIZE_HINT,
  consumed: { fold: MAP_FOLD_FOLD },
};

/** `extend_reserve`: its map's. */
export function extendReserve<T, S>(self: HashSet<T, S>, additional: Count): undefined {
  return extendReserveHashMap(self.map, additional);
}

export function newHashSet<T>(hash: Hash<T>, eq: PartialEq<T>, layout: SortLayout | undefined, group: Group): HashSet<T, RandomState> {
  return new HashSet(newHashMap(hash, eq, layout, group));
}

export function withCapacity<T>(
  capacity: Count,
  hash: Hash<T>,
  eq: PartialEq<T>,
  layout: SortLayout | undefined,
  group: Group,
): HashSet<T, RandomState> {
  return new HashSet(withCapacityHashMap(capacity, hash, eq, layout, group));
}

export function withHasher<T, S>(
  state: S,
  hash: Hash<T>,
  eq: PartialEq<T>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): HashSet<T, S> {
  return new HashSet(withHasherHashMap(state, hash, eq, build, layout, group));
}

export function withCapacityAndHasher<T, S>(
  capacity: Count,
  state: S,
  hash: Hash<T>,
  eq: PartialEq<T>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): HashSet<T, S> {
  return new HashSet(withCapacityAndHasherHashMap(capacity, state, hash, eq, build, layout, group));
}

/** A set of a hasher `S::default()` makes. */
export function withDefaultHasherHashSet<T, S>(
  hash: Hash<T>,
  eq: PartialEq<T>,
  stateDefault: Default<S>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): HashSet<T, S> {
  return new HashSet(withDefaultHasher(hash, eq, stateDefault, build, layout, group));
}

export function from<T>(
  values: Iterable<T>,
  hash: Hash<T>,
  eq: PartialEq<T>,
  layout: SortLayout | undefined,
  group: Group,
  dropValue?: (value: T) => void,
): HashSet<T, RandomState> {
  const set = newHashSet(hash, eq, layout, group);
  extend(set, values, dropValue);
  return set;
}

export function capacity<T, S>(self: HashSet<T, S>): number {
  return capacityHashMap(self.map);
}

export function hasher<T, S>(self: HashSet<T, S>): S {
  return hasherHashMap(self.map);
}

export function reserve<T, S>(self: HashSet<T, S>, additional: Count, dropValue?: (value: T) => void): undefined {
  reserveFor(self.map, additional, dropValue === undefined ? undefined : { key: dropValue });
}

/** `try_reserve`: its map's. */
export function tryReserve<T, S>(self: HashSet<T, S>, additional: Count, dropValue?: (value: T) => void): Result<undefined, TryReserveError> {
  return tryReserveHashMap(self.map, additional, dropValue === undefined ? undefined : { key: dropValue });
}

export function shrinkTo<T, S>(self: HashSet<T, S>, minimum: number): undefined {
  shrinkToHashMap(self.map, minimum);
}

export function shrinkToFit<T, S>(self: HashSet<T, S>): undefined {
  shrinkToHashMap(self.map, 0);
}

/** Inserts `value`; one equal to an element is dropped, and the element stays. */
export function insert<T, S>(set: HashSet<T, S>, value: T, dropValue?: (value: T) => void): boolean {
  return insertHashMap(set.map, value, true, dropValue === undefined ? undefined : { key: dropValue }) === null;
}

export function get<T, S>(self: HashSet<T, S>, value: T): Option<T> {
  return storedKeyHashMap(self.map, value);
}

export function getBorrowed<T, S, Q>(
  self: HashSet<T, S>, value: Q, borrowing: Borrow<T, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<T> {
  return storedKeyBorrowed(self.map, value, borrowing, hashing, comparing, building);
}

/**
 * The element equal to `value`, or `producer`'s, inserted with the hash of `value`, making room
 * only when its bucket would take room the set lacks. One the producer makes that is not equal
 * to `value` panics, and is dropped.
 */
export function getOrInsertWith<T, S>(
  self: HashSet<T, S>,
  value: T,
  producer: (value: T) => T,
  dropValue?: (value: T) => void,
): T {
  const { hash, found } = locate(self.map, value);
  if (found !== null) return found.pair.key;
  const made = producer(value);
  guarded(() => {
    if (!self.map.keyEq.eq(value, made, stdAt(HASH_MAP_EQUIVALENT_KEY))) {
      panic("key used for Entry creation is not equivalent to the one used for insertion");
    }
    insertGrowing(self.map, hash, made, true, dropValue === undefined ? undefined : { key: dropValue });
  }, () => dropValue?.(made));
  return made;
}

/** Removes the element equal to `value`, and drops it. */
export function remove<T, S>(self: HashSet<T, S>, value: T, dropValue?: (value: T) => void): boolean {
  return removeHashMap(self.map, value, dropValue === undefined ? undefined : { key: dropValue }) !== null;
}

export function removeBorrowed<T, S, Q>(
  self: HashSet<T, S>, value: Q, borrowing: Borrow<T, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>, dropValue?: (value: T) => void,
): boolean {
  return removeHashMapBorrowed(
    self.map, value, borrowing, hashing, comparing, building,
    dropValue === undefined ? undefined : { key: dropValue },
  ) !== null;
}

export function contains<T, S>(self: HashSet<T, S>, value: T): boolean {
  return containsKeyHashMap(self.map, value);
}

export function containsBorrowed<T, S, Q>(
  self: HashSet<T, S>, value: Q, borrowing: Borrow<T, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): boolean {
  return containsKeyBorrowed(self.map, value, borrowing, hashing, comparing, building);
}

export function len<T, S>(self: HashSet<T, S>): number {
  return lenHashMap(self.map);
}

export function isEmpty<T, S>(self: HashSet<T, S>): boolean {
  return len(self) === 0;
}

export function clear<T, S>(self: HashSet<T, S>, dropValue?: (value: T) => void): undefined {
  clearHashMap(self.map, dropValue === undefined ? undefined : { key: dropValue });
}

export function iter<T, S>(self: HashSet<T, S>): ArrayIter<T> {
  return keysHashMap(self.map);
}

/** Takes every element out, in the order the set iterates; the set keeps its room unless the drain's drop panics. */
export function drain<T, S>(self: HashSet<T, S>, dropValue?: (value: T) => void): HashDrain<T> {
  return drainStore(self.map.store, Array.from(self), dropValue);
}

export function retain<T, S>(self: HashSet<T, S>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  retainHashMap(self.map, (key) => predicate(key), dropValue === undefined ? undefined : { key: dropValue });
}

/** `extract_if`, of the map that holds the set's elements as its keys. */
export function extractIf<T, S>(self: HashSet<T, S>, picks: (value: T) => boolean): HashExtractIf<T, true, S, T> {
  return extractIfKeys(self.map, picks);
}

export function extend<T, S>(self: HashSet<T, S>, values: Iterable<T>, dropValue?: (value: T) => void): undefined {
  // A set extends its map with a `map` of the values, whose hint and fold reach theirs.
  extendFrom(self.map, values, (value): [T, true] => [value, true], dropValue, dropValue === undefined ? undefined : { key: dropValue }, SET_EXTEND);
}

/** The larger set's elements, then those of the smaller it does not have. */
export function union<T, S>(self: HashSet<T, S>, other: HashSet<T, S>): ChainIter<T> {
  const [larger, smaller] = len(self) >= len(other) ? [self, other] : [other, self];
  return chain(iter(larger), difference(smaller, larger));
}

/**
 * What a set operation keeps of the elements it walks: those `set` holds, or those it does not.
 * It carries the set, which a worker's message copies beside what the walk has left.
 */
export interface Membership<T, S> {
  (value: T): boolean;
  readonly set: HashSet<T, S>;
  readonly held: boolean;
}

export function membership<T, S>(set: HashSet<T, S>, held: boolean): Membership<T, S> {
  return Object.assign((value: T) => contains(set, value) === held, { set, held });
}

/** Whether `predicate` is a set operation's, and not a program's. */
export function isMembership<T, S>(predicate: (value: T) => boolean): predicate is Membership<T, S> {
  return "set" in predicate && "held" in predicate;
}

/** The smaller set's elements the larger has. */
export function intersection<T, S>(self: HashSet<T, S>, other: HashSet<T, S>): FilterIter<T> {
  const [smaller, larger] = len(self) <= len(other) ? [self, other] : [other, self];
  return filter(iter(smaller), membership(larger, true));
}

export function difference<T, S>(self: HashSet<T, S>, other: HashSet<T, S>): FilterIter<T> {
  return filter(iter(self), membership(other, false));
}

export function symmetricDifference<T, S>(self: HashSet<T, S>, other: HashSet<T, S>): ChainIter<T> {
  return chain(difference(self, other), difference(other, self));
}

export function isSubset<T, S>(self: HashSet<T, S>, other: HashSet<T, S>): boolean {
  return len(self) <= len(other) && all(iter(self), (value) => contains(other, value));
}

export function isSuperset<T, S>(self: HashSet<T, S>, other: HashSet<T, S>): boolean {
  return isSubset(other, self);
}

export function isDisjoint<T, S>(self: HashSet<T, S>, other: HashSet<T, S>): boolean {
  return len(self) <= len(other)
    ? all(iter(self), (value) => !contains(other, value))
    : all(iter(other), (value) => !contains(self, value));
}

/**
 * Equal lengths, then each element in the other. Its bounds are `T: Eq + Hash` and
 * `S: BuildHasher`; the set carries how it hashes and compares, so none is read.
 */
export function PartialEqHashSet<T, S>(_element: PartialEq<T>, _hash: Hash<T>, _build: BuildHasher<S>): PartialEq<HashSet<T, S>> {
  return { eq: (left, right) => len(left) === len(right) && all(iter(left), (value) => contains(right, value)) };
}

/** The hasher's state cloned, then a set of the same buckets, its elements cloned; a clone that panics drops those made. */
export function CloneHashSet<T, S>(element: Clone<T>, stateClone: Clone<S>, dropElement?: (value: T) => void): Clone<HashSet<T, S>> {
  const maps = CloneHashMap<T, true, S>(
    element,
    { clone: (value) => value },
    stateClone,
    dropElement === undefined ? undefined : { key: dropElement },
  );
  return {
    clone: (source) => new HashSet(maps.clone(source.map)),
    cloneFrom: (target, source) => maps.cloneFrom?.(placed(target).map, source.map),
  };
}

export function DebugHashSet<T, S>(element: Debug<T>): Debug<HashSet<T, S>> {
  return {
    fmt: (set, formatter: Formatter) => {
      const builder = debugSetFormatter(formatter);
      entriesDebugSet(builder, set, element);
      finishDebugList(builder);
    },
  };
}

/** Its impl's bound, `S: Default`, then what an empty set is built with. */
export function DefaultHashSet<T, S>(
  stateDefault: Default<S>,
  hash: Hash<T>,
  eq: PartialEq<T>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
): Default<HashSet<T, S>> {
  return { default: () => withDefaultHasherHashSet(hash, eq, stateDefault, build, layout, group) };
}

/** `hash_set::Difference` and `Intersection`, which borrow: their `Clone` asks for nothing. */
export function cloneDifference<T>(): Clone<FilterIter<T>> {
  return cloneFilter(cloneArray<T>(), cloneShared<(value: T) => boolean>());
}

/** `hash_set::Union`, which borrows: the larger set's elements, then a difference. */
export function cloneUnion<T>(): Clone<ChainIter<T>> {
  return cloneChain(cloneArray<T>(), cloneDifference<T>());
}

/** `hash_set::SymmetricDifference`, which borrows: two differences. */
export function cloneSymmetricDifference<T>(): Clone<ChainIter<T>> {
  return cloneChain(cloneDifference<T>(), cloneDifference<T>());
}

/** The set turned into an iterator of its elements, which drops the state that made its hashers. */
export function intoIter<T, S>(self: HashSet<T, S>, dropState: (state: S) => void): ArrayIter<T> {
  const values = iter(self);
  dropState(self.map.state);
  return values;
}
