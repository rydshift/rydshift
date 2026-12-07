import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { greaterOrEqual, greaterThan, lessOrEqual, lessThan, notEqual } from "../cmp/cmp.ts";
import { debugTuple as debugTupleFormatter, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { dropEach } from "../vec/element.ts";
import { unwinding } from "./panic.ts";
import { stdAt } from "./std-site.ts";
import {
	PARTIAL_ORD_CHAINING_GREATER_PARTIAL_CMP,
	PARTIAL_ORD_CHAINING_LESS_PARTIAL_CMP,
	TUPLE_CLONE_FIELD,
	TUPLE_EQ_FIELD,
	TUPLE_GE_LAST_FIELD,
	TUPLE_GT_LAST_FIELD,
	TUPLE_LE_LAST_FIELD,
	TUPLE_LT_LAST_FIELD,
	TUPLE_PARTIAL_CMP_FIELD,
} from "./std-locations.ts";
import type { Location } from "./location.ts";

type TupleValue = unknown[];

function compareTuple(left: TupleValue, right: TupleValue, records: readonly Ord<unknown>[]): Ordering {
	for (let index = 0; index < records.length; index += 1) {
		const record = records[index];
		if (record === undefined) continue;
		const result = record.cmp(left[index], right[index]);
		if (result !== "Equal") return result;
	}
	return "Equal";
}

type PartDrops = readonly (((value: unknown) => void) | undefined)[];

/** What drops each part of a tuple, where it has anything to drop. */
export type TupleDrops<T extends TupleValue> = { readonly [K in keyof T]: ((value: T[K]) => void) | undefined };

/**
 * Each part cloned in order. When one panics, the parts already cloned are dropped, the last
 * first, as the operands of a tuple expression are.
 */
function cloneTuple<T extends TupleValue>(value: T, records: readonly Clone<unknown>[], drops: TupleDrops<T> | undefined, site: Location): T;
function cloneTuple(value: TupleValue, records: readonly Clone<unknown>[], drops: PartDrops | undefined, site: Location): TupleValue {
	const made: unknown[] = [];
	try {
		value.forEach((entry, index) => {
			const record = records[index];
			made.push(record === undefined ? entry : record.clone(entry, site));
		});
	} catch (error) {
		unwinding(error, () => {
			const parts = made.map((part, index): [unknown, number] => [part, index]).reverse();
			dropEach(parts, ([part, index]) => drops?.[index]?.(part));
		});
		throw error;
	}
	return made;
}

function defaultTuple<T extends TupleValue>(records: { [K in keyof T]: Default<T[K]> }): T;
function defaultTuple(records: readonly Default<unknown>[]): unknown[] {
	return records.map((record) => record.default());
}

export function copy<T extends TupleValue>(value: T): [...T] { return [...value]; }

/** `==` is every field's `==`, and `!=` any field's `!=`, each in order until one decides. */
export function PartialEq<T extends TupleValue>(records: readonly PartialEq<unknown>[]): PartialEq<T> {
	return {
		eq: (left, right) => records.every((record, index) => record.eq(left[index], right[index], stdAt(TUPLE_EQ_FIELD))),
		ne: (left, right) => records.some((record, index) => notEqual(record, left[index], right[index])),
	};
}

/**
 * Lexical, as Rust's tuples are: `partial_cmp` field by field; `<` and the others chain the
 * `partial_cmp` of every field but the last until one is not equal, and ask the last by its own
 * `<`, so a last field's own `lt` is the tuple's.
 */
export function PartialOrd<T extends TupleValue>(records: readonly PartialOrd<unknown>[]): PartialOrd<T> {
	const lexical = (relation: (record: PartialOrd<unknown>, left: unknown, right: unknown) => boolean, decided: (ordering: Ordering) => boolean, chainingAt: Location) =>
		(left: T, right: T): boolean => {
			const last = records.length - 1;
			for (let index = 0; index < last; index += 1) {
				const record = records[index];
				if (record === undefined) continue;
				const ordering = record.partialCmp(
					left[index],
					right[index],
					chainingAt,
				);
				if (ordering !== "Equal") return ordering !== null && decided(ordering);
			}
			const record = records[last];
			if (record === undefined) throw new Error("a tuple compared without the record of its last field");
			return relation(record, left[last], right[last]);
		};
	return {
		partialCmp: (left, right) => {
			for (let index = 0; index < records.length; index += 1) {
				const record = records[index];
				if (record === undefined) continue;
				const result = record.partialCmp(left[index], right[index], stdAt(TUPLE_PARTIAL_CMP_FIELD));
				if (result === null || result !== "Equal") return result;
			}
			return "Equal";
		},
		lt: lexical((record, left, right) => lessThan(record, left, right, stdAt(TUPLE_LT_LAST_FIELD)), (ordering) => ordering === "Less", stdAt(PARTIAL_ORD_CHAINING_LESS_PARTIAL_CMP)),
		le: lexical((record, left, right) => lessOrEqual(record, left, right, stdAt(TUPLE_LE_LAST_FIELD)), (ordering) => ordering === "Less", stdAt(PARTIAL_ORD_CHAINING_LESS_PARTIAL_CMP)),
		gt: lexical((record, left, right) => greaterThan(record, left, right, stdAt(TUPLE_GT_LAST_FIELD)), (ordering) => ordering === "Greater", stdAt(PARTIAL_ORD_CHAINING_GREATER_PARTIAL_CMP)),
		ge: lexical((record, left, right) => greaterOrEqual(record, left, right, stdAt(TUPLE_GE_LAST_FIELD)), (ordering) => ordering === "Greater", stdAt(PARTIAL_ORD_CHAINING_GREATER_PARTIAL_CMP)),
	};
}

export function Ord<T extends TupleValue>(records: readonly Ord<unknown>[]): Ord<T> { return { cmp: (left, right) => compareTuple(left, right, records) }; }

export function Hash<T extends TupleValue>(records: readonly Hash<unknown>[]): Hash<T> { return { hash: (value, state: Hasher) => { for (let index = 0; index < records.length; index += 1) records[index]?.hash(value[index], state); return undefined; } }; }

export function Clone<T extends TupleValue>(records: readonly Clone<unknown>[], drops?: TupleDrops<T>, site: Location = stdAt(TUPLE_CLONE_FIELD)): Clone<T> { return { clone: (value) => cloneTuple(value, records, drops, site) }; }

export function Default<T extends TupleValue>(records: { [K in keyof T]: Default<T[K]> }): Default<T> { return { default: () => defaultTuple(records) }; }

export function Debug<T extends TupleValue>(records: readonly Debug<unknown>[]): Debug<T> { return { fmt: (value, formatter: Formatter) => { const builder = debugTupleFormatter(formatter, ""); for (let index = 0; index < records.length; index += 1) { const record = records[index]; if (record !== undefined) fieldDebugTuple(builder, value[index], record); } finishDebugTuple(builder); } }; }
