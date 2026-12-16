// `collections::LinkedList<T>`: nodes that each hold an element and the nodes on either side, so
// its ends are reached at once, a list is appended in place, and one is split by walking from the
// nearer end, as Rust's is. It drops its elements front to back, and where a drop panics goes on
// with the rest, as Rust's guard does.

import { LITERAL, panic } from "../../lang/panic.ts";
import { ref, type Ref } from "../../lang/ref.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	LINKED_LIST_CONTAINS_ELEMENT,
	LINKED_LIST_EXTEND_FOR_EACH,
	LINKED_LIST_REMOVE,
	LINKED_LIST_SPLIT_OFF,
} from "../../lang/std-locations.ts";
import { consumeForEach } from "../../iter/consume.ts";
import type { PartialEq } from "../../lang/traits.ts";
import type { Option } from "../../option/option.ts";
import { some } from "../../option/option.ts";
import { dropEach } from "../../vec/element.ts";

export class ListNode<T> {
	constructor(
		public element: T,
		public prev: ListNode<T> | null,
		public next: ListNode<T> | null,
	) {}
}

export class LinkedList<T> implements Iterable<T> {
	head: ListNode<T> | null = null;
	tail: ListNode<T> | null = null;
	len = 0;

	*[Symbol.iterator](): Iterator<T> {
		for (let node = this.head; node !== null; node = node.next) yield node.element;
	}
}

export function newLinkedList<T>(): LinkedList<T> {
	return new LinkedList<T>();
}

export function len<T>(list: LinkedList<T>): number {
	return list.len;
}

export function isEmpty<T>(list: LinkedList<T>): boolean {
	return list.head === null;
}

/** Each element, front to back. */
export function elements<T>(list: LinkedList<T>): T[] {
	return Array.from(list);
}

export function place<T>(node: ListNode<T>): Ref<T> {
	return ref(() => node.element, (value: T) => {
		node.element = value;
	});
}

export function front<T>(list: LinkedList<T>): Option<T> {
	return list.head === null ? null : some(list.head.element);
}

export function back<T>(list: LinkedList<T>): Option<T> {
	return list.tail === null ? null : some(list.tail.element);
}

/** `front_mut` and `back_mut`: the place of an end's element. */
export function frontMut<T>(list: LinkedList<T>): Option<Ref<T>> {
	return list.head === null ? null : some(place(list.head));
}

export function backMut<T>(list: LinkedList<T>): Option<Ref<T>> {
	return list.tail === null ? null : some(place(list.tail));
}

export function pushFront<T>(list: LinkedList<T>, value: T): undefined {
	const node = new ListNode(value, null, list.head);
	if (list.head === null) list.tail = node;
	else list.head.prev = node;
	list.head = node;
	list.len += 1;
	return undefined;
}

export function pushBack<T>(list: LinkedList<T>, value: T): undefined {
	const node = new ListNode(value, list.tail, null);
	if (list.tail === null) list.head = node;
	else list.tail.next = node;
	list.tail = node;
	list.len += 1;
	return undefined;
}

export function popFront<T>(list: LinkedList<T>): Option<T> {
	const node = list.head;
	if (node === null) return null;
	list.head = node.next;
	if (list.head === null) list.tail = null;
	else list.head.prev = null;
	list.len -= 1;
	return some(node.element);
}

/** The back node, unlinked. */
export function popBackNode<T>(list: LinkedList<T>): ListNode<T> | null {
	const node = list.tail;
	if (node === null) return null;
	list.tail = node.prev;
	if (list.tail === null) list.head = null;
	else list.tail.next = null;
	list.len -= 1;
	return node;
}

export function popBack<T>(list: LinkedList<T>): Option<T> {
	const node = popBackNode(list);
	return node === null ? null : some(node.element);
}

/** The list emptied, what it held handed back as a list of its own. */
function taken<T>(list: LinkedList<T>): LinkedList<T> {
	const whole = new LinkedList<T>();
	whole.head = list.head;
	whole.tail = list.tail;
	whole.len = list.len;
	list.head = null;
	list.tail = null;
	list.len = 0;
	return whole;
}

/** The drop of a list: its elements front to back, the rest dropped where one panics. */
export function dropLinkedList<T>(list: LinkedList<T>, dropElement?: (value: T) => void): undefined {
	const whole = taken(list);
	if (dropElement !== undefined) dropEach(whole, dropElement);
	return undefined;
}

/** `clear`: what it held dropped as a list of its own is. */
export function clear<T>(list: LinkedList<T>, dropElement?: (value: T) => void): undefined {
	return dropLinkedList(list, dropElement);
}

/** `contains`: `iter().any(|e| e == x)`, front to back. */
export function contains<T>(list: LinkedList<T>, value: T, eq: PartialEq<T>): boolean {
	for (const element of list) {
		if (eq.eq(element, value, stdAt(LINKED_LIST_CONTAINS_ELEMENT))) return true;
	}
	return false;
}

/** `append`: `other`'s nodes moved behind this list's, `other` left empty. */
export function append<T>(list: LinkedList<T>, other: LinkedList<T>): undefined {
	if (list.tail === null) {
		const moved = taken(other);
		list.head = moved.head;
		list.tail = moved.tail;
		list.len = moved.len;
		return undefined;
	}
	const moved = taken(other);
	if (moved.head === null) return undefined;
	list.tail.next = moved.head;
	moved.head.prev = list.tail;
	list.tail = moved.tail;
	list.len += moved.len;
	return undefined;
}

/** The node at `index`, walked to from the nearer end. */
function nodeAt<T>(list: LinkedList<T>, index: number): ListNode<T> | null {
	if (index <= list.len - 1 - index) {
		let node = list.head;
		for (let step = 0; step < index && node !== null; step += 1) node = node.next;
		return node;
	}
	let node = list.tail;
	for (let step = list.len - 1; step > index && node !== null; step -= 1) node = node.prev;
	return node;
}

/** `split_off`: the elements from `at` on as a list of their own, walking to the node before
 * them from the nearer end. */
export function splitOff<T>(list: LinkedList<T>, at: number): LinkedList<T> {
	if (at > list.len) {
		panic("Cannot split off at a nonexistent index", LITERAL, "report", stdAt(LINKED_LIST_SPLIT_OFF));
	}
	if (at === 0) return taken(list);
	const before = nodeAt(list, at - 1);
	const second = new LinkedList<T>();
	if (before === null || before.next === null) return second;
	second.head = before.next;
	second.head.prev = null;
	second.tail = list.tail;
	second.len = list.len - at;
	before.next = null;
	list.tail = before;
	list.len = at;
	return second;
}

/** `remove` (unstable `linked_list_remove`): the element at `at`, unlinked. */
export function remove<T>(list: LinkedList<T>, at: number): T {
	if (at >= list.len) {
		panic("Cannot remove at an index outside of the list bounds", LITERAL, "report", stdAt(LINKED_LIST_REMOVE));
	}
	const node = nodeAt(list, at);
	if (node === null) throw new RangeError("a list's node within its length is missing");
	if (node.prev === null) list.head = node.next;
	else node.prev.next = node.next;
	if (node.next === null) list.tail = node.prev;
	else node.next.prev = node.prev;
	list.len -= 1;
	return node.element;
}

/** `retain_mut` (unstable `linked_list_retain`): each element the predicate rejects unlinked and
 * dropped as it is met, front to back. */
export function retainMut<T>(list: LinkedList<T>, keep: (value: Ref<T>) => boolean, dropElement?: (value: T) => void): undefined {
	let node = list.head;
	while (node !== null) {
		const next = node.next;
		if (!keep(place(node))) {
			if (node.prev === null) list.head = next;
			else node.prev.next = next;
			if (next === null) list.tail = node.prev;
			else next.prev = node.prev;
			list.len -= 1;
			dropElement?.(node.element);
		}
		node = next;
	}
	return undefined;
}

/** `retain`: `retain_mut` of the element itself. */
export function retain<T>(list: LinkedList<T>, keep: (value: T) => boolean, dropElement?: (value: T) => void): undefined {
	return retainMut(list, (value) => keep(value.v), dropElement);
}

/** `extend`: each value pushed at the back by a `for_each`; a list given whole is appended. */
export function extend<T>(list: LinkedList<T>, values: Iterable<T>): undefined {
	if (values instanceof LinkedList) return append(list, values);
	return consumeForEach(values, (value) => pushBack(list, value), LINKED_LIST_EXTEND_FOR_EACH);
}

/** `FromIterator` and `From` of an array: an empty list extended. */
export function from<T>(values: Iterable<T>): LinkedList<T> {
	const list = new LinkedList<T>();
	extend(list, values);
	return list;
}

/** The places of the elements, front to back, which `iter_mut` lends. */
export function places<T>(list: LinkedList<T>): Ref<T>[] {
	const lent: Ref<T>[] = [];
	for (let node = list.head; node !== null; node = node.next) lent.push(place(node));
	return lent;
}
