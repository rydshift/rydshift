import { HashMap, clear as clearHashMap, withDefaultHasher } from "../collections/hash-map/hash-map.ts";
import { extend as extendHashMap } from "../collections/hash-map/extend.ts";
import { HashSet, clear as clearHashSet, extend as extendHashSet, withDefaultHasherHashSet } from "../collections/hash-set/hash-set.ts";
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
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { ArrayIter, Iter, isPresent, owning, proceed, reads } from "./iter.ts";
import { type Buffer, capacityOverflow, full, inPlaceCap, made, minimumNonZeroCap, reserved } from "../vec/capacity.ts";
import { fold, forEach } from "./consumers.ts";
import { of } from "./sources.ts";
import { ShuntIter, type Step, optionStep, resultStep, shunted } from "./shunt.ts";
import { dropEach } from "../vec/element.ts";
import { moveElements } from "../lang/address.ts";
import { LITERAL, panic, unwinding, withCleanup } from "../lang/panic.ts";
import { stdAt, type StdSite } from "../lang/std-site.ts";
import {
	ITERATOR_FOR_EACH_FOLD,
	STRING_EXTEND_BOXES_FOR_EACH,
	STRING_EXTEND_CHARS_FOR_EACH,
	STRING_EXTEND_COWS_FOR_EACH,
	STRING_EXTEND_SIZE_HINT,
	STRING_EXTEND_STRINGS_FOR_EACH,
	STRING_EXTEND_STRS_FOR_EACH,
	STRING_FROM_COWS_NEXT,
	STRING_FROM_STRINGS_NEXT,
	UNIT_EXTEND_FOR_EACH,
	UNIT_FROM_ITER_FOR_EACH,
	VEC_EXTEND_NEXT,
	VEC_EXTEND_SIZE_HINT,
	VEC_FROM_ITER_NEXT,
	VEC_FROM_ITER_SIZE_HINT,
} from "../lang/std-locations.ts";

/**
 * `Vec`'s `FromIterator`, as `SpecFromIter` chooses: a vector's own `IntoIter` kept as the vector
 * it was where it has given up little of it, an `InPlaceIterable` adapter of one gathered in
 * that vector's buffer where the layouts allow, by position or by a `try_fold`, a `TrustedLen`
 * iterator by a fold once its hint says how many, and any other by `next`, its hint asked after
 * its first item and wherever the vector fills. When the iterator panics, it is dropped, then what was gathered, in order, as
 * Rust unwinds out of `Vec::from_iter`.
 */
export function collectVec<T, L extends RustLayout>(self: Iter<T>, dropValue?: (value: T) => void, layout?: L): T[] {
  if (self instanceof ArrayIter && self.direct && self.buffer !== undefined) {
    return collectedBack(self, self.buffer, layout);
  }
  const inPlace = self.inPlace;
  const cap = inPlace === undefined || layout === undefined ? undefined : inPlaceCap(inPlace.buffer, layout);
  // `from_iter_in_place` writes each item into the source's buffer: read by position where the
  // whole chain is `TrustedRandomAccessNoCoerce`, as many as its hint's lower bound, and
  // otherwise by a `try_fold`. It then drops what the source still holds, what it gathered as
  // that unwinds, and the iterator last.
  if (cap !== undefined && inPlace !== undefined) {
    const values = gathered(self, made([], layout, cap), dropValue, reads(self.access, "positional") ? "itemAt" : "tryFold");
    owning(self, () => inPlace.dropRemaining(), () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
    });
    self.drop();
    if (Array.isArray(inPlace.origin)) moveElements(inPlace.origin, values);
    return values;
  }
  if (self.trustedLen) {
    const upper = owning(self, () => self.sizeHint()[1]);
    if (!isPresent(upper)) owning(self, () => capacityOverflow());
    const values = owning(self, () => made([], layout, unwrapSome(upper)));
    return gathered(self, values, dropValue, "fold");
  }
  // Any other is stepped by `next`, its hint asked once it has given its first item.
  let first: Option<T>;
  try {
    first = self.next(VEC_FROM_ITER_NEXT);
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
    const wanted = self.sizeHint(stdAt(VEC_FROM_ITER_SIZE_HINT))[0] + 1;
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
      value = self.next(VEC_EXTEND_NEXT);
      if (isPresent(value) && full(values)) reserved(values, self.sizeHint(stdAt(VEC_EXTEND_SIZE_HINT))[0] + 1);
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

/**
 * Every item of `self` pushed onto `values`, which has room for them, as Rust steps it. A panic
 * drops what was gathered; a fold has dropped the iterator, which takes it by value, and an
 * in-place collect drops it after, as its frame unwinds.
 */
function gathered<T>(self: Iter<T>, values: T[], dropValue: ((value: T) => void) | undefined, stepped: "fold" | "tryFold" | "itemAt"): T[] {
  try {
    if (stepped === "itemAt") {
      const length = self.sizeHint()[0];
      for (let index = 0; index < length; index++) values.push(self.itemAt(index));
    } else if (stepped === "fold") {
      self.fold(undefined, (_unit, value) => {
        values.push(value);
        return undefined;
      });
    } else {
      self.tryFold<undefined, never>(undefined, (_unit, value) => {
        values.push(value);
        return proceed(undefined);
      });
    }
  } catch (error) {
    unwinding(error, () => {
      if (dropValue !== undefined) dropEach(values, dropValue);
      if (stepped !== "fold") self.drop();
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
  // Rust halves the capacity as an integer: two left of five are kept in place.
  if (!advanced || kept.length >= Math.floor(buffer.cap / 2)) {
    if (Array.isArray(self.origin)) moveElements(self.origin, kept);
    return made(kept, layout ?? buffer.layout, buffer.cap);
  }
  const values = made<T, RustLayout>([], layout ?? buffer.layout, 0);
  reserved(values, kept.length);
  values.push(...kept);
  return values;
}

/** `FromIterator` of text into a `String`: of `char`s, `&str`s, `String`s, or `Cow<str>`s. */
/** The text of a part: a cow of it is what it holds. */
function partText(part: string | Cow<string, string>): string {
  return typeof part === "string" ? part : part[0];
}

/** `text`, extended by each part by a `for_each`, which the impl of their kind calls at `site`. */
function joined<P extends string | Cow<string, string>>(text: string, self: Iter<P>, site: StdSite): string {
  let joinedText = text;
  forEach(self, (part) => {
    joinedText += partText(part);
  }, stdAt(site));
  return joinedText;
}

/** `String`'s `FromIterator` of text, or of a cow of it: each part pushed by a `for_each`. */
export function collectString(self: Iter<string | Cow<string, string>>): string {
  return joined("", self, STRING_EXTEND_STRS_FOR_EACH);
}

/** `FromIterator<Box<str>>`: each box's text pushed by a `for_each`. */
export function collectStringBoxes(self: Iter<string>): string {
  return joined("", self, STRING_EXTEND_BOXES_FOR_EACH);
}

/** `FromIterator<char>`: the iterator's lower bound reserved, then each pushed by a `for_each`. */
export function collectStringChars(self: Iter<string>): string {
  owning(self, () => self.sizeHint(stdAt(STRING_EXTEND_SIZE_HINT)));
  return joined("", self, STRING_EXTEND_CHARS_FOR_EACH);
}

/** `FromIterator<String>`: the first string, which the rest extend. */
export function collectStringStrings(self: Iter<string>): string {
  return extendedFirst(self, STRING_FROM_STRINGS_NEXT, STRING_EXTEND_STRINGS_FOR_EACH);
}

/** `FromIterator<Cow<str>>`: the first cow made owned, which the rest extend. */
export function collectStringCows(self: Iter<Cow<string, string>>): string {
  return extendedFirst(self, STRING_FROM_COWS_NEXT, STRING_EXTEND_COWS_FOR_EACH);
}

/** The first part, taken where Rust's takes it at `site`, extended by the rest at `rest`. */
function extendedFirst<P extends string | Cow<string, string>>(self: Iter<P>, site: StdSite, rest: StdSite): string {
  const first = owning(self, () => self.next(site));
  if (!isPresent(first)) {
    self.drop();
    return "";
  }
  return joined(partText(unwrapSome(first)), self, rest);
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
    // Rust's extends the list by a `for_each`, which folds.
    self.fold(undefined, (_gathered: undefined, value: T) => pushBackLinkedList(list, value), undefined, stdAt(ITERATOR_FOR_EACH_FOLD));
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

/** `()`'s `FromIterator`: a `for_each` that keeps nothing, which folds through an impl's own `fold`. */
export function collectUnit<T>(self: Iter<T>): undefined {
  return forEach(self, () => undefined, stdAt(UNIT_FROM_ITER_FOR_EACH));
}

/** `()`'s `Extend`: a `for_each` that drops what it is given. */
export function extendUnit<T>(self: Iter<T>): undefined {
  return forEach(self, () => undefined, stdAt(UNIT_EXTEND_FOR_EACH));
}

/**
 * `try_process`: the collection its own `FromIterator` makes of a shunt of the items, which a
 * `None` or an error stops, then dropped where one did. A vector of the payloads, and what is
 * built from one, gathers them by the shunt's `next`, each a `try_fold` of the source; a map, a
 * set, a list, a string and `()` fold the shunt once.
 */
function collectShunted<T, U, R, C>(
  self: Iter<T>,
  step: (item: T) => Step<U, R>,
  collect: (shunt: ShuntIter<T, U, R>) => C,
  dropPayload?: (value: U) => void,
  dropBuilt?: (built: C) => void,
): { readonly stopped: false; readonly built: C } | { readonly stopped: true; readonly residual: R } {
  return shunted(new ShuntIter(self, step, dropPayload), collect, dropBuilt);
}

/** Collects until an item is `None`, which drops the rest of the iterator, then what was gathered. */
export function collectOption<U>(self: Iter<Option<U>>, dropItem?: (value: U) => void): Option<U[]> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectVec(shunt, dropItem), dropItem, dropValues(dropItem)));
}

export function collectOptionVec<U>(self: Iter<Option<U>>, dropItem?: (value: U) => void, layout?: SortLayout): Option<U[]> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectVec(shunt, dropItem, layout), dropItem, dropValues(dropItem)));
}

/** A string of the payloads, by the `FromIterator` of what they are, `collect`. */
export function collectOptionString<P extends string | Cow<string, string>>(self: Iter<Option<P>>, collect: (parts: Iter<P>) => string): Option<string> {
  return gatheredOption(collectShunted(self, optionStep, collect));
}

export function collectOptionUnit(self: Iter<Option<undefined>>): Option<undefined> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectUnit(shunt)));
}

export function collectOptionHashMap<K, V, S>(self: Iter<Option<[K, V]>>, hash: Hash<K>, eq: PartialEq<K>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, drops?: EntryDrops<K, V>): Option<HashMap<K, V, S>> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectHashMap(shunt, hash, eq, stateDefault, build, layout, group, drops), dropEntry(drops), dropEntries(drops)));
}

export function collectOptionHashSet<T, S>(self: Iter<Option<T>>, hash: Hash<T>, eq: PartialEq<T>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, dropValue?: (value: T) => void): Option<HashSet<T, S>> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectHashSet(shunt, hash, eq, stateDefault, build, layout, group, dropValue), dropValue, dropValues(dropValue)));
}

export function collectOptionBTreeMap<K, V>(self: Iter<Option<[K, V]>>, ord: Ord<K>, eq: PartialEq<K>, layout: SortLayout, drops?: EntryDrops<K, V>): Option<BTreeMap<K, V>> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectBTreeMap(shunt, ord, eq, layout, drops), dropEntry(drops), dropEntries(drops)));
}

export function collectOptionBTreeSet<T>(self: Iter<Option<T>>, ord: Ord<T>, order: PartialOrd<T>, eq: PartialEq<T>, layout: SortLayout, dropValue?: (value: T) => void): Option<BTreeSet<T>> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectBTreeSet(shunt, ord, order, eq, layout, dropValue), dropValue, dropValues(dropValue)));
}

export function collectOptionVecDeque<T>(self: Iter<Option<T>>, layout?: SortLayout, dropValue?: (value: T) => void): Option<VecDeque<T>> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectVecDeque(shunt, layout, dropValue), dropValue, dropValues(dropValue)));
}

export function collectOptionLinkedList<T>(self: Iter<Option<T>>, dropValue?: (value: T) => void): Option<LinkedList<T>> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectLinkedList(shunt, dropValue), dropValue, dropValues(dropValue)));
}

export function collectOptionBinaryHeap<T>(self: Iter<Option<T>>, order: PartialOrd<T>, layout?: SortLayout, dropValue?: (value: T) => void): Option<BinaryHeap<T>> {
  return gatheredOption(collectShunted(self, optionStep, (shunt) => collectBinaryHeap(shunt, order, layout, dropValue), dropValue, dropValues(dropValue)));
}

/** Collects until an item is an `Err`, which drops the rest of the iterator, then what was gathered. */
export function collectResult<U, E>(self: Iter<Result<U, E>>, dropItem?: (value: U) => void): Result<U[], E> {
  return gatheredResult(collectShunted(self, resultStep<U, E>, (shunt) => collectVec(shunt, dropItem), dropItem, dropValues(dropItem)));
}

export function collectResultVec<U, E>(self: Iter<Result<U, E>>, dropItem?: (value: U) => void, layout?: SortLayout): Result<U[], E> {
  return gatheredResult(collectShunted(self, resultStep<U, E>, (shunt) => collectVec(shunt, dropItem, layout), dropItem, dropValues(dropItem)));
}

export function collectResultString<P extends string | Cow<string, string>, E>(self: Iter<Result<P, E>>, collect: (parts: Iter<P>) => string): Result<string, E> {
  return gatheredResult(collectShunted(self, resultStep<P, E>, collect));
}

export function collectResultUnit<E>(self: Iter<Result<undefined, E>>): Result<undefined, E> {
  return gatheredResult(collectShunted(self, resultStep<undefined, E>, (shunt) => collectUnit(shunt)));
}

export function collectResultHashMap<K, V, S, E>(self: Iter<Result<[K, V], E>>, hash: Hash<K>, eq: PartialEq<K>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, drops?: EntryDrops<K, V>): Result<HashMap<K, V, S>, E> {
  return gatheredResult(collectShunted(self, resultStep<[K, V], E>, (shunt) => collectHashMap(shunt, hash, eq, stateDefault, build, layout, group, drops), dropEntry(drops), dropEntries(drops)));
}

export function collectResultHashSet<T, S, E>(self: Iter<Result<T, E>>, hash: Hash<T>, eq: PartialEq<T>, stateDefault: Default<S>, build: BuildHasher<S>, layout: SortLayout | undefined, group: Group, dropValue?: (value: T) => void): Result<HashSet<T, S>, E> {
  return gatheredResult(collectShunted(self, resultStep<T, E>, (shunt) => collectHashSet(shunt, hash, eq, stateDefault, build, layout, group, dropValue), dropValue, dropValues(dropValue)));
}

export function collectResultBTreeMap<K, V, E>(self: Iter<Result<[K, V], E>>, ord: Ord<K>, eq: PartialEq<K>, layout: SortLayout, drops?: EntryDrops<K, V>): Result<BTreeMap<K, V>, E> {
  return gatheredResult(collectShunted(self, resultStep<[K, V], E>, (shunt) => collectBTreeMap(shunt, ord, eq, layout, drops), dropEntry(drops), dropEntries(drops)));
}

export function collectResultBTreeSet<T, E>(self: Iter<Result<T, E>>, ord: Ord<T>, order: PartialOrd<T>, eq: PartialEq<T>, layout: SortLayout, dropValue?: (value: T) => void): Result<BTreeSet<T>, E> {
  return gatheredResult(collectShunted(self, resultStep<T, E>, (shunt) => collectBTreeSet(shunt, ord, order, eq, layout, dropValue), dropValue, dropValues(dropValue)));
}

export function collectResultVecDeque<T, E>(self: Iter<Result<T, E>>, layout?: SortLayout, dropValue?: (value: T) => void): Result<VecDeque<T>, E> {
  return gatheredResult(collectShunted(self, resultStep<T, E>, (shunt) => collectVecDeque(shunt, layout, dropValue), dropValue, dropValues(dropValue)));
}

export function collectResultLinkedList<T, E>(self: Iter<Result<T, E>>, dropValue?: (value: T) => void): Result<LinkedList<T>, E> {
  return gatheredResult(collectShunted(self, resultStep<T, E>, (shunt) => collectLinkedList(shunt, dropValue), dropValue, dropValues(dropValue)));
}

export function collectResultBinaryHeap<T, E>(self: Iter<Result<T, E>>, order: PartialOrd<T>, layout?: SortLayout, dropValue?: (value: T) => void): Result<BinaryHeap<T>, E> {
  return gatheredResult(collectShunted(self, resultStep<T, E>, (shunt) => collectBinaryHeap(shunt, order, layout, dropValue), dropValue, dropValues(dropValue)));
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
