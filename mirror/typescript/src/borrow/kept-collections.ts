import type { BinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import type { BTreeMap } from "../collections/btree-map/btree-map.ts";
import type { Node } from "../collections/btree-map/tree/node.ts";
import type { BTreeSet } from "../collections/btree-set/btree-set.ts";
import type { HashMap } from "../collections/hash-map/hash-map.ts";
import type { Store } from "../collections/hash-map/store/store.ts";
import type { HashSet } from "../collections/hash-set/hash-set.ts";
import type { LinkedList } from "../collections/linked-list/linked-list.ts";
import { held, slot, type VecDeque } from "../collections/vec-deque/vec-deque.ts";
import { Making, narrowed } from "./kept-holders.ts";

/**
 * What a call gives back inside a collection of the standard library's, each value of a type
 * parameter an impl for every `Cow` keeps the place of what it borrows in made the caller's in the
 * slot, node or entry it is in, so the collection keeps its buffer, its nodes and where each of its
 * values lies, and no key is hashed or compared again: one made the caller's hashes and compares as
 * it did.
 */

/** The values of `deque`, front to back, in its ring. */
export function givenDeque<T, U>(deque: VecDeque<T>, make: (value: T) => U): VecDeque<U>;
export function givenDeque<T, U extends T>(deque: VecDeque<T>, make: (value: T) => U): VecDeque<U> {
	const making = new Making(make);
	for (let index = 0; index < deque.len; index += 1) {
		const position = slot(deque, index);
		deque.ring[position] = making.of(held(deque, position));
	}
	return narrowed(deque, (given: VecDeque<T>): given is VecDeque<U> => {
		for (let index = 0; index < given.len; index += 1) {
			if (!making.is(held(given, slot(given, index)))) return false;
		}
		return true;
	});
}

export function givenHeap<T, U>(heap: BinaryHeap<T>, make: (value: T) => U): BinaryHeap<U>;
export function givenHeap<T, U extends T>(heap: BinaryHeap<T>, make: (value: T) => U): BinaryHeap<U> {
	const making = new Making(make);
	const values = heap.values;
	values.forEach((value, index) => {
		values[index] = making.of(value);
	});
	return narrowed(heap, (given: BinaryHeap<T>): given is BinaryHeap<U> => given.values.every((value) => making.is(value)));
}

export function givenList<T, U>(list: LinkedList<T>, make: (value: T) => U): LinkedList<U>;
export function givenList<T, U extends T>(list: LinkedList<T>, make: (value: T) => U): LinkedList<U> {
	const making = new Making(make);
	for (let node = list.head; node !== null; node = node.next) node.element = making.of(node.element);
	return narrowed(list, (given: LinkedList<T>): given is LinkedList<U> => {
		for (let node = given.head; node !== null; node = node.next) {
			if (!making.is(node.element)) return false;
		}
		return true;
	});
}

/** Each key and value of `node` and of the nodes below it, in place. */
export function madeNode<K, V, L extends K, W extends V>(node: Node<K, V>, keys: Making<K, L>, values: Making<V, W>): undefined {
	const stored = node.keys;
	stored.forEach((key, index) => {
		stored[index] = keys.of(key);
	});
	const valued = node.values;
	valued.forEach((value, index) => {
		valued[index] = values.of(value);
	});
	for (const edge of node.edges ?? []) madeNode(edge, keys, values);
	return undefined;
}

/** Whether each key and value of `node` and of the nodes below it is one `keys` and `values` made. */
export function nodeMade<K, V, L extends K, W extends V>(node: Node<K, V>, keys: Making<K, L>, values: Making<V, W>): boolean {
	return (
		node.keys.every((key) => keys.is(key)) &&
		node.values.every((value) => values.is(value)) &&
		(node.edges ?? []).every((edge) => nodeMade(edge, keys, values))
	);
}

export function givenBTreeMap<K, V, L, W>(
	map: BTreeMap<K, V>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): BTreeMap<L, W>;
export function givenBTreeMap<K, V, L extends K, W extends V>(
	map: BTreeMap<K, V>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): BTreeMap<L, W> {
	const keys = new Making(makeKey);
	const values = new Making(makeValue);
	if (map.root !== null) madeNode(map.root, keys, values);
	return narrowed(
		map,
		(given: BTreeMap<K, V>): given is BTreeMap<L, W> => given.root === null || nodeMade(given.root, keys, values),
	);
}

export function givenBTreeSet<T, U>(set: BTreeSet<T>, make: (value: T) => U): BTreeSet<U>;
export function givenBTreeSet<T, U extends T>(set: BTreeSet<T>, make: (value: T) => U): BTreeSet<U> {
	const keys = new Making(make);
	if (set.map.root !== null) madeNode(set.map.root, keys, new Making((value: true) => value));
	return narrowed(
		set,
		(given: BTreeSet<T>): given is BTreeSet<U> => given.map.root === null || keysMade(given.map.root, keys),
	);
}

/** Whether each key of `node` and of the nodes below it is one `keys` made. */
function keysMade<K, V, L extends K>(node: Node<K, V>, keys: Making<K, L>): boolean {
	return node.keys.every((key) => keys.is(key)) && (node.edges ?? []).every((edge) => keysMade(edge, keys));
}

export function givenHashMap<K, V, S, L, W>(
	map: HashMap<K, V, S>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): HashMap<L, W, S>;
export function givenHashMap<K, V, S, L extends K, W extends V>(
	map: HashMap<K, V, S>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): HashMap<L, W, S> {
	const keys = new Making(makeKey);
	const values = new Making(makeValue);
	madeStore(map.store, keys, values);
	return narrowed(map, (given: HashMap<K, V, S>): given is HashMap<L, W, S> => storeMade(given.store, keys, values));
}

/** Each key and value of `store`, in the pair it is in. */
export function madeStore<K, V, L extends K, W extends V>(store: Store<K, V>, keys: Making<K, L>, values: Making<V, W>): undefined {
	for (const { pair } of store.entries()) {
		pair.key = keys.of(pair.key);
		pair.value = values.of(pair.value);
	}
	return undefined;
}

/** Whether each key and value of `store` is one `keys` and `values` made. */
export function storeMade<K, V, L extends K, W extends V>(store: Store<K, V>, keys: Making<K, L>, values: Making<V, W>): boolean {
	return store.entries().every(({ pair }) => keys.is(pair.key) && values.is(pair.value));
}

export function givenHashSet<T, S, U>(set: HashSet<T, S>, make: (value: T) => U): HashSet<U, S>;
export function givenHashSet<T, S, U extends T>(set: HashSet<T, S>, make: (value: T) => U): HashSet<U, S> {
	const keys = new Making(make);
	for (const { pair } of set.map.store.entries()) pair.key = keys.of(pair.key);
	return narrowed(set, (given: HashSet<T, S>): given is HashSet<U, S> =>
		given.map.store.entries().every(({ pair }) => keys.is(pair.key)),
	);
}
