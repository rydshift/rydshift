// The codecs of the standard library's collections, the same for an island and for a worker's
// message: each is written with what its Rust keeps beside its elements (a buffer's room, a
// table's buckets, a tree's nodes), so the side that reads it makes the same collection, and
// neither hashes nor compares a key to make it.

import { BinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import { BTreeMap, newBTreeMap, valuesMut as treeValues } from "../collections/btree-map/btree-map.ts";
import { countsOf, shapeOf, treeOf } from "../collections/btree-map/tree/shape.ts";
import { BTreeSet } from "../collections/btree-set/btree-set.ts";
import { HashMap, valuesMut as hashValues } from "../collections/hash-map/hash-map.ts";
import type { Group } from "../collections/hash-map/raw/group.ts";
import { readStore, writeStore } from "../collections/hash-map/store/copy.ts";
import { HashSet } from "../collections/hash-set/hash-set.ts";
import { LinkedList, pushBack as pushBackLinkedList } from "../collections/linked-list/linked-list.ts";
import { iterMut as listPlaces } from "../collections/linked-list/records.ts";
import { elements, place as dequePlace, ringOf, slot, VecDeque, zeroSized } from "../collections/vec-deque/vec-deque.ts";
import { sliceMut } from "../vec/indexing.ts";
import { type Lent, misplaced, type Parted, placedParts } from "./parts.ts";
import { ref } from "../lang/ref.ts";
import type { BuildHasher } from "../hash/build.ts";
import type { Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { bufferOf, made } from "../vec/capacity.ts";
import {
	present,
	type Reader,
	readU32,
	readU64,
	readU8,
	type Wire,
	type Writer,
	writeLength,
	writeU64,
	writeU8,
} from "./wire.ts";
import { ownedVec } from "./runs.ts";

/**
 * What a collection whose keys have no impl of a trait is handed for it: it was never given a
 * key, so nothing asks it.
 */
function unasked(trait: string): never {
  throw new Error(`a collection asked for the ${trait} of keys that have none, and it holds no key`);
}

function unhashed<K>(): Hash<K> {
  return { hash: () => unasked("Hash") };
}

function unequal<K>(): PartialEq<K> {
  return { eq: () => unasked("PartialEq") };
}

function unordered<K>(): Ord<K> {
  return { cmp: () => unasked("Ord") };
}

function uncompared<K>(): PartialOrd<K> {
  return { partialCmp: () => unasked("PartialOrd") };
}

function unbuilt<S>(): BuildHasher<S> {
  return { buildHasher: () => unasked("BuildHasher") };
}

/** A `VecDeque<T>`: its elements in order and its buffer, as a vector's, and where they begin in
 * it, which the deque keeps across the copy as a move keeps it. */
export function vecDeque<T>(element: Wire<T>): Wire<VecDeque<T>> {
  const values = ownedVec(element);
  return {
    // An element, and a run of them that is one slice of its ring.
    ...placedParts(
      (held): held is VecDeque<unknown> => held instanceof VecDeque,
      (deque, index) => index < deque.len ? { place: dequePlace(deque, index), wire: element } : undefined,
    ),
    range(place, start, length) {
      const deque = place.v;
      if (!(deque instanceof VecDeque)) return misplaced("a deque");
      const first = slot(deque, start);
      return sliceMut(deque.ring, first, first + length);
    },
    encode(writer, deque) {
      values.encode(writer, intoBuffer(deque));
      writeU64(writer, zeroSized(deque) ? deque.zeroHead : BigInt(deque.head));
    },
    decode(reader) {
      const held = values.decode(reader);
      const head = readU64(reader);
      const deque = ringOf(held, 0, bufferOf(held));
      if (zeroSized(deque)) {
        deque.zeroHead = head;
        return deque;
      }
      return ringOf(held, Number(head), bufferOf(held));
    },
  };
}

/** A `LinkedList<T>`: its length, then its elements front to back. */
export function linkedList<T>(element: Wire<T>): Wire<LinkedList<T>> {
  return {
    ...placedParts(
      (held): held is LinkedList<unknown> => held instanceof LinkedList,
      (list, index) => {
        const found = listPlaces(list).values[index];
        return found === undefined ? undefined : { place: found.value, wire: element };
      },
    ),
    encode(writer, list) {
      writeLength(writer, list.len);
      for (const value of list) element.encode(writer, value);
    },
    decode(reader) {
      const list = new LinkedList<T>();
      const length = readU32(reader);
      for (let index = 0; index < length; index += 1) pushBackLinkedList(list, element.decode(reader));
      return list;
    },
  };
}

/** The part a key or an element a collection keeps in order is, which nothing is lent to change. */
function keyPart(entry: { readonly key: unknown } | undefined, wire: Parted): Lent | undefined {
  if (entry === undefined) return undefined;
  const { key } = entry;
  return { place: ref(() => key, () => misplaced("a key")), wire };
}

/** The deque's elements in order, in an array that holds its buffer. */
function intoBuffer<T>(deque: VecDeque<T>): T[] {
  const held = elements(deque);
  return deque.buffer === undefined ? held : made(held, deque.buffer.layout, deque.buffer.cap);
}

/** A `BinaryHeap<T>`: its vector, in the order of the heap, which needs no comparison to keep. */
export function binaryHeap<T>(element: Wire<T>, order: PartialOrd<T> | undefined): Wire<BinaryHeap<T>> {
  const values = ownedVec(element);
  return {
    ...placedParts(
      (held): held is BinaryHeap<unknown> => held instanceof BinaryHeap,
      (heap, index) => index < heap.values.length ? keyPart({ key: heap.values[index] }, element) : undefined,
    ),
    encode(writer, heap) {
      values.encode(writer, heap.values);
    },
    decode(reader) {
      const heap = new BinaryHeap(order ?? uncompared<T>());
      heap.values = values.decode(reader);
      return heap;
    },
  };
}

/** A `HashMap<K, V, S>`: what builds its hashers, then its table, bucket by bucket. */
export function hashMap<K, V, S>(
  key: Wire<K>,
  value: Wire<V>,
  state: Wire<S>,
  keyHash: Hash<K> | undefined,
  keyEq: PartialEq<K> | undefined,
  build: BuildHasher<S> | undefined,
  group: Group,
): Wire<HashMap<K, V, S>> {
  const entry = {
    write(writer: Writer, entryKey: K, entryValue: V): undefined {
      key.encode(writer, entryKey);
      value.encode(writer, entryValue);
    },
    read(reader: Reader): { key: K; value: V } {
      const readKey = key.decode(reader);
      return { key: readKey, value: value.decode(reader) };
    },
  };
  return {
    // What builds its hashers, then each key and its value.
    ...placedParts(
      (held): held is HashMap<unknown, unknown, unknown> => held instanceof HashMap,
      (map, index) => {
        if (index === 0) return undefined;
        if (index % 2 === 1) return keyPart([...map.store.entries()][(index - 1) / 2]?.pair, key);
        const found = hashValues(map).values[index / 2 - 1];
        return found === undefined ? undefined : { place: found.value, wire: value };
      },
    ),
    encode(writer, map) {
      state.encode(writer, map.state);
      writeStore(writer, map.store, entry);
    },
    decode(reader) {
      const kept = state.decode(reader);
      const store = readStore(reader, group, entry, keyHash?.primitiveKey === true);
      return new HashMap(keyHash ?? unhashed<K>(), keyEq ?? unequal<K>(), kept, build ?? unbuilt<S>(), store);
    },
  };
}

/** A `HashSet<T, S>`: the map of its elements. */
export function hashSet<T, S>(
  element: Wire<T>,
  state: Wire<S>,
  hash: Hash<T> | undefined,
  eq: PartialEq<T> | undefined,
  build: BuildHasher<S> | undefined,
  group: Group,
): Wire<HashSet<T, S>> {
  const map = hashMap(element, present, state, hash, eq, build, group);
  return {
    // What builds its hashers, then each element.
    ...placedParts(
      (held): held is HashSet<unknown, unknown> => held instanceof HashSet,
      (set, index) => index === 0 ? undefined : keyPart([...set.map.store.entries()][index - 1]?.pair, element),
    ),
    encode(writer, set) {
      map.encode(writer, set.map);
    },
    decode: (reader) => new HashSet(map.decode(reader)),
  };
}

/** A `BTreeMap<K, V>`: its length, its tree node by node, then its entries in order. */
export function btreeMap<K, V>(key: Wire<K>, value: Wire<V>, keyOrd: Ord<K> | undefined): Wire<BTreeMap<K, V>> {
  return {
    // Each key and its value, of which only the value is ever lent to change.
    ...placedParts(
      (held): held is BTreeMap<unknown, unknown> => held instanceof BTreeMap,
      (tree, index) => {
        if (index % 2 === 0) {
          const entry = [...tree][index / 2];
          return keyPart(entry === undefined ? undefined : { key: entry[0] }, key);
        }
        const found = treeValues(tree).values[(index - 1) / 2];
        return found === undefined ? undefined : { place: found.value, wire: value };
      },
    ),
    encode(writer, tree) {
      writeLength(writer, tree.length);
      const counts = tree.root === null ? [0] : countsOf(tree.root);
      writeU8(writer, tree.root?.height ?? 0);
      for (const count of counts) writeU8(writer, count);
      for (const [entryKey, entryValue] of tree) {
        key.encode(writer, entryKey);
        value.encode(writer, entryValue);
      }
    },
    decode(reader) {
      const tree = newBTreeMap<K, V>(keyOrd ?? unordered<K>());
      const length = readU32(reader);
      const shape = shapeOf(readU8(reader), () => readU8(reader));
      const root = treeOf<K, V>(shape, () => {
        const entryKey = key.decode(reader);
        return [entryKey, value.decode(reader)];
      });
      if (length > 0) tree.root = root;
      tree.length = length;
      return tree;
    },
  };
}

/** A `BTreeSet<T>`: the map of its elements. */
export function btreeSet<T>(element: Wire<T>, ord: Ord<T> | undefined): Wire<BTreeSet<T>> {
  const order = ord ?? unordered<T>();
  const map = btreeMap(element, present, order);
  return {
    ...placedParts(
      (held): held is BTreeSet<unknown> => held instanceof BTreeSet,
      (set, index) => {
        const entry = [...set.map][index];
        return keyPart(entry === undefined ? undefined : { key: entry[0] }, element);
      },
    ),
    encode(writer, set) {
      map.encode(writer, set.map);
    },
    decode: (reader) => new BTreeSet(map.decode(reader), order),
  };
}
