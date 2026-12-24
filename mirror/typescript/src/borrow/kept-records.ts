import { type Ref, ref } from "../lang/ref.ts";
import type { Clone, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Location } from "../lang/location.ts";
import { placed } from "../mem/clone-from.ts";
import { replaceThrough } from "../mem/mem.ts";
import { type Cow, plainGiven } from "./cow.ts";

/**
 * The records of the standard library's impls for a `Cow`, as generic code takes them beside an
 * impl of the program's for every `Cow` that keeps where what its `Cow` borrows lies: each reads
 * the `Cow` of the value a `Ref` it is handed was placed as.
 */

/** `Debug`, `Display` or another formatting trait. */
export function keptFmt<B, O>(
	record: { fmt(value: Cow<B, O>, formatter: Formatter): unknown },
): { fmt(value: Cow<B | Ref<B>, O>, formatter: Formatter): unknown } {
	return { fmt: (value, formatter) => record.fmt(plainGiven(value), formatter) };
}

export function keptPartialEq<B, O>(record: PartialEq<Cow<B, O>>): PartialEq<Cow<B | Ref<B>, O>> {
	const { ne, assertReceiverIsTotalEq } = record;
	return {
		isEq: record.isEq,
		eq: (left, right, at?: Location) => record.eq(plainGiven(left), plainGiven(right), at),
		...(ne === undefined ? {} : {
			ne: (left: Cow<B | Ref<B>, O>, right: Cow<B | Ref<B>, O>, at?: Location) =>
				ne.call(record, plainGiven(left), plainGiven(right), at),
		}),
		...(assertReceiverIsTotalEq === undefined ? {} : {
			assertReceiverIsTotalEq: (value: Cow<B | Ref<B>, O>) =>
				assertReceiverIsTotalEq.call(record, plainGiven(value)),
		}),
	};
}

/** `PartialOrd`, whose `lt`, `le`, `gt` and `ge` follow `partial_cmp`, as a `Cow`'s do. */
export function keptPartialOrd<B, O>(record: PartialOrd<Cow<B, O>>): PartialOrd<Cow<B | Ref<B>, O>> {
	return {
		partialCmp: (left, right, at?: Location) => record.partialCmp(plainGiven(left), plainGiven(right), at),
	};
}

/** `Ord`, whose `max`, `min` and `clamp` are the provided ones, as a `Cow`'s are. */
export function keptOrd<B, O>(record: Ord<Cow<B, O>>): Ord<Cow<B | Ref<B>, O>> {
	return { cmp: (left, right) => record.cmp(plainGiven(left), plainGiven(right)) };
}

export function keptHash<B, O>(record: Hash<Cow<B, O>>): Hash<Cow<B | Ref<B>, O>> {
	return { hash: (value, state: Hasher) => record.hash(plainGiven(value), state) };
}

/**
 * `Clone`: a borrow stays the borrow, the `Ref` of where it lies among them, and an owned value is
 * cloned by the record. Its `clone_from` is the record's, through a place that reads the target as
 * the `Cow` of its value and writes it back, and a borrow it clones from is then written as itself.
 */
export function keptClone<B, O>(record: Clone<Cow<B, O>>): Clone<Cow<B | Ref<B>, O>> {
	const { cloneFrom } = record;
	return {
		clone: (value, at?: Location) => value.tag === "Borrowed" ? { tag: "Borrowed", 0: value[0] } : record.clone(value, at),
		...(cloneFrom === undefined ? {} : {
			cloneFrom: (target: Cow<B | Ref<B>, O> | Ref<Cow<B | Ref<B>, O>>, source: Cow<B | Ref<B>, O>, at?: Location) => {
				const place = ref(
					() => plainGiven(placed(target)),
					(value: Cow<B, O>) => {
						replaceThrough(target, value);
					},
				);
				cloneFrom.call(record, place, plainGiven(source), at);
				if (source.tag === "Borrowed") replaceThrough(target, { tag: "Borrowed", 0: source[0] });
				return undefined;
			},
		}),
	};
}
