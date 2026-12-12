// The collections that hold values of the program's generic code takes as functions, each turned
// in place: every element, or every key or value, made the function or made the value again. A
// collection that orders or hashes what it holds reads each through the function made of it, by
// records that read the value it holds. One that holds mutable references generic code made has each
// made what code that names its type holds, which its records read either way.

import type { BorrowRef, BorrowRefMut } from "../cell/borrow-guards.ts";
import type { MutexGuard, RwLockReadGuard, RwLockWriteGuard } from "../sync/sync.ts";
import type { BinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import { type BTreeMap, handles, valuesMut as treeValues } from "../collections/btree-map/btree-map.ts";
import { keyAt } from "../collections/btree-map/tree/node.ts";
import type { BTreeEntry } from "../collections/btree-map/entry.ts";
import type { BTreeSet } from "../collections/btree-set/btree-set.ts";
import type { Entry as HashEntry } from "../collections/hash-map/entry.ts";
import { type HashMap, valuesMut as hashValues } from "../collections/hash-map/hash-map.ts";
import type { HashSet } from "../collections/hash-set/hash-set.ts";
import { type LinkedList, places as listPlaces } from "../collections/linked-list/linked-list.ts";
import { iterMut as dequePlaces, type VecDeque } from "../collections/vec-deque/vec-deque.ts";
import type { Iter } from "../iter/iter.ts";
import { heldRecord } from "./closure.ts";
import type { Ref } from "./ref.ts";

type Mapping<T> = (value: T) => unknown;
type Remake = (value: unknown) => unknown;

/** `record`, reading each value through the function `remake` makes of it, where it is handed one. */
function readThrough<R extends object>(record: R, remake: Remake | undefined): R {
  return remake === undefined ? record : heldRecord(record, remake, {});
}

/** Turns what each place holds into what `mapping` makes of it. */
function mapPlaces<T>(places: Iterable<Ref<T>>, mapping: Mapping<T>): undefined {
  for (const place of places) Reflect.set(place, "v", mapping(place.v));
}

/** The places an iterator of them gives. */
function placesOf<T>(iterator: Iter<Ref<T>>): Ref<T>[] {
  const places: Ref<T>[] = [];
  for (let place = iterator.next(); place !== null; place = iterator.next()) places.push(place);
  return places;
}

export function mapDeque<T>(deque: VecDeque<T>, mapping: Mapping<T>): undefined {
  mapPlaces(placesOf(dequePlaces(deque)), mapping);
}

export function mapList<T>(list: LinkedList<T>, mapping: Mapping<T>): undefined {
  mapPlaces(listPlaces(list), mapping);
}

export function mapHashValues<K, V, S>(map: HashMap<K, V, S>, mapping: Mapping<V>): undefined {
  mapPlaces(placesOf(hashValues(map)), mapping);
}

export function mapTreeValues<K, V>(map: BTreeMap<K, V>, mapping: Mapping<V>): undefined {
  mapPlaces(placesOf(treeValues(map)), mapping);
}

/** Each key of a hash map, which hashes and compares them by records that read the value. */
export function mapHashKeys<K, V, S>(map: HashMap<K, V, S>, mapping: Mapping<K>, remake?: Remake): undefined {
  Reflect.set(map, "keyHash", readThrough(map.keyHash, remake));
  Reflect.set(map, "keyEq", readThrough(map.keyEq, remake));
  for (const { pair } of map.store.entries()) Reflect.set(pair, "key", mapping(pair.key));
}

export function mapHashSet<T, S>(set: HashSet<T, S>, mapping: Mapping<T>, remake?: Remake): undefined {
  mapHashKeys(set.map, mapping, remake);
}

/** Each key of a tree map, which orders them by a record that reads the value. */
export function mapTreeKeys<K, V>(map: BTreeMap<K, V>, mapping: Mapping<K>, remake?: Remake): undefined {
  Reflect.set(map, "keyOrd", readThrough(map.keyOrd, remake));
  for (const kv of handles(map)) Reflect.set(kv.node.keys, kv.index, mapping(keyAt(kv)));
}

export function mapTreeSet<T>(set: BTreeSet<T>, mapping: Mapping<T>, remake?: Remake): undefined {
  Reflect.set(set, "elementOrd", readThrough(set.elementOrd, remake));
  mapTreeKeys(set.map, mapping, remake);
}

/** Each element of a heap, which orders them by a record that reads the value. */
export function mapHeap<T>(heap: BinaryHeap<T>, mapping: Mapping<T>, remake?: Remake): undefined {
  Reflect.set(heap, "order", readThrough(heap.order, remake));
  heap.values.forEach((value, index) => {
    Reflect.set(heap.values, index, mapping(value));
  });
}

/** Each value of the map a hash map's entry reaches, the entry's own among them. */
export function mapHashEntry<K, V>(entry: HashEntry<K, V>, mapping: Mapping<V>): undefined {
  for (const { pair } of entry.store.entries()) Reflect.set(pair, "value", mapping(pair.value));
}

/** Each value of the map a tree map's entry reaches, the entry's own among them. */
export function mapTreeEntry<K, V>(entry: BTreeEntry<K, V>, mapping: Mapping<V>): undefined {
  mapTreeValues(entry.map, mapping);
}

/** Turns the value a cell's guard lends, in place, where the guard lends it. */
export function mapBorrowed<T>(guard: BorrowRef<T> | BorrowRefMut<T>, mapping: Mapping<T>): undefined {
  guard.borrow.turn(mapping);
}

/** Turns the value a lock's guard lends, which the lock holds. */
export function mapGuarded<T>(
  guard: MutexGuard<T> | RwLockReadGuard<T> | RwLockWriteGuard<T>,
  mapping: Mapping<T>,
): undefined {
  Reflect.set(guard.owner, "value", mapping(guard.owner.value));
}
