// The records of a list and its iterators: its comparisons and hash of its elements front to back,
// as Rust's `iter().eq`, `iter().partial_cmp` and `iter().cmp` compare and its length prefix and
// elements hash; its `Clone` by `extend` of a cloned iterator and its `clone_from` that clones
// into the nodes it has; `Debug` of it and of `Iter`, `IterMut` and `IntoIter`; its `Default`.

import type { Ordering } from "../../cmp/cmp.ts";
import { debugList, debugTuple, entriesDebugList, fieldDebugTuple, finishDebugList, finishDebugTuple } from "../../fmt/builders.ts";
import type { FmtResult, Formatter } from "../../fmt/fmt.ts";
import { writeLengthPrefix } from "../../hash/hash.ts";
import { listOf, remaining } from "../../iter/debug.ts";
import { ArrayIter } from "../../iter/iter.ts";
import { unwinding } from "../../lang/panic.ts";
import { deref, ref, type Ref } from "../../lang/ref.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	CLONE_FROM_CLONE,
	CLONED_ITERATOR_ELEMENT,
	ITERATOR_EQ_ITEM,
	ITERATOR_PARTIAL_CMP_ITEM,
	LINKED_LIST_CLONE_FROM_ELEMENT,
} from "../../lang/std-locations.ts";
import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "../../lang/traits.ts";
import { Debug as DebugUsize } from "../../num/integer/namespaces/usize.ts";
import { dropLinkedList, elements, LinkedList, newLinkedList, places, popBackNode, pushBack } from "./linked-list.ts";

/** Rust's name of a list's iterator. */
export type Lent = "Iter" | "IterMut" | "IntoIter";

export class ListIter<T> extends ArrayIter<T> {
	constructor(values: readonly T[], readonly lent: Lent, dropValue?: (value: T) => void) {
		super(values, dropValue);
	}

	override remade(values: readonly T[]): ArrayIter<T> {
		return new ListIter(values, this.lent, this.dropValue);
	}

	override mapped<U>(each: (value: T) => U): ArrayIter<U> {
		return new ListIter(this.asSlice().map(each), this.lent);
	}

	/** `Iter(list, len)` and `IterMut(list, len)`: what is left as a list, then how much;
	 * `IntoIter(list)`. */
	debug(item: Debug<T>, formatter: Formatter): FmtResult {
		const left = remaining(this);
		const tuple = fieldDebugTuple(debugTuple(formatter, this.lent), left, listOf(item));
		return finishDebugTuple(this.lent === "IntoIter" ? tuple : fieldDebugTuple(tuple, left.length, DebugUsize));
	}
}

export function iter<T>(list: LinkedList<T>): ListIter<T> {
	return new ListIter(elements(list), "Iter");
}

/** `iter_mut`: the places of the elements. */
export function iterMut<T>(list: LinkedList<T>): ListIter<Ref<T>> {
	return new ListIter(places(list), "IterMut");
}

/** `iter_mut` of a list of objects, which are changed where they are. */
export function iterMutValue<T>(list: LinkedList<T>): ListIter<T> {
	return new ListIter(elements(list), "IterMut");
}

/** `into_iter`: the elements given up, the list left empty; what is left is dropped with it. */
export function intoIter<T>(list: LinkedList<T>, dropValue?: (value: T) => void): ListIter<T> {
	const values = elements(list);
	list.head = null;
	list.tail = null;
	list.len = 0;
	return new ListIter(values, "IntoIter", dropValue);
}

/** `Debug` of a list's `Iter`, `IterMut` and `IntoIter`. */
export function debugListIter<T>(item: Debug<T>): Debug<ArrayIter<T>> {
	return {
		fmt: (iterator, formatter) => {
			if (iterator instanceof ListIter) return iterator.debug(item, formatter);
			throw new Error("rydshift: the `Debug` of a list's iterator that no list made");
		},
	};
}

/** `Debug` of a list's `IterMut`, whose items are its elements' places or the objects they are. */
export function debugListIterMut<T>(item: Debug<T>): Debug<ArrayIter<Ref<T>> | ArrayIter<T>> {
	const element = { fmt: (value: T | Ref<T>, formatter: Formatter) => item.fmt(deref(value), formatter) };
	return {
		fmt: (iterator, formatter) => {
			if (iterator instanceof ListIter) return iterator.debug(element, formatter);
			throw new Error("rydshift: the `Debug` of a list's iterator that no list made");
		},
	};
}

export function DebugLinkedList<T>(shown: Debug<T>): Debug<LinkedList<T>> {
	return { fmt: (list, formatter) => finishDebugList(entriesDebugList(debugList(formatter), list, shown)) };
}

/** As long, and each element equal to the one opposite, as `iter().eq` compares them. */
export function PartialEqLinkedList<T>(compared: PartialEq<T>): PartialEq<LinkedList<T>> {
	return {
		eq: (left, right) => {
			if (left.len !== right.len) return false;
			let other = right.head;
			for (let node = left.head; node !== null && other !== null; node = node.next, other = other.next) {
				if (!compared.eq(node.element, other.element, stdAt(ITERATOR_EQ_ITEM))) return false;
			}
			return true;
		},
	};
}

/** The first pair that is not equal decides, then the shorter list is less, as `iter().partial_cmp`. */
export function PartialOrdLinkedList<T>(compared: PartialOrd<T>): PartialOrd<LinkedList<T>> {
	return {
		partialCmp: (left, right) => {
			let other = right.head;
			for (let node = left.head; node !== null; node = node.next, other = other.next) {
				if (other === null) return "Greater";
				const order = compared.partialCmp(node.element, other.element, stdAt(ITERATOR_PARTIAL_CMP_ITEM));
				if (order !== "Equal") return order;
			}
			return other === null ? "Equal" : "Less";
		},
	};
}

/** As `iter().cmp`: the first pair that is not equal decides, then the shorter list is less. */
export function OrdLinkedList<T>(compared: Ord<T>): Ord<LinkedList<T>> {
	return {
		cmp: (left, right): Ordering => {
			let other = right.head;
			for (let node = left.head; node !== null; node = node.next, other = other.next) {
				if (other === null) return "Greater";
				const order = compared.cmp(node.element, other.element);
				if (order !== "Equal") return order;
			}
			return other === null ? "Equal" : "Less";
		},
	};
}

/** Its length as a length prefix, then each element. */
export function HashLinkedList<T>(hashed: Hash<T>): Hash<LinkedList<T>> {
	return {
		hash: (list, state) => {
			writeLengthPrefix(state, list.len);
			for (const element of list) hashed.hash(element, state);
			return undefined;
		},
	};
}

/** `clone`: a new list extended by each element's clone; a clone that panics drops the clones
 * made before it, front to back. `clone_from`: each element of the list cloned from the one
 * opposite in place, the list cut back from its end to the source's length, then extended. */
export function CloneLinkedList<T>(cloned: Clone<T>, dropElement?: (value: T) => void): Clone<LinkedList<T>> {
	const each = (value: T) => cloned.clone(value, stdAt(CLONED_ITERATOR_ELEMENT));
	const extended = (list: LinkedList<T>, values: Iterable<T>) => {
		try {
			for (const value of values) pushBack(list, each(value));
		} catch (error) {
			unwinding(error, () => dropLinkedList(list, dropElement));
			throw error;
		}
	};
	return {
		clone: (source) => {
			const list = newLinkedList<T>();
			extended(list, source);
			return list;
		},
		cloneFrom: (target: LinkedList<T> | Ref<LinkedList<T>>, source: LinkedList<T>) => {
			const list = target instanceof LinkedList ? target : target.v;
			let from = source.head;
			for (let node = list.head; node !== null && from !== null; node = node.next, from = from.next) {
				const opposite = node;
				const value = from.element;
				if (cloned.cloneFrom !== undefined) {
					cloned.cloneFrom(ref(() => opposite.element, (written: T) => {
						opposite.element = written;
					}), value, stdAt(LINKED_LIST_CLONE_FROM_ELEMENT));
				} else {
					const old = opposite.element;
					opposite.element = cloned.clone(value, stdAt(CLONE_FROM_CLONE));
					dropElement?.(old);
				}
			}
			while (list.len > source.len) {
				const popped = popBackNode(list);
				if (popped !== null) dropElement?.(popped.element);
			}
			const rest: T[] = [];
			for (; from !== null; from = from.next) rest.push(from.element);
			for (const value of rest) pushBack(list, each(value));
			return undefined;
		},
	};
}

export function DefaultLinkedList<T>(): Default<LinkedList<T>> {
	return { default: () => newLinkedList<T>() };
}
