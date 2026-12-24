import { Cell, RefCell } from "../cell/cell.ts";
import { LazyCell, OnceCell } from "../cell/once.ts";
import type { BinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import type { BTreeMap } from "../collections/btree-map/btree-map.ts";
import type { Node } from "../collections/btree-map/tree/node.ts";
import type { BTreeSet } from "../collections/btree-set/btree-set.ts";
import { type LinkedList, ListNode } from "../collections/linked-list/linked-list.ts";
import type { VecDeque } from "../collections/vec-deque/vec-deque.ts";
import type { LineWriter } from "../io/buffered/line-writer.ts";
import { viewing, viewRow } from "../lang/address.ts";
import type { Location } from "../lang/location.ts";
import { trackedOf, tracking } from "../lang/tracked.ts";
import { shared } from "../lang/unsized.ts";
import { Rc, unsizedAllocation, Weak } from "../rc/rc.ts";
import { Mutex, type PoisonError, RwLock, type TryLockError } from "../sync/sync.ts";
import { LocalKey } from "../thread/local.ts";
import { moved } from "../vec/capacity.ts";
import { givenBTreeMap, givenBTreeSet, givenDeque, givenHeap, givenList } from "./kept-collections.ts";
import { handedCopy } from "./kept-handed.ts";
import { givenPoisonError } from "./kept-holders.ts";
import { givenLineWriter } from "./kept-io.ts";

/**
 * What a call hands generic code inside a holder of the standard library's it shares, where an
 * impl for every `Cow` keeps where what each borrows lies. A cell or a lock is a view of the
 * caller's that shares its borrows, its lock and its other fields: a shared read reads a copy of
 * what it holds made by `shared`, a write writes what `given` makes the caller's, and a mutable
 * borrow, a lock or a write is lent what it holds placed in place by `lent`, made the caller's
 * as it ends, which no other code reaches until then. A pointer's allocation is a view that shares
 * its counts. Any other holder is a copy, its own nodes and rows copies that lie where those do.
 */

/** What a holder holds is made by: as a shared read reads it, as a borrow lends it, and back. */
interface Converting<T> {
	readonly shared: (value: T) => T;
	readonly lent: (value: T) => T;
	readonly given: (value: T) => T;
}

/**
 * `view`, of what `source` holds, whose `value` is made by `converting`: lent in place while its
 * `scope` field, the mutable borrow, the lock or the write, is taken, as it is in `source`.
 */
function scoped<T, H extends { value: T }>(view: H, source: H, scope: string, converting: Converting<T>): H {
	let held: { value: T } | undefined;
	Object.defineProperty(view, scope, {
		configurable: true,
		enumerable: true,
		get: (): unknown => Reflect.get(source, scope),
		set: (taken: unknown) => {
			if (taken === true && held === undefined) held = { value: converting.lent(source.value) };
			Reflect.set(source, scope, taken);
			if (taken !== false || held === undefined) return;
			const lent = held;
			held = undefined;
			source.value = converting.given(lent.value);
		},
	});
	Object.defineProperty(view, "value", {
		configurable: true,
		enumerable: true,
		get: (): T => (held === undefined ? converting.shared(source.value) : held.value),
		set: (value: T) => {
			if (held === undefined) source.value = converting.given(value);
			else held.value = value;
		},
	});
	return viewing(view, source);
}

export function handedCell<T, H>(cell: Cell<T>, made: (value: T) => H, given: (value: H) => T): Cell<H>;
export function handedCell<T>(cell: Cell<T>, made: (value: T) => T, given: (value: T) => T): Cell<T> {
	const view = new Cell(cell.value);
	Object.defineProperty(view, "value", {
		configurable: true,
		enumerable: true,
		get: (): T => made(cell.value),
		set: (value: T) => {
			cell.value = given(value);
		},
	});
	return viewing(view, cell);
}

export function handedRefCell<T, H>(cell: RefCell<T>, made: (value: T) => H, lent: (value: T) => H, given: (value: H) => T): RefCell<H>;
export function handedRefCell<T>(cell: RefCell<T>, made: (value: T) => T, lent: (value: T) => T, given: (value: T) => T): RefCell<T> {
	const view = shared(new RefCell(cell.value), () => cell, ["sharedBorrows", "link"]);
	return scoped(view, cell, "mutableBorrowed", { shared: made, lent, given });
}

export function handedMutex<T, H>(lock: Mutex<T>, made: (value: T) => H, lent: (value: T) => H, given: (value: H) => T): Mutex<H>;
export function handedMutex<T>(lock: Mutex<T>, made: (value: T) => T, lent: (value: T) => T, given: (value: T) => T): Mutex<T> {
	const view = shared(new Mutex(lock.value), () => lock, ["poisoned", "link"]);
	return scoped(view, lock, "locked", { shared: made, lent, given });
}

export function handedRwLock<T, H>(lock: RwLock<T>, made: (value: T) => H, lent: (value: T) => H, given: (value: H) => T): RwLock<H>;
export function handedRwLock<T>(lock: RwLock<T>, made: (value: T) => T, lent: (value: T) => T, given: (value: T) => T): RwLock<T> {
	const view = shared(new RwLock(lock.value), () => lock, ["readers", "poisoned", "link"]);
	return scoped(view, lock, "writing", { shared: made, lent, given });
}

/** `OnceCell` or `OnceLock`: its value read as a copy once it holds one, and set as the caller's. */
export function handedOnceCell<T, H>(cell: OnceCell<T>, made: (value: T) => H, given: (value: H) => T): OnceCell<H>;
export function handedOnceCell<T>(cell: OnceCell<T>, made: (value: T) => T, given: (value: T) => T): OnceCell<T> {
	const view = shared(new OnceCell(cell.slot, cell.kind), () => cell, ["link"]);
	let seen = cell.slot;
	let read: OnceCell<T>["slot"] = seen.full ? { full: true, value: made(seen.value) } : seen;
	Object.defineProperty(view, "slot", {
		configurable: true,
		enumerable: true,
		get: (): OnceCell<T>["slot"] => {
			const now = cell.slot;
			if (now !== seen) read = now.full ? { full: true, value: made(now.value) } : now;
			seen = now;
			return read;
		},
		set: (slot: OnceCell<T>["slot"]) => {
			cell.slot = slot.full ? { full: true, value: given(slot.value) } : slot;
			seen = cell.slot;
			read = slot;
		},
	});
	return viewing(view, cell);
}

/** `LazyCell` or `LazyLock`: its value read as a copy, and the value its closure makes set as the caller's. */
export function handedLazyCell<T, H>(cell: LazyCell<T>, made: (value: T) => H, given: (value: H) => T): LazyCell<H>;
export function handedLazyCell<T>(cell: LazyCell<T>, made: (value: T) => T, given: (value: T) => T): LazyCell<T> {
	const view = new LazyCell(cell.state, cell.kind);
	Object.defineProperty(view, "state", {
		configurable: true,
		enumerable: true,
		get: (): LazyCell<T>["state"] => {
			const state = cell.state;
			if (state.tag === "init") return { tag: "init", value: made(state.value) };
			if (state.tag === "uninit") return { tag: "uninit", make: madeLazily(state.make, made) };
			return state;
		},
		set: (state: LazyCell<T>["state"]) => {
			cell.state = state.tag === "init" ? { tag: "init", value: given(state.value) } : state;
		},
	});
	return viewing(view, cell);
}

/**
 * What `make` makes, made by `made`: one that tracks its caller as `make` does, handed the lines the
 * force of the view hands it, as the force of the caller's would.
 */
function madeLazily<T>(make: () => T, made: (value: T) => T): () => T {
	const tracked = trackedOf(make);
	if (tracked === undefined) return () => made(make());
	return tracking<[], T>((caller: Location, traitCaller: Location) => made(tracked(caller, traitCaller)));
}

/** A thread's local key, which every reach of it shares: the thread's value read as a copy, and set as the caller's. */
export function handedLocalKey<T, H>(key: LocalKey<T>, made: (value: T) => H, given: (value: H) => T): LocalKey<H>;
export function handedLocalKey<T>(key: LocalKey<T>, made: (value: T) => T, given: (value: T) => T): LocalKey<T> {
	const view = new LocalKey(key.initializer, key.dropValue, key.made);
	const reading = (slot: LocalKey<T>["slot"]): LocalKey<T>["slot"] =>
		slot?.alive === true ? { alive: true, value: made(slot.value) } : slot;
	// The slot read is the one written, or the same copy, while the thread's is the same.
	let seen = key.slot;
	let read = reading(seen);
	Object.defineProperty(view, "slot", {
		configurable: true,
		enumerable: true,
		get: (): LocalKey<T>["slot"] => {
			const now = key.slot;
			if (now !== seen) read = reading(now);
			seen = now;
			return read;
		},
		set: (slot: LocalKey<T>["slot"]) => {
			key.slot = slot?.alive === true ? { alive: true, value: given(slot.value) } : slot;
			seen = key.slot;
			read = slot;
		},
	});
	return viewing(view, key);
}

/** A guard shared, which lends what it guards only to read: a copy of that made by `made`. */
export function handedGuard<T, H, G extends { readonly v: T }, J extends { readonly v: H } = { readonly v: H }>(guard: G, made: (value: T) => H): J;
export function handedGuard<T, G extends { readonly v: T }>(guard: G, made: (value: T) => T): G {
	const view: G = Object.create(guard);
	Object.defineProperty(view, "v", { configurable: true, enumerable: true, get: (): T => made(guard.v) });
	return viewing(view, guard);
}

/** `Rc` or `Arc`, whose value every pointer to it shares: one of a view of its allocation, which shares its counts. */
export function handedRc<T, H>(pointer: Rc<T>, made: (value: T) => H): Rc<H>;
export function handedRc<T>(pointer: Rc<T>, made: (value: T) => T): Rc<T> {
	return new Rc(unsizedAllocation(pointer.allocation, (held) => made(held.value)));
}

export function handedWeak<T, H>(pointer: Weak<T>, made: (value: T) => H): Weak<H>;
export function handedWeak<T>(pointer: Weak<T>, made: (value: T) => T): Weak<T> {
	const allocation = pointer.allocation;
	return new Weak(allocation === null ? null : unsizedAllocation(allocation, (held) => made(held.value)));
}

export function handedTryLockError<T, H>(error: TryLockError<T>, made: (value: T) => H): TryLockError<H>;
export function handedTryLockError<T>(error: TryLockError<T>, made: (value: T) => T): TryLockError<T> {
	if (error.tag === "WouldBlock") return error;
	const poisoned: PoisonError<T> = givenPoisonError(handedCopy(error[0]), made);
	return { tag: "Poisoned", 0: poisoned };
}

export function handedLineWriter<W, H>(writer: LineWriter<W>, made: (inner: W) => H): LineWriter<H>;
export function handedLineWriter<W>(writer: LineWriter<W>, made: (inner: W) => W): LineWriter<W> {
	const copy = Object.assign(handedCopy(writer), { inner: handedCopy(writer.inner) });
	return givenLineWriter(copy, made);
}

/** A copy of `values`, a row of a holder's, lying where it does, with its room. */
function copiedRow<T>(values: T[]): T[] {
	const copy = moved(values, values.slice());
	viewRow(copy, values, 0);
	return copy;
}

export function handedDeque<T, H>(deque: VecDeque<T>, made: (value: T) => H): VecDeque<H>;
export function handedDeque<T>(deque: VecDeque<T>, made: (value: T) => T): VecDeque<T> {
	return givenDeque(Object.assign(handedCopy(deque), { ring: copiedRow(deque.ring) }), made);
}

export function handedHeap<T, H>(heap: BinaryHeap<T>, made: (value: T) => H): BinaryHeap<H>;
export function handedHeap<T>(heap: BinaryHeap<T>, made: (value: T) => T): BinaryHeap<T> {
	return givenHeap(Object.assign(handedCopy(heap), { values: copiedRow(heap.values) }), made);
}

export function handedList<T, H>(list: LinkedList<T>, made: (value: T) => H): LinkedList<H>;
export function handedList<T>(list: LinkedList<T>, made: (value: T) => T): LinkedList<T> {
	const copy = handedCopy(list);
	copy.head = null;
	let previous: ListNode<T> | null = null;
	for (let node = list.head; node !== null; node = node.next) {
		const each: ListNode<T> = viewing(new ListNode(node.element, previous, null), node);
		if (previous === null) copy.head = each;
		else previous.next = each;
		previous = each;
	}
	copy.tail = previous;
	return givenList(copy, made);
}

/**
 * A copy of `node` and of the nodes below it, each lying where the one it copies does, and noted in
 * `nodes` by the one it copies.
 */
function copiedNode<K, V>(node: Node<K, V>, parent: Node<K, V> | null, nodes: Map<Node<K, V>, Node<K, V>>): Node<K, V> {
	const copy = handedCopy(node);
	nodes.set(node, copy);
	copy.keys = copiedRow(node.keys);
	copy.values = copiedRow(node.values);
	copy.parent = parent;
	copy.edges = node.edges === null ? null : node.edges.map((edge) => copiedNode(edge, copy, nodes));
	return copy;
}

/** A copy of `map`, of nodes of its own, each noted in `nodes` by the one it copies. */
export function copiedTree<K, V>(map: BTreeMap<K, V>, nodes: Map<Node<K, V>, Node<K, V>> = new Map()): BTreeMap<K, V> {
	const copy = handedCopy(map);
	copy.root = map.root === null ? null : copiedNode(map.root, null, nodes);
	return copy;
}

export function handedBTreeMap<K, V, L, W>(map: BTreeMap<K, V>, madeKey: (key: K) => L, madeValue: (value: V) => W): BTreeMap<L, W>;
export function handedBTreeMap<K, V>(map: BTreeMap<K, V>, madeKey: (key: K) => K, madeValue: (value: V) => V): BTreeMap<K, V> {
	return givenBTreeMap(copiedTree(map), madeKey, madeValue);
}

export function handedBTreeSet<T, H>(set: BTreeSet<T>, made: (value: T) => H): BTreeSet<H>;
export function handedBTreeSet<T>(set: BTreeSet<T>, made: (value: T) => T): BTreeSet<T> {
	return givenBTreeSet(Object.assign(handedCopy(set), { map: copiedTree(set.map) }), made);
}
