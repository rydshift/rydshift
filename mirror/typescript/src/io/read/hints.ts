// The `SizeHint` of a reader, which Rust specializes by the reader's type: a byte slice's length,
// `Empty`'s nothing, `Repeat`'s no end, `Take`'s, `Chain`'s and `BufReader`'s of what they read, a
// `&mut`'s of what it reaches, and no hint of any other. `Bytes::size_hint` is the reader's.
import { checkedAdd, USIZE_MAX } from "../../iter/iter.ts";
import type { Ref } from "../../lang/ref.ts";
import type { Option } from "../../option/option.ts";
import { some } from "../../option/option.ts";
import { length, type Slice } from "../../vec/indexing.ts";
import type { BufReader } from "../buffered/reader.ts";
import type { Chain, Take } from "./adapters.ts";

/** A reader's lower bound and upper bound, where it has one. */
export type ReaderHint<R> = (reader: R) => [number, Option<number>];

/** A reader's hint is of the value it is: a `&[u8]` is the slice. */
export const sliceHint: ReaderHint<Slice<number>> = (reader) => [length(reader), some(length(reader))];

export const emptyHint: ReaderHint<unknown> = () => [0, some(0)];

export const repeatHint: ReaderHint<unknown> = () => [USIZE_MAX, null];

/** What it reads, up to its limit; its limit where what it reads gives no bound. */
export function takeHint<T>(inner: ReaderHint<T>): ReaderHint<Take<T>> {
	return (take) => {
		const [lower, upper] = inner(take.inner);
		const capped = (bound: number) => (BigInt(bound) < take.limit ? bound : Number(take.limit));
		return [capped(lower), upper === null ? some(Number(take.limit)) : some(capped(upper))];
	};
}

/** Two lower bounds summed, wrapping, as the standard library is built. */
function wrappingSum(first: number, second: number): number {
	const exact = (bound: number) => (bound >= USIZE_MAX ? (1n << 64n) - 1n : BigInt(bound));
	const wrapped = BigInt.asUintN(64, exact(first) + exact(second));
	return wrapped === (1n << 64n) - 1n ? USIZE_MAX : Number(wrapped);
}

/** Both bounds summed: the lower wrapping, the upper none where it overflows. */
export function chainHint<T, U>(first: ReaderHint<T>, second: ReaderHint<U>): ReaderHint<Chain<T, U>> {
	return (chain) => {
		const [firstLower, firstUpper] = first(chain.first);
		const [secondLower, secondUpper] = second(chain.second);
		const upper = firstUpper === null || secondUpper === null ? null : checkedAdd(firstUpper, secondUpper);
		return [wrappingSum(firstLower, secondLower), upper];
	};
}

/** What it reads and what it has read ahead summed, as a chain's bounds are. */
export function bufReaderHint<R>(inner: ReaderHint<R>): ReaderHint<BufReader<R>> {
	return (reader) => {
		const [lower, upper] = inner(reader.inner);
		const buffered = reader.filled - reader.pos;
		return [wrappingSum(lower, buffered), upper === null ? null : checkedAdd(buffered, upper)];
	};
}

/** A `&mut` held as the place of what it reaches. */
export function placeHint<T>(inner: ReaderHint<T>): ReaderHint<Ref<T>> {
	return (place) => inner(place.v);
}
