// The `Debug` of each standard iterator the runtime models, as Rust's writes it: the name of the
// standard library's type and the state it keeps, made of the records of what it holds.
import { DebugBool } from "../bool/bool.ts";
import { DebugChar } from "../char/char.ts";
import {
	debugList,
	debugStruct,
	debugTuple,
	entriesDebugList,
	fieldDebugStruct,
	fieldDebugTuple,
	finishDebugList,
	finishDebugStruct,
	finishDebugTuple,
} from "../fmt/builders.ts";
import { failed, type FmtResult, type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { deref, type Ref } from "../lang/ref.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import type { Option } from "../option/option.ts";
import { Debug as DebugOption, some } from "../option/option.ts";
import { ArrayIter } from "./iter.ts";
import type {
	ChainIter,
	CycleIter,
	FlatMapIter,
	Flattening,
	FlattenIter,
	FromFnIter,
	MapWhileIter,
	ScanIter,
	SuccessorsIter,
	EnumerateIter,
	FilterIter,
	FilterMapIter,
	FuseIter,
	InspectIter,
	Iter,
	MapIter,
	Peekable,
	RepeatIter,
	RepeatNIter,
	RevIter,
	SkipIter,
	SkipWhileIter,
	StepByIter,
	TakeIter,
	TakeWhileIter,
	TextIter,
	ZipIter,
} from "./iter.ts";

/** What an iterator over values still holds, front to back. */
export function remaining<T>(iterator: ArrayIter<T>): T[] {
	return iterator.values.slice(iterator.front, iterator.back).map((entry) => entry.value);
}

/** The record of a list of `item`s. */
export function listOf<T>(item: Debug<T>): Debug<readonly T[]> {
	return { fmt: (values, formatter) => finishDebugList(entriesDebugList(debugList(formatter), values, item)) };
}

/** `Name(list)`: a tuple of the one list of what `iterator` still holds. */
function tupleOfRemaining<T>(name: string, item: Debug<T>): Debug<ArrayIter<T>> {
	return {
		fmt: (iterator, formatter) =>
			finishDebugTuple(fieldDebugTuple(debugTuple(formatter, name), remaining(iterator), listOf(item))),
	};
}

/** `Name { inner: Item { opt } }`: an option's iterator, of what it still holds. */
function optionIterator<T>(name: string, held: Option<T>, item: Debug<T>, formatter: Formatter): FmtResult {
	const inner: Debug<Option<T>> = {
		fmt: (value, nested) => finishDebugStruct(fieldDebugStruct(debugStruct(nested, "Item"), "opt", value, DebugOption(item))),
	};
	return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), "inner", held, inner));
}

/** The first of what an iterator over values still holds, where it holds any. */
function front<T>(iterator: ArrayIter<T>): Option<T> {
	const entry = iterator.front < iterator.back ? iterator.values[iterator.front] : undefined;
	return entry === undefined ? null : some(entry.value);
}

/** `Name { field: source }`: an adapter that keeps only the iterator it adapts. */
function adapter<S, A extends { readonly source: S }>(name: string, field: string, source: Debug<S>): Debug<A> {
	return { fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), field, iterator.source, source)) };
}

export const sliceIter = <T>(item: Debug<T>): Debug<ArrayIter<T>> => tupleOfRemaining("Iter", item);

/** A slice's `IterMut`, whose items are the elements it lends. */
export function sliceIterMut<T>(item: Debug<T>): Debug<ArrayIter<T | Ref<T>>> {
	const lent: Debug<T | Ref<T>> = { fmt: (value, formatter) => item.fmt(deref(value), formatter) };
	return tupleOfRemaining("IterMut", lent);
}

export const vecIntoIter = <T>(item: Debug<T>): Debug<ArrayIter<T>> => tupleOfRemaining("IntoIter", item);

export const arrayIntoIter = <T>(item: Debug<T>): Debug<ArrayIter<T>> => tupleOfRemaining("IntoIter", item);

export function optionIntoIter<T>(item: Debug<T>): Debug<ArrayIter<T>> {
	return { fmt: (iterator, formatter) => optionIterator("IntoIter", front(iterator), item, formatter) };
}

/** An option's `IterMut`, whose item is the place of what it holds or the object it is. */
export function optionIterMut<T>(item: Debug<T>): Debug<Iter<T | Ref<T>>> {
	const lent: Debug<T | Ref<T>> = { fmt: (value, formatter) => item.fmt(deref(value), formatter) };
	return {
		fmt: (iterator, formatter) => {
			if (iterator instanceof ArrayIter) return optionIterator("IterMut", front(iterator), lent, formatter);
			throw new Error("rydshift: the `Debug` of an option's `IterMut` that no option made");
		},
	};
}

export function optionIter<T>(item: Debug<T>): Debug<ArrayIter<T>> {
	return { fmt: (iterator, formatter) => optionIterator("Iter", front(iterator), item, formatter) };
}

/** `Once { inner }`, whose inner iterator is an option's. */
export function once<T>(item: Debug<T>): Debug<ArrayIter<T>> {
	const inner: Debug<Option<T>> = { fmt: (held, formatter) => optionIterator("IntoIter", held, item, formatter) };
	return {
		fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Once"), "inner", front(iterator), inner)),
	};
}

export const empty: Debug<unknown> = { fmt: (_iterator, formatter) => finishDebugStruct(debugStruct(formatter, "Empty")) };

/** `Bytes(Copied { it: Iter(bytes) })`: text's bytes, which Rust copies out of a slice's iterator. */
export const bytes: Debug<ArrayIter<number>> = {
	fmt: (iterator, formatter) => {
		const copied: Debug<ArrayIter<number>> = {
			fmt: (inner, nested) => finishDebugStruct(fieldDebugStruct(debugStruct(nested, "Copied"), "it", inner, sliceIter(DebugU8))),
		};
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Bytes"), iterator, copied));
	},
};

/** What a text iterator still holds, front to back. */
function remainingText<T>(iterator: TextIter<T>): T[] {
	return iterator.items.slice(iterator.front, iterator.back);
}

/** `Chars(list)`: Rust's writes the name and the parentheses around the list itself. */
function charsOf(characters: readonly string[], formatter: Formatter): FmtResult {
	const opened = writeStrFormatter(formatter, "Chars(");
	if (failed(opened)) return opened;
	const listed = finishDebugList(entriesDebugList(debugList(formatter), characters, DebugChar));
	if (failed(listed)) return listed;
	return writeStrFormatter(formatter, ")");
}

export const chars: Debug<TextIter<string>> = { fmt: (iterator, formatter) => charsOf(remainingText(iterator), formatter) };

/** Text's indexed characters, at offsets a number or a bigint as the crate holds `usize`. */
type IndexedText = TextIter<[number, string]> | TextIter<[bigint, string]>;

/** `CharIndices { front_offset, iter: Chars(list) }`: the offset past what the front has given. */
export const charIndices: Debug<IndexedText> = {
	fmt: (iterator, formatter) => {
		const before = iterator.items[iterator.front - 1];
		const width = iterator.widths[iterator.front - 1];
		// A text's byte offsets are below 2^53, which a number holds exactly.
		const offset = before === undefined || width === undefined ? 0 : Number(before[0]) + width;
		const left: Debug<IndexedText> = {
			fmt: (inner, nested) => charsOf(remainingText<[number | bigint, string]>(inner).map(([, character]) => character), nested),
		};
		const builder = fieldDebugStruct(debugStruct(formatter, "CharIndices"), "front_offset", offset, DebugUsize);
		return finishDebugStruct(fieldDebugStruct(builder, "iter", iterator, left));
	},
};

export const map = <T, U>(source: Debug<Iter<T>>): Debug<MapIter<T, U>> => adapter("Map", "iter", source);

export const filter = <T>(source: Debug<Iter<T>>): Debug<FilterIter<T>> => adapter("Filter", "iter", source);

export const filterMap = <T, U>(source: Debug<Iter<T>>): Debug<FilterMapIter<T, U>> => adapter("FilterMap", "iter", source);

export const rev = <T>(source: Debug<Iter<T>>): Debug<RevIter<T>> => adapter("Rev", "iter", source);

export const inspect = <T>(source: Debug<Iter<T>>): Debug<InspectIter<T>> => adapter("Inspect", "iter", source);

export const copied = <T>(source: Debug<Iter<T>>): Debug<MapIter<T, T>> => adapter("Copied", "it", source);

export const cloned = <T>(source: Debug<Iter<T>>): Debug<MapIter<T, T>> => adapter("Cloned", "it", source);

/** `Name { iter, field }`: an adapter and one more field of the state it keeps. */
function adapterWith<S, A extends { readonly source: S }, F>(
	name: string,
	source: Debug<S>,
	field: string,
	read: (iterator: A) => F,
	record: Debug<F>,
): Debug<A> {
	return {
		fmt: (iterator, formatter) => {
			const builder = fieldDebugStruct(debugStruct(formatter, name), "iter", iterator.source, source);
			return finishDebugStruct(fieldDebugStruct(builder, field, read(iterator), record));
		},
	};
}

/** An `Enumerate`, counting with a number or a bigint as the crate holds `usize`. */
type Enumerated<T> = EnumerateIter<T> | EnumerateIter<T, bigint>;

export const enumerate = <T>(source: Debug<Iter<T>>): Debug<Enumerated<T>> =>
	adapterWith("Enumerate", source, "count", (iterator: Enumerated<T>) => iterator.index, DebugUsize);

export const take = <T>(source: Debug<Iter<T>>): Debug<TakeIter<T>> =>
	adapterWith("Take", source, "n", (iterator: TakeIter<T>) => iterator.remaining, DebugUsize);

export const skip = <T>(source: Debug<Iter<T>>): Debug<SkipIter<T>> =>
	adapterWith("Skip", source, "n", (iterator: SkipIter<T>) => iterator.skipping, DebugUsize);

export const takeWhile = <T>(source: Debug<Iter<T>>): Debug<TakeWhileIter<T>> =>
	adapterWith("TakeWhile", source, "flag", (iterator: TakeWhileIter<T>) => iterator.done, DebugBool);

export const skipWhile = <T>(source: Debug<Iter<T>>): Debug<SkipWhileIter<T>> =>
	adapterWith("SkipWhile", source, "flag", (iterator: SkipWhileIter<T>) => !iterator.skipping, DebugBool);

/** `StepBy { iter, step_minus_one, first_take }`. */
export function stepBy<T>(source: Debug<Iter<T>>): Debug<StepByIter<T>> {
	return {
		fmt: (iterator, formatter) => {
			let builder = fieldDebugStruct(debugStruct(formatter, "StepBy"), "iter", iterator.source, source);
			builder = fieldDebugStruct(builder, "step_minus_one", iterator.step - 1, DebugUsize);
			return finishDebugStruct(fieldDebugStruct(builder, "first_take", iterator.first, DebugBool));
		},
	};
}

/** `Fuse { iter }`: the iterator while it has not let it go, as an option. */
export function fuse<T>(source: Debug<Iter<T>>): Debug<FuseIter<T>> {
	return { fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Fuse"), "iter", iterator.source, DebugOption(source))) };
}

/** `Chain { a, b }`: each iterator while the chain has not let it go, as an option. */
export function chain<T>(first: Debug<Iter<T>>, second: Debug<Iter<T>>): Debug<ChainIter<T>> {
	return {
		fmt: (iterator, formatter) => {
			const builder = fieldDebugStruct(debugStruct(formatter, "Chain"), "a", iterator.first, DebugOption(first));
			return finishDebugStruct(fieldDebugStruct(builder, "b", iterator.second, DebugOption(second)));
		},
	};
}

/** `Zip { a, b }`. */
export function zip<T, U>(left: Debug<Iter<T>>, right: Debug<Iter<U>>): Debug<ZipIter<T, U>> {
	return {
		fmt: (iterator, formatter) => {
			const builder = fieldDebugStruct(debugStruct(formatter, "Zip"), "a", iterator.left, left);
			return finishDebugStruct(fieldDebugStruct(builder, "b", iterator.right, right));
		},
	};
}

/** `Zip` of two iterators Rust reads by position, which it does not write the state of. */
export const opaqueZip: Debug<unknown> = { fmt: (_iterator, formatter) => finishDebugStruct(debugStruct(formatter, "Zip")) };

/**
 * The `Debug` of a program's iterator, `debug`, as an adapter that holds it writes it: of the value its record steps,
 * with the random-access fact `debug` carries.
 */
export function program(debug: Debug<unknown>): Debug<Iter<unknown>> {
	return {
		trustedRandomAccess: debug.trustedRandomAccess,
		fmt: (iterator, formatter) => debug.fmt(iterator.programIterator, formatter),
	};
}

/**
 * The `Debug` of a standard iterator whose items cross out of the runtime, which the program holds as a mapping of the
 * runtime's own: `debug`, the runtime iterator's, of the iterator it maps.
 */
export function crossed<T, U>(debug: Debug<unknown>): Debug<MapIter<T, U>> {
	return {
		trustedRandomAccess: debug.trustedRandomAccess,
		fmt: (iterator, formatter) => debug.fmt(iterator.source, formatter),
	};
}

/** `Zip` debug selected from the trusted random-access facts generic evidence carries. */
export function adaptiveZip<T, U>(left: Debug<Iter<T>>, right: Debug<Iter<U>>): Debug<ZipIter<T, U>> {
	const trusted = left.trustedRandomAccess === true && right.trustedRandomAccess === true;
	const selected = trusted ? opaqueZip : zip(left, right);
	return { trustedRandomAccess: trusted, fmt: selected.fmt };
}

/** `Peekable { iter, peeked }`: what a peek took and the iterator has not given, as an option of the option it took. */
export function peekable<T>(source: Debug<Iter<T>>, item: Debug<T>): Debug<Peekable<T>> {
	return {
		fmt: (iterator, formatter) => {
			const builder = fieldDebugStruct(debugStruct(formatter, "Peekable"), "iter", iterator.source, source);
			const peeked: Option<Option<T>> = iterator.hasCached ? some(iterator.cached) : null;
			return finishDebugStruct(fieldDebugStruct(builder, "peeked", peeked, DebugOption(DebugOption(item))));
		},
	};
}

/** `Repeat { element }`. */
export function repeat<T>(item: Debug<T>): Debug<RepeatIter<T>> {
	return { fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Repeat"), "element", iterator.value, item)) };
}

/** `RepeatN { count, element }`: the element while any is left to give. */
export function repeatN<T>(item: Debug<T>): Debug<RepeatNIter<T>> {
	return {
		fmt: (iterator, formatter) => {
			const held = iterator.held;
			const builder = fieldDebugStruct(debugStruct(formatter, "RepeatN"), "count", held === null ? 0 : held.remaining, DebugUsize);
			return finishDebugStruct(fieldDebugStruct(builder, "element", held === null ? null : some(held.value), DebugOption(item)));
		},
	};
}

/** `Cycle { orig, iter }`: the iterator it began with and the one it is running through. */
export function cycle<T>(source: Debug<Iter<T>>): Debug<CycleIter<T>> {
	return {
		fmt: (iterator, formatter) => {
			const builder = fieldDebugStruct(debugStruct(formatter, "Cycle"), "orig", iterator.original, source);
			return finishDebugStruct(fieldDebugStruct(builder, "iter", iterator.running, source));
		},
	};
}

export const mapWhile = <T, U>(source: Debug<Iter<T>>): Debug<MapWhileIter<T, U>> => adapter("MapWhile", "iter", source);

/** `Scan { iter, state }`: the iterator it adapts and the state its closure changes. */
export function scan<T, S, U, B>(source: Debug<Iter<T>>, state: Debug<S>): Debug<ScanIter<T, S, U, B>> {
	return adapterWith("Scan", source, "state", (iterator: ScanIter<T, S, U, B>) => deref(iterator.state), state);
}

/** `FromFn`: Rust's writes the closure as nothing. */
export const fromFn: Debug<FromFnIter<unknown>> = { fmt: (_iterator, formatter) => finishDebugStruct(debugStruct(formatter, "FromFn")) };

/** `Successors { next }`: the item it gives next, if any. */
export function successors<T>(item: Debug<T>): Debug<SuccessorsIter<T>> {
	return {
		fmt: (iterator, formatter) =>
			finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Successors"), "next", iterator.pending, DebugOption(item))),
	};
}

/** `FlattenCompat { iter: Fuse { iter }, frontiter, backiter }`: what a flattening adapts, as
 * `source` writes it, while it holds it, and the inner iterators it is in the middle of. */
function flattenCompat<S, T, F extends Flattening<S, T>>(
	adapted: Debug<F>["fmt"],
	inner: Debug<Iter<T>>,
): Debug<F> {
	const held = (value: Iter<T> | null): Option<Iter<T>> => (value === null ? null : some(value));
	return {
		fmt: (iterator, formatter) => {
			const fused: Debug<F> = {
				fmt: (value, nested) => {
					const iter: Debug<F> = {
						fmt: (flattening, written) => {
							if (flattening.source === null) return writeStrFormatter(written, "None");
							const shown: Debug<F> = { fmt: adapted };
							return finishDebugTuple(fieldDebugTuple(debugTuple(written, "Some"), flattening, shown));
						},
					};
					return finishDebugStruct(fieldDebugStruct(debugStruct(nested, "Fuse"), "iter", value, iter));
				},
			};
			const builder = fieldDebugStruct(debugStruct(formatter, "FlattenCompat"), "iter", iterator, fused);
			const front = fieldDebugStruct(builder, "frontiter", held(iterator.front), DebugOption(inner));
			return finishDebugStruct(fieldDebugStruct(front, "backiter", held(iterator.back), DebugOption(inner)));
		},
	};
}

/** `FlatMap { inner }`, whose adapted iterator is the `Map` of what it was made of. */
export function flatMap<T, V, U>(source: Debug<Iter<T>>, inner: Debug<Iter<U>>): Debug<FlatMapIter<T, V, U>> {
	const compat = flattenCompat<V, U, FlatMapIter<T, V, U>>((iterator, formatter) => {
		const mapped = iterator.source;
		if (mapped === null) return writeStrFormatter(formatter, "None");
		return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Map"), "iter", mapped.source, source));
	}, inner);
	return { fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "FlatMap"), "inner", iterator, compat)) };
}

/** `Flatten { inner }`. */
export function flatten<S, T>(source: Debug<Iter<S>>, inner: Debug<Iter<T>>): Debug<FlattenIter<S, T>> {
	const compat = flattenCompat<S, T, FlattenIter<S, T>>((iterator, formatter) => {
		const adapted = iterator.source;
		if (adapted === null) return writeStrFormatter(formatter, "None");
		return source.fmt(adapted, formatter);
	}, inner);
	return { fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Flatten"), "inner", iterator, compat)) };
}
