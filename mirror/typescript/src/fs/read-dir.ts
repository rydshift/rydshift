// `fs::ReadDir` and `fs::DirEntry`: a directory's entries in the order the system's `readdir`
// gives them, `.` and `..` left out, each with the type its stream named; a stream that fails
// ends, as Rust's does on Unix, and closes once dropped.

import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { hostError } from "../env/host.ts";
import type { IoError } from "../io/error.ts";
import { Iter } from "../iter/iter.ts";
import type { Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { DebugOsStr } from "../path/display.ts";
import { type OsBytes, toOsString } from "../path/os-str.ts";
import { join } from "../path/path.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { DIR_OPTIONS, entryName, type HostDir, withPath } from "./host.ts";
import { entryType, FileType, Metadata } from "./metadata.ts";

/** `fs::DirEntry`: the directory it was read from, its name, and the type its stream named. */
export class DirEntry {
	constructor(
		readonly root: OsBytes,
		readonly name: OsBytes,
		readonly type: FileType | null,
	) {}
}

/** `fs::ReadDir`: the stream of a directory, until it ends or fails. */
export class ReadDir extends Iter<Result<DirEntry, IoError>> {
	constructor(
		public stream: HostDir | null,
		readonly root: OsBytes,
	) {
		super();
	}

	next(): Option<Result<DirEntry, IoError>> {
		const stream = this.stream;
		if (stream === null) return null;
		try {
			const entry = stream.readSync();
			if (entry === null) {
				this.drop();
				return null;
			}
			return some(ok(new DirEntry(this.root, entryName(entry.name), entryType(entry))));
		} catch (failure) {
			this.drop();
			return some(err(hostError(failure)));
		}
	}

	/** The stream closed, as `closedir` closes it, a close that fails ignored as Rust's is. */
	override drop(): undefined {
		const stream = this.stream;
		this.stream = null;
		if (stream === null) return undefined;
		try {
			stream.closeSync();
		} catch (unclosed) {
			// Rust's `Dir` drop asserts nothing of what `closedir` reports except `EBADF`.
			if (typeof unclosed === "object" && unclosed !== null && "code" in unclosed && unclosed.code === "EBADF") {
				throw unclosed;
			}
		}
		return undefined;
	}
}

/** `read_dir`: the stream of `path`, which its entries' paths are joined to. */
export function readDir(path: OsBytes): Result<ReadDir, IoError> {
	const opened = withPath(path, (fs, host) => fs.opendirSync(host, DIR_OPTIONS));
	return opened.ok ? ok(new ReadDir(opened.value, toOsString(path))) : opened;
}

export const dirEntryPath = (entry: DirEntry): OsBytes => join(entry.root, entry.name);
export const dirEntryFileName = (entry: DirEntry): OsBytes => toOsString(entry.name);

/** `DirEntry::metadata`: `lstat` of the entry, which a link is not followed past. */
export function dirEntryMetadata(entry: DirEntry): Result<Metadata, IoError> {
	return withPath(dirEntryPath(entry), (fs, host) => new Metadata(fs.lstatSync(host, { bigint: true })));
}

/** `DirEntry::file_type`: what its stream named, and `lstat`'s answer where it named none. */
export function dirEntryFileType(entry: DirEntry): Result<FileType, IoError> {
	if (entry.type !== null) return ok(entry.type);
	const metadata = dirEntryMetadata(entry);
	return metadata.ok ? ok(new FileType(metadata.value.mode())) : metadata;
}

/** `DirEntryExt::ino`: the entry's inode, which Rust reads off the stream's `d_ino` and Node's
 * stream does not name, so `lstat` gives it; an entry gone since its stream read it has none. */
export function dirEntryIno(entry: DirEntry): bigint {
	const metadata = dirEntryMetadata(entry);
	if (!metadata.ok) throw new Error("rydshift: the inode of a directory entry removed since its stream read it");
	return metadata.value.stats.ino;
}

export const DebugDirEntry: Debug<DirEntry> = {
	fmt: (entry, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "DirEntry"), dirEntryPath(entry), DebugOsStr)),
};

export const DebugReadDir: Debug<ReadDir> = {
	fmt: (read, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "ReadDir"), read.root, DebugOsStr)),
};
