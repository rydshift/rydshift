// The parts of a collection a call lent an island, each the place its element, key or value is at,
// where Rust's would lie: a shared reference the island gives back names it by its position among
// what the collection crosses as.

import { BinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import { iterPlaced as heapPlaces, laidOutElements as laidOutHeap } from "../collections/binary-heap/placed.ts";
import { BTreeMap } from "../collections/btree-map/btree-map.ts";
import { keysPlaced as treeKeys, laidOutNodes, valuesPlaced as treeValues } from "../collections/btree-map/placed.ts";
import { BTreeSet } from "../collections/btree-set/btree-set.ts";
import { HashMap } from "../collections/hash-map/hash-map.ts";
import { keysPlaced as hashKeys, laidOutEntries, valuesPlaced as hashValues } from "../collections/hash-map/placed.ts";
import { HashSet } from "../collections/hash-set/hash-set.ts";
import { LinkedList } from "../collections/linked-list/linked-list.ts";
import { iterPlaced as listPlaces, laidOutElements as laidOutList } from "../collections/linked-list/placed.ts";
import { iterPlaced as dequePlaces, laidOutElements as laidOutDeque } from "../collections/vec-deque/placed.ts";
import { VecDeque } from "../collections/vec-deque/vec-deque.ts";
import type { Ref } from "../lang/ref.ts";

/**
 * How what a collection holds lies: a row's size and alignment; an entry's, and where its key and
 * its value are in it; a tree node's size, its key's and its value's, and where each row of them
 * starts; or a list node's size and where its element is in it.
 */
export type CollectionMeasures = readonly bigint[];

/** A part of a collection: its place, and which of the types the collection holds it is of. */
export interface CollectionPart {
  readonly place: Ref<unknown>;
  readonly held: number;
}

/** The part of `collection` at `step`, laid out as `measures` say. */
export function collectionPart(collection: unknown, measures: CollectionMeasures, step: number): CollectionPart | undefined {
  const [first = 0n, second = 0n, third = 0n, fourth = 0n, fifth = 0n] = measures;
  const one = (found: { readonly value: Ref<unknown> } | undefined, held = 0) =>
    found === undefined ? undefined : { place: found.value, held };
  // What builds a hash table's hashers comes first, and each key before its value.
  if (collection instanceof HashMap) {
    if (step === 0) return undefined;
    laidOutEntries(collection, first, second, third, fourth);
    const index = Math.floor((step - 1) / 2);
    return step % 2 === 1 ? one(hashKeys(collection).values[index]) : one(hashValues(collection).values[index], 1);
  }
  if (collection instanceof HashSet) {
    laidOutEntries(collection.map, first, second, third, fourth);
    return step === 0 ? undefined : one(hashKeys(collection.map).values[step - 1]);
  }
  const nodes = { node: first, key: second, value: third, keys: fourth, values: fifth };
  if (collection instanceof BTreeMap) {
    laidOutNodes(collection, nodes);
    const index = Math.floor(step / 2);
    return step % 2 === 0 ? one(treeKeys(collection).values[index]) : one(treeValues(collection).values[index], 1);
  }
  if (collection instanceof BTreeSet) return one(treeKeys(laidOutNodes(collection.map, nodes)).values[step]);
  if (collection instanceof VecDeque) return one(dequePlaces(laidOutDeque(collection, first, second)).values[step]);
  if (collection instanceof BinaryHeap) return one(heapPlaces(laidOutHeap(collection, first, second)).values[step]);
  if (collection instanceof LinkedList) return one(listPlaces(laidOutList(collection, first, second)).values[step]);
  return undefined;
}
