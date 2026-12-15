// What a `fs::File` and a `&File` are as a reader, a writer and a seeker, each read, write and seek
// moving the offset its open description holds, as the kernel moves a descriptor's; its times
// set; and its `Debug`, which says what Rust's says of the descriptor.

import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { DebugBool } from "../bool/bool.ts";
import { fromKind, fromRawOsError, IoError } from "../io/error.ts";
import { appendToString, defaultReadExact, defaultReadToEnd, type IoReadRecord, type SeekFrom, type SeekRecord } from "../io/read/defaults.ts";
import { defaultWriteAllVectored, gathered, scattered } from "../io/vectored.ts";
import { placedReads, placedSeeks, placedWrites } from "../io/places.ts";
import { defaultWriteAll, defaultWriteFmt, type IoWriteRecord } from "../io/write.ts";
import type { Debug } from "../lang/traits.ts";
import type { Ref } from "../lang/ref.ts";
import { Debug as DebugI32 } from "../num/integer/namespaces/i32.ts";
import type { Option } from "../option/option.ts";
import { DebugOsStr } from "../path/display.ts";
import { OS_BYTES, ofText } from "../path/os-str.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { DebugSystemTime, SystemTime } from "../time/points.ts";
import { arrayOf, length, type MutSlice, set, type Slice } from "../vec/indexing.ts";
import { tryReserve } from "../vec/room.ts";
import { type File, fileCreate, fileMetadata, fileOpen, onFile } from "./file.ts";
import { type BufReader, newBufReader } from "../io/buffered/reader.ts";
import { type BufWriter, newBufWriter } from "../io/buffered/writer.ts";
import { heldReach } from "../io/read/adapters.ts";
import type { OsBytes } from "../path/os-str.ts";
import { numberOf } from "./descriptors.ts";
import { bytesOf, HOST_OS, hostFs, hostPath, withPath } from "./host.ts";
import { NARROW_MODE } from "./metadata.ts";
import { moved, movedTo, offsetOf, position } from "./offsets.ts";

const EINVAL = 22;
const ESPIPE = 29;

function readInto(file: File, buf: MutSlice<number>): Result<number, IoError> {
	if (file.pipe !== undefined) {
		const read = file.pipe.read(length(buf));
		if (!read.ok) return read;
		read.value.forEach((byte, index) => set(buf, index, byte));
		return ok(read.value.length);
	}
	const scratch = new Uint8Array(length(buf));
	const at = position(file);
	const read = onFile(file, (fs, fd) => fs.readSync(fd, scratch, 0, scratch.length, at));
	if (!read.ok) return read;
	for (let index = 0; index < read.value; index += 1) set(buf, index, scratch[index] ?? 0);
	moved(file, read.value, at);
	return read;
}

/** A write: at the offset, or at the end where the file was opened to append, which moves the
 * offset to the end, as `O_APPEND` does. */
function writeFrom(file: File, bytes: Slice<number>): Result<number, IoError> {
	const data = Uint8Array.from(arrayOf(bytes));
	if (file.pipe !== undefined) return file.pipe.write(data);
	const append = file.description.append;
	const at = append ? null : position(file);
	const written = onFile(file, (fs, fd) => fs.writeSync(fd, data, 0, data.length, at));
	if (!written.ok) return written;
	if (append) {
		const metadata = fileMetadata(file);
		if (metadata.ok) movedTo(file, metadata.value.stats.size, true);
	} else moved(file, written.value, at);
	return written;
}

/** `buffer_capacity_required`: what is left of the file past the offset, where both are known. */
function remaining(file: File): number | undefined {
	if (file.pipe !== undefined) return undefined;
	const metadata = fileMetadata(file);
	if (!metadata.ok) return undefined;
	const offset = offsetOf(file);
	if (!offset.ok) return undefined;
	const left = metadata.value.stats.size - offset.value;
	return Number(left > 0n ? left : 0n);
}

export const FileRead: IoReadRecord<File | Ref<File>, number> = placedReads<File, number>({
	read: readInto,
	readBuf: (file, buf) => readInto(file, buf),
	readVectored: (file, buffers) => scattered(buffers, (into) => readInto(file, into)),
	isReadVectored: () => true,
	readExact: (file, buf) => defaultReadExact(FileRead, file, buf),
	readToEnd(file, buf) {
		const hint = remaining(file);
		const reserved = tryReserve(buf, hint ?? 0, OS_BYTES);
		if (!reserved.ok) return err(fromKind("OutOfMemory"));
		return defaultReadToEnd(FileRead, file, buf, hint);
	},
	readToString: (file, buf) =>
		appendToString(buf, (bytes) => {
			const hint = remaining(file);
			const reserved = tryReserve(bytes, hint ?? 0, OS_BYTES);
			if (!reserved.ok) return err(fromKind("OutOfMemory"));
			return defaultReadToEnd(FileRead, file, bytes, hint);
		}),
});

export const FileWrite: IoWriteRecord<File | Ref<File>, number> = placedWrites<File, number>({
	write: writeFrom,
	writeVectored: (file, buffers) => writeFrom(file, gathered(buffers)),
	isWriteVectored: () => true,
	flush: () => ok(undefined),
	writeAll: (file, bytes) => defaultWriteAll(FileWrite, file, bytes),
	writeAllVectored: (file, buffers) => defaultWriteAllVectored(FileWrite, file, buffers),
	writeFmt: (file, argumentsValue) => defaultWriteFmt(FileWrite, file, argumentsValue),
});

/** `lseek`: where `from` names, which must not be before the start; a file that cannot seek
 * refuses with `ESPIPE`. */
function seek(file: File, from: SeekFrom): Result<bigint, IoError> {
	if (!file.description.seekable) return err(fromRawOsError(ESPIPE));
	let target: bigint;
	if (from.tag === "Start") target = from[0];
	else if (from.tag === "Current") {
		const offset = offsetOf(file);
		if (!offset.ok) return offset;
		// A seek that moves nothing leaves the file where a child may be moving it.
		if (from[0] === 0n) return offset;
		target = offset.value + from[0];
	} else {
		const metadata = fileMetadata(file);
		if (!metadata.ok) return metadata;
		target = metadata.value.stats.size + from[0];
	}
	if (target < 0n) return err(fromRawOsError(EINVAL));
	movedTo(file, target, false);
	return ok(target);
}

export const FileSeek: SeekRecord<File | Ref<File>> = placedSeeks<File, bigint>({
	seek,
	rewind(file) {
		const moved = seek(file, { tag: "Start", 0: 0n });
		return moved.ok ? ok(undefined) : moved;
	},
	streamPosition: (file) => seek(file, { tag: "Current", 0: 0n }),
	seekRelative(file, offset) {
		const moved = seek(file, { tag: "Current", 0: offset });
		return moved.ok ? ok(undefined) : moved;
	},
});

/** `fs::FileTimes`: the access and modification times to set, and on Darwin the creation time. */
export class FileTimes {
	constructor(
		readonly accessed: Option<SystemTime>,
		readonly modified: Option<SystemTime>,
	) {}
}

export const fileTimesNew = (): FileTimes => new FileTimes(null, null);
export const fileTimesSetAccessed = (times: FileTimes, accessed: SystemTime): FileTimes => new FileTimes(accessed, times.modified);
export const fileTimesSetModified = (times: FileTimes, modified: SystemTime): FileTimes => new FileTimes(times.accessed, modified);

/** Seconds since the epoch, as the host takes a time. */
function seconds(time: SystemTime): number {
	return Number(time.unixNanos) / 1e9;
}

/** `File::set_times`: each time set, and one left out kept as the file has it. */
export function fileSetTimes(file: File, times: FileTimes): Result<undefined, IoError> {
	if (file.pipe !== undefined) return ok(undefined);
	const metadata = fileMetadata(file);
	if (!metadata.ok) return metadata;
	const accessed = times.accessed ?? new SystemTime(metadata.value.stats.atimeNs);
	const modified = times.modified ?? new SystemTime(metadata.value.stats.mtimeNs);
	return onFile(file, (fs, fd) => {
		fs.futimesSync(fd, seconds(accessed), seconds(modified));
		return undefined;
	});
}

export const fileSetModified = (file: File, modified: SystemTime): Result<undefined, IoError> =>
	fileSetTimes(file, new FileTimes(null, modified));

/** The path the system says a descriptor reaches, its links followed, as `F_GETPATH` gives it. */
function descriptorPath(file: File): number[] | undefined {
	if (file.pipe !== undefined) return HOST_OS === "linux" ? ofText(`pipe:[${file.pipe.fd}]`) : undefined;
	const fs = hostFs();
	if (fs === undefined) return undefined;
	try {
		return bytesOf(fs.realpathSync.native(hostPath(file.path), { encoding: "buffer" }));
	} catch (_unfound) {
		// Rust's `debug_path_fd` leaves out a path `F_GETPATH` cannot give, and says nothing.
		return undefined;
	}
}

/** `File { fd, path, read, write }`, as `debug_path_fd` writes it; a path it cannot find, left out. */
export const DebugFile: Debug<File> = {
	fmt: (file, formatter: Formatter) => {
		let built = fieldDebugStruct(debugStruct(formatter, "File"), "fd", numberOf(file), DebugI32);
		const path = descriptorPath(file);
		if (path !== undefined) built = fieldDebugStruct(built, "path", path, DebugOsStr);
		built = fieldDebugStruct(built, "read", file.readable, DebugBool);
		return finishDebugStruct(fieldDebugStruct(built, "write", file.writable, DebugBool));
	},
};

const DebugOptionalTime: Debug<Option<SystemTime>> = {
	fmt: (time, formatter) =>
		time === null ? formatter.sink.writeStr("None") : finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Some"), time, DebugSystemTime)),
};

/** `FileTimes(FileTimes { accessed, modified, created })`: the library's tuple of the system's,
 * which keeps a creation time on Darwin, never set here. */
export const DebugFileTimes: Debug<FileTimes> = {
	fmt: (times, formatter) =>
		finishDebugTuple(
			fieldDebugTuple(debugTuple(formatter, "FileTimes"), times, {
				fmt: (held: FileTimes, inner: Formatter) => {
					let built = fieldDebugStruct(debugStruct(inner, "FileTimes"), "accessed", held.accessed, DebugOptionalTime);
					built = fieldDebugStruct(built, "modified", held.modified, DebugOptionalTime);
					return finishDebugStruct(NARROW_MODE ? fieldDebugStruct(built, "created", null, DebugOptionalTime) : built);
				},
			}),
		),
};

/** `File::open_buffered`: a reader of the opened file, through a buffer made first. */
export function fileOpenBuffered(path: OsBytes): Result<BufReader<File>, IoError> {
	const opened = fileOpen(path);
	return opened.ok ? ok(newBufReader(opened.value)) : opened;
}

/** `File::create_buffered`: a writer of the created file, through a buffer. */
export function fileCreateBuffered(path: OsBytes): Result<BufWriter<File>, IoError> {
	const created = fileCreate(path);
	return created.ok ? ok(newBufWriter(created.value, FileWrite, heldReach)) : created;
}

/** `fs::set_times` and `set_times_nofollow`: each time set of the file at `path`, followed past a
 * link or not, and one left out kept as the file has it. */
function setPathTimes(path: OsBytes, times: FileTimes, follow: boolean): Result<undefined, IoError> {
	return withPath(path, (fs, host) => {
		const stats = follow ? fs.statSync(host, { bigint: true }) : fs.lstatSync(host, { bigint: true });
		const accessed = seconds(times.accessed ?? new SystemTime(stats.atimeNs));
		const modified = seconds(times.modified ?? new SystemTime(stats.mtimeNs));
		if (follow) fs.utimesSync(host, accessed, modified);
		else fs.lutimesSync(host, accessed, modified);
		return undefined;
	});
}

export const setTimes = (path: OsBytes, times: FileTimes): Result<undefined, IoError> => setPathTimes(path, times, true);
export const setTimesNofollow = (path: OsBytes, times: FileTimes): Result<undefined, IoError> => setPathTimes(path, times, false);

/** A `FileTimes` holds its times, which nothing changes in place: a copy is itself. */
export const CloneFileTimes = { clone: (times: FileTimes): FileTimes => times };
export const DefaultFileTimes = { default: fileTimesNew };
