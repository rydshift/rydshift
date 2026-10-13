import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";
import type { Ordering } from "../cmp/index.ts";
import { debugTuple as debugTupleFormatter, fieldDebugTuple, finishDebugTuple } from "../fmt/fmt.ts";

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

function cloneTuple<T extends TupleValue>(value: T, records: readonly Clone<unknown>[]): T;
function cloneTuple(value: TupleValue, records: readonly Clone<unknown>[]): TupleValue {
	return value.map((entry, index) => records[index]?.clone(entry) ?? entry);
}

function defaultTuple<T extends TupleValue>(records: { [K in keyof T]: Default<T[K]> }): T;
function defaultTuple(records: readonly Default<unknown>[]): unknown[] {
	return records.map((record) => record.default());
}

export function copy<T extends TupleValue>(value: T): [...T] { return [...value]; }

export function PartialEq<T extends TupleValue>(records: readonly PartialEq<unknown>[]): PartialEq<T> { return { eq: (left, right) => records.every((record, index) => record.eq(left[index], right[index])) }; }

export function PartialOrd<T extends TupleValue>(records: readonly PartialOrd<unknown>[]): PartialOrd<T> { return { partialCmp: (left, right) => { for (let index = 0; index < records.length; index += 1) { const record = records[index]; if (record === undefined) continue; const result = record.partialCmp(left[index], right[index]); if (result === null || result !== "Equal") return result; } return "Equal"; } }; }

export function Ord<T extends TupleValue>(records: readonly Ord<unknown>[]): Ord<T> { return { cmp: (left, right) => compareTuple(left, right, records) }; }

export function Hash<T extends TupleValue>(records: readonly Hash<unknown>[]): Hash<T> { return { hash: (value, state: Hasher) => { for (let index = 0; index < records.length; index += 1) records[index]?.hash(value[index], state); return undefined; } }; }

export function Clone<T extends TupleValue>(records: readonly Clone<unknown>[]): Clone<T> { return { clone: (value) => cloneTuple(value, records) }; }

export function Default<T extends TupleValue>(records: { [K in keyof T]: Default<T[K]> }): Default<T> { return { default: () => defaultTuple(records) }; }

export function Debug<T extends TupleValue>(records: readonly Debug<unknown>[]): Debug<T> { return { fmt: (value, formatter: Formatter) => { const builder = debugTupleFormatter(formatter, ""); for (let index = 0; index < records.length; index += 1) { const record = records[index]; if (record !== undefined) fieldDebugTuple(builder, value[index], record); } finishDebugTuple(builder); } }; }
