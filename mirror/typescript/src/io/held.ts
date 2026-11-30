// The records of reading, seeking and writing as they cross between the runtime and a program
// that holds `usize` or `u64` otherwise. The runtime counts bytes exactly (`ByteCount`) and seeks
// in bigints: a record of the program's is counted as the runtime counts where the runtime calls
// it, and one of the runtime's as the program holds its integers where the program calls it. A
// program that holds `usize` exactly holds a count as the runtime does; one that holds it as a
// number gives only numbers, and is given only the numbers it gave or the runtime counted.

import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { type ByteCount, exactCount } from "./count.ts";
import type { IoError } from "./error.ts";
import type { BufReadRecord, IoReadRecord, SeekFrom, SeekRecord } from "./read/defaults.ts";
import type { IoWriteRecord } from "./write.ts";

/** A count a program that holds `usize` as a bigint gives, as the runtime counts. */
function counted(result: Result<bigint, IoError>): Result<ByteCount, IoError> {
	return result.ok ? ok(exactCount(result.value)) : result;
}

/** A count the runtime gives, as a program that holds `usize` as a bigint holds it. */
export function wideCount(result: Result<ByteCount, IoError>): Result<bigint, IoError> {
	return result.ok ? ok(BigInt(result.value)) : result;
}

/** A count the runtime gives, as a program that holds `usize` as a number holds it. */
export function numberCount(result: Result<ByteCount, IoError>): Result<number, IoError> {
	return result.ok ? ok(Number(result.value)) : result;
}

/** A position the runtime gives, as a program that holds `u64` as a number holds it. */
export function heldPosition(result: Result<bigint, IoError>): Result<number, IoError> {
	return result.ok ? ok(Number(result.value)) : result;
}

/** A position a program that holds `u64` as a number gives, as the runtime holds it. */
function widePosition(result: Result<number, IoError>): Result<bigint, IoError> {
	return result.ok ? ok(BigInt(result.value)) : result;
}

/** The record of `Read` of `record`, its counts crossed by `cross`. */
function readsCrossed<R, From, To>(
	record: IoReadRecord<R, From>,
	cross: (result: Result<From, IoError>) => Result<To, IoError>,
): IoReadRecord<R, To> {
	return {
		read: (reader, buf) => cross(record.read(reader, buf)),
		readBuf: (reader, buf, cursor) => cross(record.readBuf(reader, buf, cursor)),
		readVectored: (reader, buffers) => cross(record.readVectored(reader, buffers)),
		isReadVectored: (reader) => record.isReadVectored(reader),
		readExact: (reader, buf) => record.readExact(reader, buf),
		readToEnd: (reader, buf) => cross(record.readToEnd(reader, buf)),
		readToString: (reader, buf) => cross(record.readToString(reader, buf)),
	};
}

/** `Read` of a program that holds `usize` as a bigint, as the runtime calls it. */
export function exactReads<R>(record: IoReadRecord<R, bigint>): IoReadRecord<R> {
	return readsCrossed(record, counted);
}

/** `Read` of the runtime's, as a program that holds `usize` as a bigint calls it. */
export function wideReads<R>(record: IoReadRecord<R>): IoReadRecord<R, bigint> {
	return readsCrossed(record, wideCount);
}

/** `Read` of the runtime's, as a program that holds `usize` as a number calls it. */
export function numberReads<R>(record: IoReadRecord<R>): IoReadRecord<R, number> {
	return readsCrossed(record, numberCount);
}

/** The record of `BufRead` of `record`, the counts it gives crossed by `cross` and those it is
 * handed by `handed`. */
function bufReadsCrossed<R, From, To>(
	record: BufReadRecord<R, From>,
	cross: (result: Result<From, IoError>) => Result<To, IoError>,
	handed: (amount: To) => From,
): BufReadRecord<R, To> {
	return {
		fillBuf: (reader) => record.fillBuf(reader),
		consume: (reader, amount) => record.consume(reader, handed(amount)),
		readUntil: (reader, byte, buf) => cross(record.readUntil(reader, byte, buf)),
		skipUntil: (reader, byte) => cross(record.skipUntil(reader, byte)),
		readLine: (reader, buf) => cross(record.readLine(reader, buf)),
	};
}

/** `BufRead` of a program that holds `usize` as a bigint, as the runtime calls it. */
export function exactBufReads<R>(record: BufReadRecord<R, bigint>): BufReadRecord<R> {
	return bufReadsCrossed(record, counted, BigInt);
}

/** `BufRead` of the runtime's, as a program that holds `usize` as a bigint calls it. */
export function wideBufReads<R>(record: BufReadRecord<R>): BufReadRecord<R, bigint> {
	return bufReadsCrossed(record, wideCount, exactCount);
}

/** `BufRead` of the runtime's, as a program that holds `usize` as a number calls it. */
export function numberBufReads<R>(record: BufReadRecord<R>): BufReadRecord<R, number> {
	return bufReadsCrossed(record, numberCount, (amount: number): ByteCount => amount);
}

function seekFrom<From, To>(from: SeekFrom<From>, convert: (position: From) => To): SeekFrom<To> {
	switch (from.tag) {
		case "Start": return { tag: "Start", 0: convert(from[0]) };
		case "End": return { tag: "End", 0: convert(from[0]) };
		case "Current": return { tag: "Current", 0: convert(from[0]) };
	}
}

/** `Seek` of a program that holds `u64` as a number, as the runtime calls it. */
export function exactSeeks<S>(record: SeekRecord<S, number>): SeekRecord<S> {
	return {
		seek: (stream, from) => widePosition(record.seek(stream, seekFrom(from, Number))),
		rewind: (stream) => record.rewind(stream),
		streamPosition: (stream) => widePosition(record.streamPosition(stream)),
		seekRelative: (stream, offset) => record.seekRelative(stream, Number(offset)),
	};
}

/** `Seek` of the runtime's, as a program that holds `u64` as a number calls it. */
export function heldSeeks<S>(record: SeekRecord<S>): SeekRecord<S, number> {
	return {
		seek: (stream, from) => heldPosition(record.seek(stream, seekFrom(from, BigInt))),
		rewind: (stream) => record.rewind(stream),
		streamPosition: (stream) => heldPosition(record.streamPosition(stream)),
		seekRelative: (stream, offset) => record.seekRelative(stream, BigInt(offset)),
	};
}

/** The record of `Write` of `record`, its counts crossed by `cross`. */
function writesCrossed<W, From, To>(
	record: IoWriteRecord<W, From>,
	cross: (result: Result<From, IoError>) => Result<To, IoError>,
): IoWriteRecord<W, To> {
	return {
		write: (writer, bytes) => cross(record.write(writer, bytes)),
		writeVectored: (writer, buffers) => cross(record.writeVectored(writer, buffers)),
		isWriteVectored: (writer) => record.isWriteVectored(writer),
		flush: (writer) => record.flush(writer),
		writeAll: (writer, bytes) => record.writeAll(writer, bytes),
		writeAllVectored: (writer, buffers) => record.writeAllVectored(writer, buffers),
		writeFmt: (writer, argumentsValue) => record.writeFmt(writer, argumentsValue),
	};
}

/** `Write` of a program that holds `usize` as a bigint, as the runtime calls it. */
export function exactWrites<W>(record: IoWriteRecord<W, bigint>): IoWriteRecord<W> {
	return writesCrossed(record, counted);
}

/** `Write` of the runtime's, as a program that holds `usize` as a bigint calls it. */
export function wideWrites<W>(record: IoWriteRecord<W>): IoWriteRecord<W, bigint> {
	return writesCrossed(record, wideCount);
}

/** `Write` of the runtime's, as a program that holds `usize` as a number calls it. */
export function numberWrites<W>(record: IoWriteRecord<W>): IoWriteRecord<W, number> {
	return writesCrossed(record, numberCount);
}
