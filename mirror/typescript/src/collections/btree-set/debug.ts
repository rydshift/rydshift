// The `Debug` of a B-tree set's lazy operations, as Rust's writes each: the strategy it picked,
// what it still holds of each set, and what it peeked at.
import {
	debugStruct,
	debugTuple,
	fieldDebugStruct,
	fieldDebugTuple,
	finishDebugStruct,
	finishDebugTuple,
} from "../../fmt/builders.ts";
import type { FmtResult, Formatter } from "../../fmt/fmt.ts";
import { sliceIter } from "../../iter/debug.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import type { Debug } from "../../lang/traits.ts";
import type { Option } from "../../option/option.ts";
import { Debug as DebugOption, some } from "../../option/option.ts";
import { DebugBTreeSet } from "./btree-set.ts";
import type { Difference, Intersection, Merge, SymmetricDifference, Union } from "./operations.ts";

/** `Name(inner)`: an operation writes the strategy it picked as its one field. */
function wrapped<T>(name: string, inner: Debug<T>["fmt"]): Debug<T> {
	return {
		fmt: (value, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, name), value, { fmt: inner })),
	};
}

/** `Name { first: .., second: .. }`, each field written by its record. */
function twoFields<A, B>(
	formatter: Formatter,
	name: string,
	first: [string, A, Debug<A>],
	second: [string, B, Debug<B>],
): FmtResult {
	const builder = fieldDebugStruct(debugStruct(formatter, name), first[0], first[1], first[2]);
	return finishDebugStruct(fieldDebugStruct(builder, second[0], second[1], second[2]));
}

/** `Peekable { iter, peeked }` of a set's elements, where `peeked` is none until it peeks. */
function peekable<T>(item: Debug<T>, peeked: Option<T> | undefined): Debug<ArrayIter<T>> {
	const looked: Option<Option<T>> = peeked === undefined ? null : some(peeked);
	return {
		fmt: (iterator, formatter) =>
			twoFields(formatter, "Peekable", ["iter", iterator, sliceIter(item)], ["peeked", looked, DebugOption(DebugOption(item))]),
	};
}

export function difference<T>(item: Debug<T>): Debug<Difference<T>> {
	return wrapped("Difference", (operation: Difference<T>, formatter) => {
		const elements = sliceIter(item);
		switch (operation.kind) {
			case "stitch":
				return twoFields(
					formatter,
					"Stitch",
					["self_iter", operation.own, elements],
					["other_iter", operation.others, peekable(item, operation.peeked)],
				);
			// Rust's names the set it searches `other_iter` too.
			case "search":
				return twoFields(formatter, "Search", ["self_iter", operation.own, elements], ["other_iter", operation.other, DebugBTreeSet(item)]);
			case "iterate":
				return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Iterate"), operation.own, elements));
		}
	});
}

export function intersection<T>(item: Debug<T>): Debug<Intersection<T>> {
	return wrapped("Intersection", (operation: Intersection<T>, formatter) => {
		const elements = sliceIter(item);
		switch (operation.kind) {
			case "stitch":
				return twoFields(formatter, "Stitch", ["a", operation.small, elements], ["b", operation.others, elements]);
			case "search":
				return twoFields(formatter, "Search", ["small_iter", operation.small, elements], ["large_set", operation.large, DebugBTreeSet(item)]);
			case "answer":
				return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Answer"), operation.answer, DebugOption(item)));
		}
	});
}

/** `MergeIterInner(a, b, peeked)`, where `peeked` is the item held back and which side it is of. */
function merged<T>(item: Debug<T>): Debug<Merge<T>> {
	const side: Debug<{ side: "a" | "b"; value: T }> = {
		fmt: (held, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, held.side === "a" ? "A" : "B"), held.value, item)),
	};
	return {
		fmt: (merge, formatter) => {
			const elements = sliceIter(item);
			const tuple = fieldDebugTuple(fieldDebugTuple(debugTuple(formatter, "MergeIterInner"), merge.first, elements), merge.second, elements);
			const peeked = merge.peeked === null ? null : some(merge.peeked);
			return finishDebugTuple(fieldDebugTuple(tuple, peeked, DebugOption(side)));
		},
	};
}

export function union<T>(item: Debug<T>): Debug<Union<T>> {
	return wrapped("Union", (operation: Union<T>, formatter) => merged(item).fmt(operation.merge, formatter));
}

export function symmetricDifference<T>(item: Debug<T>): Debug<SymmetricDifference<T>> {
	return wrapped("SymmetricDifference", (operation: SymmetricDifference<T>, formatter) => merged(item).fmt(operation.merge, formatter));
}
