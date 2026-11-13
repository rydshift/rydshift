// The records of reading, seeking and writing as they cross between the runtime, which counts in
// numbers and seeks in bigints, and a program that holds `usize` or `u64` otherwise: a record of the
// program's is counted as the runtime counts where the runtime calls it, and one of the runtime's
// as the program holds its integers where the program calls it. A count of the program's past
// 2^53 is one past any length, which is all the runtime asks of it.

import { narrowCountHybrid } from "../num/integer/crossing.ts";
import type { Result } from "../result/index.ts";
import { ok } from "../result/result.ts";
import type { IoError } from "./error.ts";
import type { BufReadRecord, IoReadRecord, SeekFrom, SeekRecord } from "./read/defaults.ts";
import type { IoWriteRecord } from "./write.ts";

/** Whether what the program gave is already a count the runtime takes. */
function isCounted(result: Result<number | bigint, IoError>): result is Result<number, IoError> {
	return !result.ok || typeof result.value === "number";
}

/** A count the program gives, as the runtime counts. */
function counted(result: Result<number | bigint, IoError>): Result<number, IoError> {
	if (isCounted(result)) return result;
	return result.ok ? ok(narrowCountHybrid(result.value)) : result;
}

/** A count the runtime gives, as a program that holds `usize` as a bigint holds it. */
export function wideCount(result: Result<number, IoError>): Result<bigint, IoError> {
	return result.ok ? ok(BigInt(result.value)) : result;
}

/** A position the runtime gives, as a program that holds `u64` as a number holds it. */
export function heldPosition(result: Result<bigint, IoError>): Result<number, IoError> {
	return result.ok ? ok(Number(result.value)) : result;
}

/** A position a program that holds `u64` as a number gives, as the runtime holds it. */
function widePosition(result: Result<number, IoError>): Result<bigint, IoError> {
	return result.ok ? ok(BigInt(result.value)) : result;
}

/** `Read` of the program's, as the runtime calls it. */
export function exactReads<R>(record: IoReadRecord<R, number | bigint>): IoReadRecord<R> {
	return {
		read: (reader, buf) => counted(record.read(reader, buf)),
		readBuf: (reader, buf, cursor) => counted(record.readBuf(reader, buf, cursor)),
		readVectored: (reader, buffers) => counted(record.readVectored(reader, buffers)),
		isReadVectored: (reader) => record.isReadVectored(reader),
		readExact: (reader, buf) => record.readExact(reader, buf),
		readToEnd: (reader, buf) => counted(record.readToEnd(reader, buf)),
		readToString: (reader, buf) => counted(record.readToString(reader, buf)),
	};
}

/** `Read` of the runtime's, as a program that holds `usize` as a bigint calls it. */
export function wideReads<R>(record: IoReadRecord<R>): IoReadRecord<R, bigint> {
	return {
		read: (reader, buf) => wideCount(record.read(reader, buf)),
		readBuf: (reader, buf, cursor) => wideCount(record.readBuf(reader, buf, cursor)),
		readVectored: (reader, buffers) => wideCount(record.readVectored(reader, buffers)),
		isReadVectored: (reader) => record.isReadVectored(reader),
		readExact: (reader, buf) => record.readExact(reader, buf),
		readToEnd: (reader, buf) => wideCount(record.readToEnd(reader, buf)),
		readToString: (reader, buf) => wideCount(record.readToString(reader, buf)),
	};
}

/** `BufRead` of the program's, as the runtime calls it, handing `consume` its count as the program
 * holds one by `held`. */
export function exactBufReads<R>(
	record: BufReadRecord<R, number | bigint>,
	held: (count: number) => number | bigint,
): BufReadRecord<R> {
	return {
		fillBuf: (reader) => record.fillBuf(reader),
		consume: (reader, amount) => record.consume(reader, held(amount)),
		readUntil: (reader, byte, buf) => counted(record.readUntil(reader, byte, buf)),
		skipUntil: (reader, byte) => counted(record.skipUntil(reader, byte)),
		readLine: (reader, buf) => counted(record.readLine(reader, buf)),
	};
}

/** `BufRead` of the runtime's, as a program that holds `usize` as a bigint, or as a number or a
 * bigint past 2^53, calls it. */
export function heldBufReads<R>(record: BufReadRecord<R>, wide: boolean): BufReadRecord<R, number | bigint> {
	const held = (result: Result<number, IoError>) => (wide ? wideCount(result) : result);
	return {
		fillBuf: (reader) => record.fillBuf(reader),
		consume: (reader, amount) => record.consume(reader, narrowCountHybrid(amount)),
		readUntil: (reader, byte, buf) => held(record.readUntil(reader, byte, buf)),
		skipUntil: (reader, byte) => held(record.skipUntil(reader, byte)),
		readLine: (reader, buf) => held(record.readLine(reader, buf)),
	};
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

/** `Write` of the program's, as the runtime calls it. */
export function exactWrites<W>(record: IoWriteRecord<W, number | bigint>): IoWriteRecord<W> {
	return {
		write: (writer, bytes) => counted(record.write(writer, bytes)),
		writeVectored: (writer, buffers) => counted(record.writeVectored(writer, buffers)),
		isWriteVectored: (writer) => record.isWriteVectored(writer),
		flush: (writer) => record.flush(writer),
		writeAll: (writer, bytes) => record.writeAll(writer, bytes),
		writeAllVectored: (writer, buffers) => record.writeAllVectored(writer, buffers),
		writeFmt: (writer, argumentsValue) => record.writeFmt(writer, argumentsValue),
	};
}

/** `Write` of the runtime's, as a program that holds `usize` as a bigint calls it. */
export function wideWrites<W>(record: IoWriteRecord<W>): IoWriteRecord<W, bigint> {
	return {
		write: (writer, bytes) => wideCount(record.write(writer, bytes)),
		writeVectored: (writer, buffers) => wideCount(record.writeVectored(writer, buffers)),
		isWriteVectored: (writer) => record.isWriteVectored(writer),
		flush: (writer) => record.flush(writer),
		writeAll: (writer, bytes) => record.writeAll(writer, bytes),
		writeAllVectored: (writer, buffers) => record.writeAllVectored(writer, buffers),
		writeFmt: (writer, argumentsValue) => record.writeFmt(writer, argumentsValue),
	};
}
