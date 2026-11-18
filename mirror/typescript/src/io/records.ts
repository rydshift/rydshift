// The records of the library's readers and writers: a cursor's derives and its `Clone`, a
// `SeekFrom`'s, and the `Debug` of `io::empty`, `io::repeat`, `io::sink`, `Take`, `Chain` and the
// iterators of a reader.
import type { Formatter } from "../fmt/fmt.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { CURSOR_CLONE_FROM_INNER, CURSOR_CLONE_INNER, CURSOR_EQ_INNER } from "../lang/std-locations.ts";
import type { Clone, Debug, Default, PartialEq } from "../lang/traits.ts";
import { DebugBool } from "../bool/bool.ts";
import { I64, U8, U64 } from "../num/integer/index.ts";
import type { RustString } from "../string/rust-string.ts";
import { type Chain, type Take } from "./read/adapters.ts";
import { type Bytes, type Lines, type Split } from "./read/iterators.ts";
import type { SeekFrom } from "./read/defaults.ts";
import { Cursor, Empty, type Repeat, Sink } from "./read/readers.ts";

/** `#[derive(Debug)]`: `Cursor { inner: .., pos: .. }`. */
export function CursorDebug<T>(inner: Debug<T>): Debug<Cursor<T>> {
	return {
		fmt: (cursor, formatter: Formatter) =>
			finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(debugStruct(formatter, "Cursor"), "inner", cursor.inner, inner),
					"pos",
					cursor.pos,
					U64.Debug,
				),
			),
	};
}

/** `Clone`: a cursor of a clone of what it holds, at the same place; `clone_from` clones what it
 * holds from the source's, in place. */
export function CursorClone<T>(inner: Clone<T>): Clone<Cursor<T>> {
	return {
		clone: (cursor) => new Cursor(inner.clone(cursor.inner, stdAt(CURSOR_CLONE_INNER)), cursor.pos),
		cloneFrom: (target: Cursor<T>, source: Cursor<T>) => {
			const at = stdAt(CURSOR_CLONE_FROM_INNER);
			const cloneFrom = inner.cloneFrom;
			if (cloneFrom !== undefined) {
				cloneFrom(ref(() => target.inner, (value: T) => { target.inner = value; }), source.inner, at);
			} else {
				target.inner = inner.clone(source.inner, at);
			}
			target.pos = source.pos;
			return undefined;
		},
	};
}

/** `#[derive(PartialEq)]`: what they hold, then their places. */
export function CursorPartialEq<T>(inner: PartialEq<T>): PartialEq<Cursor<T>> {
	return {
		eq: (left, right) =>
			inner.eq(left.inner, right.inner, stdAt(CURSOR_EQ_INNER)) && left.pos === right.pos,
	};
}

/** `#[derive(Default)]`: a cursor at the start of its type's default. */
export function CursorDefault<T>(inner: Default<T>): Default<Cursor<T>> {
	return { default: () => new Cursor(inner.default(), 0n) };
}

/** `#[derive(Debug)]`: `Start(..)`, `End(..)` or `Current(..)`, its offset held as the program
 * holds a `u64`. */
export const SeekFromDebug: Debug<SeekFrom<number | bigint>> = {
	fmt: (from, formatter: Formatter) => {
		const tuple = debugTuple(formatter, from.tag);
		if (from.tag === "Start") fieldDebugTuple(tuple, BigInt(from[0]), U64.Debug);
		else fieldDebugTuple(tuple, BigInt(from[0]), I64.Debug);
		return finishDebugTuple(tuple);
	},
};

export const SeekFromClone = { clone: <P>(from: SeekFrom<P>): SeekFrom<P> => from };

export const SeekFromPartialEq: PartialEq<SeekFrom<number | bigint>> = {
	eq: (left, right) => left.tag === right.tag && BigInt(left[0]) === BigInt(right[0]),
};

/** `#[derive(Debug)]` of the unit structs `Empty` and `Sink`. */
export const EmptyDebug: Debug<Empty> = { fmt: (_value, formatter) => writeStrFormatter(formatter, "Empty") };
export const SinkDebug: Debug<Sink> = { fmt: (_value, formatter) => writeStrFormatter(formatter, "Sink") };
export const EmptyClone: Clone<Empty> = { clone: (value) => value };
export const SinkClone: Clone<Sink> = { clone: (value) => value };
export const EmptyDefault: Default<Empty> = { default: () => new Empty() };
export const SinkDefault: Default<Sink> = { default: () => new Sink() };

/** `Repeat`'s own `Debug`: `Repeat { .. }`. */
export const RepeatDebug: Debug<Repeat> = {
	fmt: (_value, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "Repeat")),
};

/** `#[derive(Debug)]`: `Take { inner: .., len: .., limit: .. }`. */
export function TakeDebug<T>(inner: Debug<T>): Debug<Take<T>> {
	return {
		fmt: (take, formatter) =>
			finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(
						fieldDebugStruct(debugStruct(formatter, "Take"), "inner", take.inner, inner),
						"len",
						take.len,
						U64.Debug,
					),
					"limit",
					take.limit,
					U64.Debug,
				),
			),
	};
}

/** `#[derive(Debug)]`: `Chain { first: .., second: .., done_first: .. }`. */
export function ChainDebug<T, U>(first: Debug<T>, second: Debug<U>): Debug<Chain<T, U>> {
	return {
		fmt: (chain, formatter) =>
			finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(
						fieldDebugStruct(debugStruct(formatter, "Chain"), "first", chain.first, first),
						"second",
						chain.second,
						second,
					),
					"done_first",
					chain.doneFirst,
					DebugBool,
				),
			),
	};
}

/** `#[derive(Debug)]`: `Bytes { inner: .. }`. */
export function ioBytes<R>(inner: Debug<R>): Debug<Bytes<R, unknown>> {
	return {
		fmt: (bytes, formatter) =>
			finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Bytes"), "inner", bytes.reader, inner)),
	};
}

/** `#[derive(Debug)]`: `Lines { buf: .. }`. */
export function ioLines<B>(buf: Debug<B>): Debug<Lines<B, unknown, string | RustString>> {
	return {
		fmt: (lines, formatter) =>
			finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Lines"), "buf", lines.reader, buf)),
	};
}

/** `#[derive(Debug)]`: `Split { buf: .., delim: .. }`. */
export function ioSplit<B>(buf: Debug<B>): Debug<Split<B, unknown>> {
	return {
		fmt: (split, formatter) =>
			finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(debugStruct(formatter, "Split"), "buf", split.reader, buf),
					"delim",
					split.delimiter,
					U8.Debug,
				),
			),
	};
}
