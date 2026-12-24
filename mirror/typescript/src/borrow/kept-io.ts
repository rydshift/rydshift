import type { BufReader } from "../io/buffered/reader.ts";
import type { BufWriter, IntoInnerError } from "../io/buffered/writer.ts";
import type { LineWriter } from "../io/buffered/line-writer.ts";
import type { Chain, Take } from "../io/read/adapters.ts";
import type { Cursor } from "../io/read/readers.ts";
import { Making, narrowed } from "./kept-holders.ts";

/**
 * What a call gives back inside an io adapter, each value of a type parameter an impl for every
 * `Cow` keeps the place of what it borrows in made the caller's in what the adapter wraps, so it
 * keeps its place, its limit, its buffer and what it has read or written.
 */

export function givenCursor<T, U>(cursor: Cursor<T>, make: (value: T) => U): Cursor<U>;
export function givenCursor<T, U extends T>(cursor: Cursor<T>, make: (value: T) => U): Cursor<U> {
	const making = new Making(make);
	cursor.inner = making.of(cursor.inner);
	return narrowed(cursor, (held: Cursor<T>): held is Cursor<U> => making.is(held.inner));
}

export function givenTake<T, U>(take: Take<T>, make: (value: T) => U): Take<U>;
export function givenTake<T, U extends T>(take: Take<T>, make: (value: T) => U): Take<U> {
	const making = new Making(make);
	take.inner = making.of(take.inner);
	return narrowed(take, (held: Take<T>): held is Take<U> => making.is(held.inner));
}

export function givenChain<T, U, V, W>(
	chain: Chain<T, U>,
	makeFirst: (first: T) => V,
	makeSecond: (second: U) => W,
): Chain<V, W>;
export function givenChain<T, U, V extends T, W extends U>(
	chain: Chain<T, U>,
	makeFirst: (first: T) => V,
	makeSecond: (second: U) => W,
): Chain<V, W> {
	const firsts = new Making(makeFirst);
	const seconds = new Making(makeSecond);
	chain.first = firsts.of(chain.first);
	chain.second = seconds.of(chain.second);
	return narrowed(
		chain,
		(held: Chain<T, U>): held is Chain<V, W> => firsts.is(held.first) && seconds.is(held.second),
	);
}

export function givenBufReader<R, S>(reader: BufReader<R>, make: (inner: R) => S): BufReader<S>;
export function givenBufReader<R, S extends R>(reader: BufReader<R>, make: (inner: R) => S): BufReader<S> {
	const making = new Making(make);
	reader.inner = making.of(reader.inner);
	return narrowed(reader, (held: BufReader<R>): held is BufReader<S> => making.is(held.inner));
}

/** A buffered writer: what it wraps, and the value it writes through while generic code keeps that. */
export function givenBufWriter<W, X>(writer: BufWriter<W>, make: (inner: W) => X): BufWriter<X>;
export function givenBufWriter<W, X extends W>(writer: BufWriter<W>, make: (inner: W) => X): BufWriter<X> {
	const making = new Making(make);
	writer.inner = making.of(writer.inner);
	const kept = writer.kept;
	if (kept !== undefined) writer.kept = { value: making.of(kept.value) };
	return narrowed(
		writer,
		(held: BufWriter<W>): held is BufWriter<X> =>
			making.is(held.inner) && (held.kept === undefined || making.is(held.kept.value)),
	);
}

export function givenLineWriter<W, X>(writer: LineWriter<W>, make: (inner: W) => X): LineWriter<X>;
export function givenLineWriter<W, X extends W>(writer: LineWriter<W>, make: (inner: W) => X): LineWriter<X> {
	const inner = givenBufWriter(writer.inner, make);
	return narrowed(writer, (held: LineWriter<W>): held is LineWriter<X> => held.inner === inner);
}

/** The writer a flush failed in, made the caller's around the same error. */
export function givenIntoInnerError<W, X>(error: IntoInnerError<W>, make: (writer: W) => X): IntoInnerError<X>;
export function givenIntoInnerError<W, X extends W>(error: IntoInnerError<W>, make: (writer: W) => X): IntoInnerError<X> {
	const making = new Making(make);
	Object.assign(error, { writer: making.of(error.writer) });
	return narrowed(error, (held: IntoInnerError<W>): held is IntoInnerError<X> => making.is(held.writer));
}
