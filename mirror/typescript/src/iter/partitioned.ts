// The unstable consumers of whether and how an iterator's items are partitioned, and
// `ExactSizeIterator::is_empty`, each as Rust's default writes it over the methods an impl may
// write its own of.
import { stdAt } from "../lang/std-site.ts";
import {
	ITERATOR_IS_EMPTY_LEN,
	ITERATOR_IS_PARTITIONED_ALL,
	ITERATOR_IS_PARTITIONED_ANY,
	ITERATOR_PARTITION_IN_PLACE_FIND,
	ITERATOR_PARTITION_IN_PLACE_RFIND,
} from "../lang/std-locations.ts";
import { withCleanup } from "../lang/panic.ts";
import type { Ref } from "../lang/ref.ts";
import { swap } from "../mem/mem.ts";
import { unwrapSome } from "../option/option.ts";
import { all, any, find, rfind } from "./consumers.ts";
import { type Iter, isPresent } from "./iter.ts";

/** `is_partitioned`: every item the predicate holds of before every one it does not. */
export function isPartitioned<T>(self: Iter<T>, predicate: (value: T) => boolean): boolean {
	// It takes the iterator, which it drops once it answers, and as it panics.
	return withCleanup(
		() => all(self, predicate, stdAt(ITERATOR_IS_PARTITIONED_ALL)) || !any(self, predicate, stdAt(ITERATOR_IS_PARTITIONED_ANY)),
		() => self.drop(),
	);
}

/**
 * `partition_in_place`: each first item the predicate does not hold of swapped with the last one
 * it does, and how many it holds of. The predicate is lent what each item points at.
 */
export function partitionInPlace<T>(self: Iter<Ref<T>>, predicate: (value: T) => boolean): number {
	return withCleanup(() => swapped(self, predicate), () => self.drop());
}

/** What `partition_in_place` does before it drops the iterator it takes. */
function swapped<T>(self: Iter<Ref<T>>, predicate: (value: T) => boolean): number {
	let held = 0;
	while (true) {
		const head = find(self, (value) => {
			const holds = predicate(value.v);
			if (holds) held += 1;
			return !holds;
		}, undefined, stdAt(ITERATOR_PARTITION_IN_PLACE_FIND));
		if (!isPresent(head)) return held;
		const tail = rfind(self, (value) => predicate(value.v), undefined, stdAt(ITERATOR_PARTITION_IN_PLACE_RFIND));
		if (!isPresent(tail)) return held;
		swap(unwrapSome(head), unwrapSome(tail));
		held += 1;
	}
}

/** `ExactSizeIterator::is_empty`: whether its length is nought. */
export function isEmpty<T>(self: Iter<T>): boolean {
	return self.len(stdAt(ITERATOR_IS_EMPTY_LEN)) === 0;
}
