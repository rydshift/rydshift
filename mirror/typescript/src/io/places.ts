// The records of reading, seeking and writing for code generic over the reader or writer: it lends
// what it holds by the place it holds it in, whatever that is, where code that names the type
// lends an object itself. Each record here reaches what the standard library's takes from either.
import { deref, isRef, type Ref } from "../lang/ref.ts";
import type { WriteRecord } from "../fmt/write.ts";
import type { BufReadRecord, IoReadRecord, SeekRecord } from "./read/defaults.ts";
import type { IoWriteRecord } from "./write.ts";

/** How a record reaches what it takes from what it is lent. */
type Reaches<Lent, Held> = (lent: Lent) => Held;

function throughFmtWrites<L, W>(record: WriteRecord<W>, reach: Reaches<L, W>): WriteRecord<L> {
	return {
		writeStr: (writer, text) => record.writeStr(reach(writer), text),
		writeChar: (writer, character) => record.writeChar(reach(writer), character),
		writeFmt: (writer, argumentsValue) => record.writeFmt(reach(writer), argumentsValue),
	};
}

function throughWrites<L, W, C>(record: IoWriteRecord<W, C>, reach: Reaches<L, W>): IoWriteRecord<L, C> {
	return {
		write: (writer, bytes) => record.write(reach(writer), bytes),
		writeVectored: (writer, buffers) => record.writeVectored(reach(writer), buffers),
		isWriteVectored: (writer) => record.isWriteVectored(reach(writer)),
		flush: (writer) => record.flush(reach(writer)),
		writeAll: (writer, bytes) => record.writeAll(reach(writer), bytes),
		writeAllVectored: (writer, buffers) => record.writeAllVectored(reach(writer), buffers),
		writeFmt: (writer, argumentsValue) => record.writeFmt(reach(writer), argumentsValue),
	};
}

function throughReads<L, R, C>(record: IoReadRecord<R, C>, reach: Reaches<L, R>): IoReadRecord<L, C> {
	return {
		read: (reader, buf) => record.read(reach(reader), buf),
		readBuf: (reader, buf, cursor) => record.readBuf(reach(reader), buf, cursor),
		readVectored: (reader, buffers) => record.readVectored(reach(reader), buffers),
		isReadVectored: (reader) => record.isReadVectored(reach(reader)),
		readExact: (reader, buf) => record.readExact(reach(reader), buf),
		readToEnd: (reader, buf) => record.readToEnd(reach(reader), buf),
		readToString: (reader, buf) => record.readToString(reach(reader), buf),
	};
}

function throughBufReads<L, R, C>(record: BufReadRecord<R, C>, reach: Reaches<L, R>): BufReadRecord<L, C> {
	return {
		fillBuf: (reader) => record.fillBuf(reach(reader)),
		consume: (reader, amount) => record.consume(reach(reader), amount),
		readUntil: (reader, byte, buf) => record.readUntil(reach(reader), byte, buf),
		skipUntil: (reader, byte) => record.skipUntil(reach(reader), byte),
		readLine: (reader, buf) => record.readLine(reach(reader), buf),
	};
}

function throughSeeks<L, S, P>(record: SeekRecord<S, P>, reach: Reaches<L, S>): SeekRecord<L, P> {
	return {
		seek: (stream, from) => record.seek(reach(stream), from),
		rewind: (stream) => record.rewind(reach(stream)),
		streamPosition: (stream) => record.streamPosition(reach(stream)),
		seekRelative: (stream, offset) => record.seekRelative(reach(stream), offset),
	};
}

/** The record of an object, which its place may stand for. */
export const placedFmtWrites = <W>(record: WriteRecord<W>): WriteRecord<W | Ref<W>> => throughFmtWrites(record, deref<W>);
export const placedWrites = <W, C>(record: IoWriteRecord<W, C>): IoWriteRecord<W | Ref<W>, C> => throughWrites(record, deref<W>);
export const placedReads = <R, C>(record: IoReadRecord<R, C>): IoReadRecord<R | Ref<R>, C> => throughReads(record, deref<R>);
export const placedBufReads = <R, C>(record: BufReadRecord<R, C>): BufReadRecord<R | Ref<R>, C> => throughBufReads(record, deref<R>);
export const placedSeeks = <S, P>(record: SeekRecord<S, P>): SeekRecord<S | Ref<S>, P> => throughSeeks(record, deref<S>);

/** What a `&mut &mut T` lends as a `&mut T`: the place the outer borrow holds, or the borrow
 * itself where it is no place of a place. */
function lent<B>(borrow: B | Ref<B>): B;
function lent(borrow: unknown): unknown {
	if (!isRef(borrow)) return borrow;
	const held = borrow.v;
	return isRef(held) ? held : borrow;
}

/** The record of a `&mut T`, made of the record of `T`, which takes a `&mut T` itself. */
export const fmtWrite = <B>(inner: WriteRecord<B>): WriteRecord<B | Ref<B>> => throughFmtWrites(inner, lent<B>);
export const ioWrite = <B, C>(inner: IoWriteRecord<B, C>): IoWriteRecord<B | Ref<B>, C> => throughWrites(inner, lent<B>);
export const ioRead = <B, C>(inner: IoReadRecord<B, C>): IoReadRecord<B | Ref<B>, C> => throughReads(inner, lent<B>);
export const seek = <B, P>(inner: SeekRecord<B, P>): SeekRecord<B | Ref<B>, P> => throughSeeks(inner, lent<B>);

/** `BufRead` of a `&mut T`, with the record of `Read` its supertrait gives where it holds one. */
export function bufRead<B, C>(
	inner: BufReadRecord<B, C> & { readonly IoRead: IoReadRecord<B, C> },
): BufReadRecord<B | Ref<B>, C> & { readonly IoRead: IoReadRecord<B | Ref<B>, C> } {
	return { ...throughBufReads(inner, lent<B>), IoRead: ioRead(inner.IoRead) };
}

/** `BufRead` of a `&mut T` as the runtime takes it, which is handed `Read` by itself. */
export const bufReadAlone = <B, C>(inner: BufReadRecord<B, C>): BufReadRecord<B | Ref<B>, C> => throughBufReads(inner, lent<B>);
