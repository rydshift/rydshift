import { HashMap, clear as clearHashMap, extend as extendHashMap, insert as insertHashMap, withDefaultHasher } from "../collections/hash-map/hash-map.ts";
import { HashSet, clear as clearHashSet, extend as extendHashSet, insert as insertHashSet, withDefaultHasherHashSet } from "../collections/hash-set/hash-set.ts";
import type { BuildHasher } from "../hash/build.ts";
import type { Group } from "../collections/hash-map/raw/group.ts";
import type { BTreeMap } from "../collections/btree-map/btree-map.ts";
import { from as fromBTreeMap } from "../collections/btree-map/building.ts";
import { BTreeSet, from as fromBTreeSet } from "../collections/btree-set/btree-set.ts";
import type { EntryDrops } from "../collections/entry-drops.ts";
import { VecDeque, from as fromVecDeque } from "../collections/vec-deque/vec-deque.ts";
import { BinaryHeap, from as fromBinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import { dropLinkedList, from as fromLinkedList, LinkedList, newLinkedList, pushBack as pushBackLinkedList } from "../collections/linked-list/linked-list.ts";
import type { Default, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";
import type { Cow } from "../borrow/cow.ts";
import type { Option } from "../option/index.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/index.ts";
import { ArrayIter, Iter, isPresent, owning, stop as stopFlow } from "./iter.ts";
import { type Buffer, capacityOverflow, full, inPlaceCap, made, minimumNonZeroCap, reserved } from "../vec/capacity.ts";
import { fold } from "./consumers.ts";
import { of } from "./sources.ts";
import { dropEach } from "../vec/element.ts";
import { stdLocations } from "../lang/std-locations.ts";
import { LITERAL, panic, unwinding, withCleanup } from "../lang/panic.ts";

/**
 * `Vec`'s `FromIterator`, as `SpecFromIter` chooses: a vector's own `IntoIter` kept as the vector
 * it was where it has given up little of it, an `InPlaceIterable` adapter of one gathered in
 * that vector's buffer where the layouts allow, a `TrustedLen` iterator by a fold once its hint
 * says how many, and any other by `next`, its hint asked after its first item and wherever the
 * vector fills. When the iterator panics, it is dropped, then what was gathered, in order, as
 * Rust unwinds out of `Vec::from_iter`.
 */
export function collectVec<T, L extends RustLayout>(self: Iter<T>, dropValue?: (value: T) => void, layout?: L): T[] {
  if (self instanceof ArrayIter && self.direct && self.buffer !== undefined) {
    return collectedBack(self, self.buffer, layout);
  }
  const inPlace = self.inPlace;
  const cap = inPlace === undefined || layout === undefined ? undefined : inPlaceCap(inPlace, layout);
  if (cap !== undefined) return gathered(self, made([], layout, cap), dropValue);
  if (self.trustedLen) {
    const upper = owning(self, () => self.sizeHint()[1]);
    if (!isPresent(upper)) owning(self, () => capacityOverflow());
    const values = owning(self, () => made([], layout, unwrapSome(upper)));
    return gathered(self, values, dropValue);
  }
  // Any other is stepped by `next`, its hint asked once it has given its first item.
  let first: Option<T>;
  try {
    first = self.next();
  } catch (error) {
    unwinding(error, () => self.drop());
    throw error;
  }
  if (!isPresent(first)) {
    self.drop();
    return made([], layout, 0);
  }
  const item = unwrapSome(first);
  let values: T[];
  try {
    const wanted = self.sizeHint()[0] + 1;
    values = made([], layout, layout === undefined ? 0 : Math.max(minimumNonZeroCap(layout), wanted));
  } catch (error) {
    unwinding(error, () => withCleanup(() => self.drop(), () => dropValue?.(item)));
    throw error;
  }
  values.push(item);
  const abandon = () => {
    if (dropValue !== undefined) dropEach(values, dropValue);
  };
  while (true) {
    let value: Option<T>;
    try {
      value = self.next();
      if (isPresent(value) && full(values)) reserved(values, self.sizeHint()[0] + 1);
    } catch (error) {
      unwinding(error, () => withCleanup(() => self.drop(), abandon));
      throw error;
    }
    if (!isPresent(value)) {
      self.drop();
      return values;
    }
    values.push(unwrapSome(value));
  }
}

/** Every item of `self` pushed onto `values`, which has room for them, by a fold. */
function gathered<T>(self: Iter<T>, values: T[], dropValue?: (value: T) => void): T[] {
  try {
    self.fold(undefined, (_unit, value) => {
      values.push(value);
      return undefined;
    });
  } catch (error) {
    unwinding(error, () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
    });
    throw error;
  }
  return values;
}

/**
 * `SpecFromIter` of a vector's own `IntoIter`: the vector it was, kept where it has not advanced
 * or holds at least half its cap, and otherwise its elements moved into a new one, which
 * reserves for them.
 */
function collectedBack<T>(self: ArrayIter<T>, buffer: Buffer, layout: RustLayout | undefined): T[] {
  const advanced = self.advanced;
  const kept = self.takeRest();
  if (!advanced || kept.length >= buffer.cap / 2) return made(kept, layout ?? buffer.layout, buffer.cap);
  const values = made<T, RustLayout>([], layout ?? buffer.layout, 0);
  reserved(values, kept.length);
  values.push(...kept);
  return values;
}

/** `FromIterator` of text into a `String`: of `char`s, `&str`s, `String`s, or `Cow<str>`s. */
export function collectString(self: Iter<string | Cow<string, string>>): string {
  return fold(self, "", (text, part) => text + (typeof part === "string" ? part : part[0]));
}

/**
 * Extends an empty map with the entries, as Rust's `FromIterator` does: it reserves for the
 * iterator's hint, then an equal key keeps the first key and the last value, and drops the
 * others. When it panics, the iterator is dropped, then the map.
 */
export function collectHashMap<K, V, S>(
  self: Iter<[K, V]>,
  hash: Hash<K>,
  eq: PartialEq<K>,
  stateDefault: Default<S>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
  drops?: EntryDrops<K, V>,
): HashMap<K, V, S> {
  const map = withDefaultHasher<K, V, S>(hash, eq, stateDefault, build, layout, group);
  withUnwound(() => extendHashMap(map, self, drops), () => clearHashMap(map, drops));
  return map;
}

/** Extends an empty set with the values: an equal value keeps the first and drops the later. */
export function collectHashSet<T, S>(
  self: Iter<T>,
  hash: Hash<T>,
  eq: PartialEq<T>,
  stateDefault: Default<S>,
  build: BuildHasher<S>,
  layout: SortLayout | undefined,
  group: Group,
  dropValue?: (value: T) => void,
): HashSet<T, S> {
  const set = withDefaultHasherHashSet(hash, eq, stateDefault, build, layout, group);
  withUnwound(() => extendHashSet(set, self, dropValue), () => clearHashSet(set, dropValue));
  return set;
}

/** Inserts an entry the way an `extend` with no hint does, dropping the value an equal key held. */
function insertEntry<K, V, S>(map: HashMap<K, V, S>, [key, value]: [K, V], drops?: EntryDrops<K, V>): void {
  const previous = insertHashMap(map, key, value, drops);
  if (previous !== null) drops?.value?.(unwrapSome<V>(previous));
}

/** Runs `body`; a panic runs `unwound` as it unwinds. */
function withUnwound(body: () => void, unwound: () => void): void {
  try {
    body();
  } catch (error) {
    unwinding(error, unwound);
    throw error;
  }
}

/** Gathers every entry, then sorts them, as Rust's `FromIterator` does: of equal keys the last entry is kept and the others are dropped. */
export function collectBTreeMap<K, V>(self: Iter<[K, V]>, ord: Ord<K>, eq: PartialEq<K>, layout: SortLayout, drops?: EntryDrops<K, V>): BTreeMap<K, V> {
  const entries = collectVec(self, dropEntry(drops));
  return fromBTreeMap(entries, ord, eq, layout, drops);
}

/** Gathers every value, then sorts them: of equal values the last is kept and the others are dropped. */
export function collectBTreeSet<T>(self: Iter<T>, ord: Ord<T>, order: PartialOrd<T>, eq: PartialEq<T>, layout: SortLayout, dropValue?: (value: T) => void): BTreeSet<T> {
  const values = collectVec(self, dropValue);
  return fromBTreeSet(values, ord, order, eq, layout, dropValue);
}

export function collectVecDeque<T>(self: Iter<T>, layout?: SortLayout, dropValue?: (value: T) => void): VecDeque<T> {
  return fromVecDeque(self, layout, dropValue);
}

/** `LinkedList::from_iter`: each value pushed at the back of a new list by the iterator's own
 * `fold`; where the iterator panics, what was gathered is dropped front to back. */
export function collectLinkedList<T>(self: Iter<T>, dropValue?: (value: T) => void): LinkedList<T> {
  const list = newLinkedList<T>();
  try {
    self.fold(undefined, (_gathered: undefined, value: T) => pushBackLinkedList(list, value));
  } catch (error) {
    unwinding(error, () => dropLinkedList(list, dropValue));
    throw error;
  }
  return list;
}

/** `BinaryHeap::from` of what a vector collects. */
export function collectBinaryHeap<T>(self: Iter<T>, order: PartialOrd<T>, layout?: SortLayout, dropValue?: (value: T) => void): BinaryHeap<T> {
  return fromBinaryHeap(collectVec(self, dropValue, layout), order, layout, dropValue);
}

/** `impl FromIterator<()> for ()`: Rust's `for_each`, which folds, through an impl's own `fold`. */
export function collectUnit<T>(self: Iter<T>): undefined {
  return self.fold(undefined, () => undefined);
}

/** An item's payload, or the residual that stops a collection: a `None`, an error. */
type Step<U, R> = { readonly stops: false; readonly value: U } | { readonly stops: true; readonly residual: R };

const optionStep = <U>(item: Option<U>): Step<U, null> =>
  isPresent(item) ? { stops: false, value: unwrapSome(item) } : { stops: true, residual: null };

const resultStep = <U, E>(item: Result<U, E>): Step<U, Result<never, E>> =>
  item.ok ? { stops: false, value: item.value } : { stops: true, residual: item };

/**
 * How a collection is built from an iterator: one of the tree, a heap, a deque or a vector
 * gathers every value first and is built from them; a hash map or set takes each as it comes.
 */
interface Collector<U, C> {
  add(value: U): void;
  finish(): C;
  /** Drops what was added, when the iterator panics before the collection is built. */
  abandon(): void;
}

function gathering<U, C>(build: (values: U[]) => C, dropValue?: (value: U) => void): Collector<U, C> {
  const values: U[] = [];
  return {
    add: (value) => values.push(value),
    finish: () => build(values),
    abandon: () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
    },
  };
}

function inserting<U, C>(collection: C, insert: (collection: C, value: U) => void, dropBuilt?: (built: C) => void): Collector<U, C> {
  return {
    add: (value) => insert(collection, value),
    finish: () => collection,
    abandon: () => dropBuilt?.(collection),
  };
}

/**
 * `try_process`: the payloads collected until an item stops them, the rest of the iterator
 * dropped, then the collection finished. When an item stopped them, the collection is then
 * dropped with `dropBuilt` and the residual given back. A panic of the iterator drops the
 * iterator, then what was collected.
 */
function collectFallible<T, U, R, C>(
  self: Iter<T>,
  step: (item: T) => Step<U, R>,
  collector: Collector<U, C>,
  dropBuilt?: (built: C) => void,
): { readonly stopped: false; readonly built: C } | { readonly stopped: true; readonly residual: R } {
  let stop: { readonly residual: R } | undefined;
  try {
    // Each payload is taken as Rust's `GenericShunt` takes it: by a `try_fold` of the source,
    // which the item it gives stops, as an impl's own `try_fold` sees.
    while (stop === undefined) {
      const pulled = self.tryFold<undefined, { readonly value: U } | undefined>(undefined, (_, item) => {
        const stepped = step(item);
        if (stepped.stops) {
          stop = { residual: stepped.residual };
          return stopFlow(undefined);
        }
        return stopFlow({ value: stepped.value });
      });
      if (pulled.tag === "Continue" || pulled[0] === undefined) break;
      collector.add(pulled[0].value);
    }
  } catch (error) {
    unwinding(error, () => withCleanup(() => self.drop(), () => collector.abandon()));
    throw error;
  }
  self.drop();
  const built = collector.finish();
  if (stop === undefined) return { stopped: false, built };
  dropBuilt?.(built);
  return { stopped: true, residual: stop.residual };
}

/** Collects until an item is `None`, which drops the rest of the iterator, then what was gathered. */
export function collectOption<U>(self: Iter<Option<U>>, dropItem?: (value: U) => void): Option<U[]> {
  return gatheredOption(collectFallible(self, optionStep, gathering((values: U[]) => values, dropItem), dropValues(dropItem)));
}

/**
 * What `Vec::from_iter` makes of the shunt `try_process` hands it: gathered in the buffer of the
 * vector it adapts where Rust collects in place, and otherwise, its hint's lower bound being
 * nothing, room for its least allocation at the first item, then grown as the vector fills.
 */
function gatheringVec<U>(source: Buffer | undefined, layout: SortLayout | undefined, dropValue?: (value: U) => void): Collector<U, U[]> {
  const cap = source === undefined || layout === undefined ? undefined : inPlaceCap(source, layout);
  const values: U[] = made([], layout, cap ?? 0);
  return {
    add: (value) => {
      if (cap === undefined && values.length === 0) made(values, layout, layout === undefined ? 0 : Math.max(minimumNonZeroCap(layout), 1));
      else if (cap === undefined && full(values)) reserved(values, 1);
      values.push(value);
    },
    finish: () => values,
    abandon: () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
    },
  };
}

/** A deque's or a heap's `FromIterator`: the vector `Vec::from_iter` gathers, then built from it. */
function gatheringFromVec<U, C>(vector: Collector<U, U[]>, build: (values: U[]) => C): Collector<U, C> {
  return {
    add: (value) => vector.add(value),
    finish: () => build(vector.finish()),
    abandon: () => vector.abandon(),
  };
}

export function collectOptionVec<U>(self: Iter<Option<U>>, dropItem?: (value: U) => void, layout?: SortLayout): Option<U[]> {
  return gatheredOption(collectFallible(self, optionStep, gatheringVec(self.inPlace, layout, dropItem), dropValues(dropItem)));
}

export function collectOptionString(self: Iter<Option<string>>): Option<string> {
  return gatheredOption(collectFallible(self, optionStep, gathering((values: string[]) => values.join(""))));
}

export function collectOptionUnit(self: Iter<Option<undefined>>): Option<undefined> {
  return gatheredOption(collectFallible(self, optionStep, gathering(() => undefined)));
}

export function collectOptionHashMap<K, V, S>(self: Iter<Option<[K, V]>>, hash: Hash<K>, eq: PartialEq<K>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, drops?: EntryDrops<K, V>): Option<HashMap<K, V, S>> {
  return gatheredOption(collectFallible(self, optionStep, inserting<[K, V], HashMap<K, V, S>>(withDefaultHasher<K, V, S>(hash, eq, stateDefault, build, layout, group), (map, entry) => insertEntry(map, entry, drops), dropEntries(drops)), dropEntries(drops)));
}

export function collectOptionHashSet<T, S>(self: Iter<Option<T>>, hash: Hash<T>, eq: PartialEq<T>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, dropValue?: (value: T) => void): Option<HashSet<T, S>> {
  return gatheredOption(collectFallible(self, optionStep, inserting<T, HashSet<T, S>>(withDefaultHasherHashSet(hash, eq, stateDefault, build, layout, group), (set, value) => insertHashSet(set, value, dropValue), dropValues(dropValue)), dropValues(dropValue)));
}

export function collectOptionBTreeMap<K, V>(self: Iter<Option<[K, V]>>, ord: Ord<K>, eq: PartialEq<K>, layout: SortLayout, drops?: EntryDrops<K, V>): Option<BTreeMap<K, V>> {
  return gatheredOption(collectFallible(self, optionStep, gathering((entries: [K, V][]) => fromBTreeMap(entries, ord, eq, layout, drops), dropEntry(drops)), dropEntries(drops)));
}

export function collectOptionBTreeSet<T>(self: Iter<Option<T>>, ord: Ord<T>, order: PartialOrd<T>, eq: PartialEq<T>, layout: SortLayout, dropValue?: (value: T) => void): Option<BTreeSet<T>> {
  return gatheredOption(collectFallible(self, optionStep, gathering((values: T[]) => fromBTreeSet(values, ord, order, eq, layout, dropValue), dropValue), dropValues(dropValue)));
}

export function collectOptionVecDeque<T>(self: Iter<Option<T>>, layout?: SortLayout, dropValue?: (value: T) => void): Option<VecDeque<T>> {
  return gatheredOption(collectFallible(self, optionStep, gatheringFromVec(gatheringVec(self.inPlace, layout, dropValue), (values) => fromVecDeque(values, layout, dropValue)), dropValues(dropValue)));
}

export function collectOptionLinkedList<T>(self: Iter<Option<T>>, dropValue?: (value: T) => void): Option<LinkedList<T>> {
  return gatheredOption(collectFallible(self, optionStep, gathering((values: T[]) => fromLinkedList(values), dropValue), dropValues(dropValue)));
}

export function collectOptionBinaryHeap<T>(self: Iter<Option<T>>, order: PartialOrd<T>, layout?: SortLayout, dropValue?: (value: T) => void): Option<BinaryHeap<T>> {
  return gatheredOption(collectFallible(self, optionStep, gatheringFromVec(gatheringVec(self.inPlace, layout, dropValue), (values) => fromBinaryHeap(values, order, layout, dropValue)), dropValues(dropValue)));
}

/** Collects until an item is an `Err`, which drops the rest of the iterator, then what was gathered. */
export function collectResult<U, E>(self: Iter<Result<U, E>>, dropItem?: (value: U) => void): Result<U[], E> {
  return gatheredResult(collectFallible(self, resultStep<U, E>, gathering((values: U[]) => values, dropItem), dropValues(dropItem)));
}

export function collectResultVec<U, E>(self: Iter<Result<U, E>>, dropItem?: (value: U) => void, layout?: SortLayout): Result<U[], E> {
  return gatheredResult(collectFallible(self, resultStep<U, E>, gatheringVec(self.inPlace, layout, dropItem), dropValues(dropItem)));
}

export function collectResultString<E>(self: Iter<Result<string, E>>): Result<string, E> {
  return gatheredResult(collectFallible(self, resultStep<string, E>, gathering((values: string[]) => values.join(""))));
}

export function collectResultUnit<E>(self: Iter<Result<undefined, E>>): Result<undefined, E> {
  return gatheredResult(collectFallible(self, resultStep<undefined, E>, gathering(() => undefined)));
}

export function collectResultHashMap<K, V, S, E>(self: Iter<Result<[K, V], E>>, hash: Hash<K>, eq: PartialEq<K>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, drops?: EntryDrops<K, V>): Result<HashMap<K, V, S>, E> {
  return gatheredResult(collectFallible(self, resultStep<[K, V], E>, inserting<[K, V], HashMap<K, V, S>>(withDefaultHasher<K, V, S>(hash, eq, stateDefault, build, layout, group), (map, entry) => insertEntry(map, entry, drops), dropEntries(drops)), dropEntries(drops)));
}

export function collectResultHashSet<T, S, E>(self: Iter<Result<T, E>>, hash: Hash<T>, eq: PartialEq<T>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, dropValue?: (value: T) => void): Result<HashSet<T, S>, E> {
  return gatheredResult(collectFallible(self, resultStep<T, E>, inserting<T, HashSet<T, S>>(withDefaultHasherHashSet(hash, eq, stateDefault, build, layout, group), (set, value) => insertHashSet(set, value, dropValue), dropValues(dropValue)), dropValues(dropValue)));
}

export function collectResultBTreeMap<K, V, E>(self: Iter<Result<[K, V], E>>, ord: Ord<K>, eq: PartialEq<K>, layout: SortLayout, drops?: EntryDrops<K, V>): Result<BTreeMap<K, V>, E> {
  return gatheredResult(collectFallible(self, resultStep<[K, V], E>, gathering((entries: [K, V][]) => fromBTreeMap(entries, ord, eq, layout, drops), dropEntry(drops)), dropEntries(drops)));
}

export function collectResultBTreeSet<T, E>(self: Iter<Result<T, E>>, ord: Ord<T>, order: PartialOrd<T>, eq: PartialEq<T>, layout: SortLayout, dropValue?: (value: T) => void): Result<BTreeSet<T>, E> {
  return gatheredResult(collectFallible(self, resultStep<T, E>, gathering((values: T[]) => fromBTreeSet(values, ord, order, eq, layout, dropValue), dropValue), dropValues(dropValue)));
}

export function collectResultVecDeque<T, E>(self: Iter<Result<T, E>>, layout?: SortLayout, dropValue?: (value: T) => void): Result<VecDeque<T>, E> {
  return gatheredResult(collectFallible(self, resultStep<T, E>, gatheringFromVec(gatheringVec(self.inPlace, layout, dropValue), (values) => fromVecDeque(values, layout, dropValue)), dropValues(dropValue)));
}

export function collectResultLinkedList<T, E>(self: Iter<Result<T, E>>, dropValue?: (value: T) => void): Result<LinkedList<T>, E> {
  return gatheredResult(collectFallible(self, resultStep<T, E>, gathering((values: T[]) => fromLinkedList(values), dropValue), dropValues(dropValue)));
}

export function collectResultBinaryHeap<T, E>(self: Iter<Result<T, E>>, order: PartialOrd<T>, layout?: SortLayout, dropValue?: (value: T) => void): Result<BinaryHeap<T>, E> {
  return gatheredResult(collectFallible(self, resultStep<T, E>, gatheringFromVec(gatheringVec(self.inPlace, layout, dropValue), (values) => fromBinaryHeap(values, order, layout, dropValue)), dropValues(dropValue)));
}

function gatheredOption<C>(gathered: { readonly stopped: false; readonly built: C } | { readonly stopped: true }): Option<C> {
  return gathered.stopped ? null : some(gathered.built);
}

function gatheredResult<C, E>(gathered: { readonly stopped: false; readonly built: C } | { readonly stopped: true; readonly residual: Result<never, E> }): Result<C, E> {
  return gathered.stopped ? gathered.residual : { ok: true, value: gathered.built };
}

/** Drops a collection's values in the order it holds them, as its destructor does. */
function dropValues<T>(dropValue?: (value: T) => void): ((collection: Iterable<T>) => void) | undefined {
  return dropValue === undefined ? undefined : (collection) => dropEach(Array.from(collection), dropValue);
}

/** Drops an entry: its key, then its value, however the key's drop ends. */
function dropEntry<K, V>(drops?: EntryDrops<K, V>): ((entry: [K, V]) => void) | undefined {
  return drops === undefined ? undefined : (entry) => {
    withCleanup(() => drops.key?.(entry[0]), () => drops.value?.(entry[1]));
  };
}

/** Drops a map's entries in the order it holds them. */
function dropEntries<K, V>(drops?: EntryDrops<K, V>): ((map: Iterable<[K, V]>) => void) | undefined {
  const drop = dropEntry(drops);
  return drop === undefined ? undefined : (map) => dropEach(Array.from(map), drop);
}
