import type { BTreeEntry } from "../collections/btree-map/entry.ts";
import type { Handle, Node } from "../collections/btree-map/tree/node.ts";
import type { Entry } from "../collections/hash-map/entry.ts";
import type { HashMap } from "../collections/hash-map/hash-map.ts";
import type { Located, Store } from "../collections/hash-map/store/store.ts";
import type { HashSet } from "../collections/hash-set/hash-set.ts";
import { givenHashMap, givenHashSet } from "./kept-collections.ts";
import { givenBTreeEntry, givenEntry } from "./kept-guards.ts";
import { handedCopy } from "./kept-handed.ts";
import { copiedTree } from "./kept-handed-holders.ts";

/**
 * What a call hands generic code inside a hash map, a hash set or an entry of a map it shares, where
 * an impl for every `Cow` keeps where what each borrows lies: a copy of its own, each pair a copy
 * that lies in the bucket of the caller's, its keys and values made in the copy, so the caller's
 * stays as it holds it and no key is hashed or compared again.
 */

/** A copy of `store`, each pair one of its own in the bucket of the pair it copies, and the entry of the copy of each of its entries. */
function copiedStore<K, V>(store: Store<K, V>): {
	readonly store: Store<K, V>;
	readonly located: (found: Located<K, V>) => Located<K, V>;
} {
	const copy = store.clone((pair) => ({ key: pair.key, value: pair.value, hash: pair.hash }));
	// The two iterate in the same order, which nothing changes while the copy is shared.
	const across = (from: Store<K, V>, to: Store<K, V>, found: Located<K, V>): Located<K, V> => {
		const position = from.entries().findIndex((each) => each.pair === found.pair);
		const located = to.entries()[position];
		if (located === undefined) throw new Error("rydshift: a copy of a hash map holds no entry where the map does");
		return located;
	};
	copy.bucket = (entry) => store.bucket(across(copy, store, entry));
	return { store: copy, located: (found) => across(store, copy, found) };
}

export function handedHashMap<K, V, S, L, W>(map: HashMap<K, V, S>, makeKey: (key: K) => L, makeValue: (value: V) => W): HashMap<L, W, S>;
export function handedHashMap<K, V, S>(map: HashMap<K, V, S>, makeKey: (key: K) => K, makeValue: (value: V) => V): HashMap<K, V, S> {
	const copy = Object.assign(handedCopy(map), { store: copiedStore(map.store).store });
	return givenHashMap(copy, makeKey, makeValue);
}

export function handedHashSet<T, S, H>(set: HashSet<T, S>, make: (value: T) => H): HashSet<H, S>;
export function handedHashSet<T, S>(set: HashSet<T, S>, make: (value: T) => T): HashSet<T, S> {
	const map = Object.assign(handedCopy(set.map), { store: copiedStore(set.map.store).store });
	return givenHashSet(Object.assign(handedCopy(set), { map }), make);
}

/** An entry of a shared hash map: one of a copy of the map, at the copy of the pair it is of. */
export function handedEntry<K, V, L, W>(entry: Entry<K, V>, makeKey: (key: K) => L, makeValue: (value: V) => W): Entry<L, W>;
export function handedEntry<K, V>(entry: Entry<K, V>, makeKey: (key: K) => K, makeValue: (value: V) => V): Entry<K, V> {
	const { store, located } = copiedStore(entry.store);
	const found = entry.found === null ? null : located(entry.found);
	return givenEntry(Object.assign(handedCopy(entry), { store, found }), makeKey, makeValue);
}

/** An entry of a shared tree map: one of a copy of the tree, at the copy of the node it is at. */
export function handedBTreeEntry<K, V, L, W>(
	entry: BTreeEntry<K, V>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): BTreeEntry<L, W>;
export function handedBTreeEntry<K, V>(
	entry: BTreeEntry<K, V>,
	makeKey: (key: K) => K,
	makeValue: (value: V) => V,
): BTreeEntry<K, V> {
	const nodes = new Map<Node<K, V>, Node<K, V>>();
	const map = copiedTree(entry.map, nodes);
	const moved = (handle: Handle<K, V> | null): Handle<K, V> | null => {
		if (handle === null) return null;
		const node = nodes.get(handle.node);
		if (node === undefined) throw new Error("rydshift: an entry of a tree map at a node outside the map");
		return { node, index: handle.index };
	};
	const copy = Object.assign(handedCopy(entry), { map, kv: moved(entry.kv), edge: moved(entry.edge) });
	return givenBTreeEntry(copy, makeKey, makeValue);
}
