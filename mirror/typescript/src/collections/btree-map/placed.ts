// A map's keys and values where the program reads the addresses of references to them: each lies
// in its node, the keys in a row at one offset and the values in a row at another, as the arrays
// of Rust's `LeafNode` hold them.
import type { Location } from "../../lang/location.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import { PlaceAddress, reserved } from "../../lang/address.ts";
import { indexRefUnchecked, type Ref } from "../../lang/ref.ts";
import type { Ord } from "../../lang/traits.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { type Option, some } from "../../option/option.ts";
import { objectPart } from "../../ptr/parts.ts";
import { placed } from "../../ptr/ptr.ts";
import { type Borrow, type BTreeMap, firstKv, handles, lastKv, searchBorrowed } from "./btree-map.ts";
import type { BTreeEntry } from "./entry.ts";
import type { Handle } from "./tree/node.ts";

/**
 * How each laid-out map's nodes are laid out, as rustc lays out a `LeafNode`, which an
 * `InternalNode` begins with.
 */
export interface NodeLayout {
  /** The size of a leaf. */
  readonly node: bigint;
  readonly key: bigint;
  readonly value: bigint;
  /** Where the keys and the values begin in a node. */
  readonly keys: bigint;
  readonly values: bigint;
}

const nodeLayouts = new WeakMap<object, NodeLayout>();

/** `map`, whose nodes are laid out as `layout` says. */
export function laidOutNodes<K, V>(map: BTreeMap<K, V>, layout: NodeLayout): BTreeMap<K, V> {
  nodeLayouts.set(map, layout);
  return map;
}

/**
 * `entry`, of a map whose nodes are laid out as `layout` says, which lends its value where it lies
 * in its node; `object` says the value is an object, which lies there itself.
 */
export function laidOutEntry<K, V>(entry: BTreeEntry<K, V>, layout: NodeLayout, object: boolean): BTreeEntry<K, V> {
  laidOutNodes(entry.map, layout);
  entry.placing = (kv) => {
    const place = valuePlace(entry.map, kv);
    if (object) objectPart(place);
    return place;
  };
  return entry;
}

/** `reference`, to the key or the value `kv` is the handle of, at where it lies in its node. */
function inNode<K, V, T>(map: BTreeMap<K, V>, kv: Handle<K, V>, reference: Ref<T>, part: "keys" | "values"): Ref<T> {
  const layout = nodeLayouts.get(map);
  if (layout === undefined) return reference;
  reserved(kv.node, layout.node);
  const [start, size] = part === "keys" ? [layout.keys, layout.key] : [layout.values, layout.value];
  return placed(reference, new PlaceAddress(kv.node, start + BigInt(kv.index) * size));
}

/** The place of the key `kv` is the handle of, in `map`. */
function keyPlace<K, V>(map: BTreeMap<K, V>, kv: Handle<K, V>): Ref<K> {
  return inNode(map, kv, indexRefUnchecked(kv.node.keys, kv.index), "keys");
}

/** The place of the value `kv` is the handle of, in `map`. */
function valuePlace<K, V>(map: BTreeMap<K, V>, kv: Handle<K, V>): Ref<V> {
  return inNode(map, kv, indexRefUnchecked(kv.node.values, kv.index), "values");
}

/** `get` and `get_mut`, giving the place of the value. */
export function getPlaced<K, V, Q>(self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>): Option<Ref<V>> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  return result.found ? some(valuePlace(self, result.kv)) : null;
}

/** `Index`, giving the place of the value, which there must be. */
export function indexPlaced<K, V, Q>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>, at?: Location,
): Ref<V> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  if (!result.found) return panic("no entry found for key", LITERAL, "report", at);
  return valuePlace(self, result.kv);
}

/** `get_key_value`, its key and value each given as `keyPart` and `valuePart` give its place. */
export function getKeyValuePlaced<K, V, Q, KP, VP>(
  self: BTreeMap<K, V>, key: Q, borrowing: Borrow<K, Q>, ordered: Ord<Q>,
  keyPart: (place: Ref<K>) => KP, valuePart: (place: Ref<V>) => VP,
): Option<[KP, VP]> {
  const result = searchBorrowed(self, key, borrowing, ordered);
  return result.found ? some(parts(self, result.kv, keyPart, valuePart)) : null;
}

/** `first_key_value`, its key and value each given as `keyPart` and `valuePart` give its place. */
export function firstKeyValuePlaced<K, V, KP, VP>(
  self: BTreeMap<K, V>, keyPart: (place: Ref<K>) => KP, valuePart: (place: Ref<V>) => VP,
): Option<[KP, VP]> {
  const kv = firstKv(self);
  return kv === null ? null : some(parts(self, kv, keyPart, valuePart));
}

/** `last_key_value`, its key and value each given as `keyPart` and `valuePart` give its place. */
export function lastKeyValuePlaced<K, V, KP, VP>(
  self: BTreeMap<K, V>, keyPart: (place: Ref<K>) => KP, valuePart: (place: Ref<V>) => VP,
): Option<[KP, VP]> {
  const kv = lastKv(self);
  return kv === null ? null : some(parts(self, kv, keyPart, valuePart));
}

/** `iter` and `iter_mut`, each key and value given as `keyPart` and `valuePart` give its place. */
export function iterPlaced<K, V, KP, VP>(
  self: BTreeMap<K, V>, keyPart: (place: Ref<K>) => KP, valuePart: (place: Ref<V>) => VP,
): ArrayIter<[KP, VP]> {
  return of(handles(self).map((kv) => parts(self, kv, keyPart, valuePart)));
}

/** `keys`, giving the place of each key. */
export function keysPlaced<K, V>(self: BTreeMap<K, V>): ArrayIter<Ref<K>> {
  return of(handles(self).map((kv) => keyPlace(self, kv)));
}

/** `values` and `values_mut`, giving the place of each value. */
export function valuesPlaced<K, V>(self: BTreeMap<K, V>): ArrayIter<Ref<V>> {
  return of(handles(self).map((kv) => valuePlace(self, kv)));
}

function parts<K, V, KP, VP>(
  map: BTreeMap<K, V>, kv: Handle<K, V>, keyPart: (place: Ref<K>) => KP, valuePart: (place: Ref<V>) => VP,
): [KP, VP] {
  return [keyPart(keyPlace(map, kv)), valuePart(valuePlace(map, kv))];
}
