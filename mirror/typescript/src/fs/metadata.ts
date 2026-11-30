// What `stat` says of a file, as Rust's Unix library holds it: `Metadata` of the whole of it, a
// `FileType` and `Permissions` of its mode, which is 16 bits on Darwin and 32 elsewhere, and a
// mode written as Rust's `Mode` writes it, in octal, then as `ls -l` writes it.

import { debugStruct, fieldDebugStruct, finishDebugStruct, finishNonExhaustiveDebugStruct, debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { type FmtResult, Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import { IoError } from "../io/error.ts";
import type { Clone, Debug, Hash, PartialEq } from "../lang/traits.ts";
import type { Result } from "../result/result.ts";
import { DebugBool } from "../bool/bool.ts";
import { Debug as DebugU64 } from "../num/integer/namespaces/u64.ts";
import { DebugSystemTime, SystemTime } from "../time/points.ts";
import { HOST_OS, type HostDirent, type HostStats } from "./host.ts";

/** Whether the system's `mode_t` is 16 bits, as Darwin's is. */
export const NARROW_MODE = HOST_OS === "darwin";

/** `value` as the system's `mode_t` holds it. */
export function modeOf(value: number): number {
	return NARROW_MODE ? value & 0xffff : value >>> 0;
}

const S_IFMT = 0o170000;
const S_IFDIR = 0o040000;
const S_IFCHR = 0o020000;
const S_IFBLK = 0o060000;
const S_IFREG = 0o100000;
const S_IFLNK = 0o120000;
const S_IFSOCK = 0o140000;
const S_IFIFO = 0o010000;

/** `Mode`'s `Debug`: `0o` and six octal digits, then, for a type `ls -l` names, its letter and
 * each triple of permissions in parentheses. */
export function writeMode(mode: number, formatter: Formatter): FmtResult {
	const octal = writeStrFormatter(formatter, `0o${mode.toString(8).padStart(6, "0")}`);
	if (!octal.ok) return octal;
	const kinds: Readonly<Record<number, string>> = { [S_IFDIR]: "d", [S_IFBLK]: "b", [S_IFCHR]: "c", [S_IFLNK]: "l", [S_IFIFO]: "p", [S_IFREG]: "-" };
	const kind = kinds[mode & S_IFMT];
	if (kind === undefined) return octal;
	const bit = (mask: number, letter: string) => (mode & mask ? letter : "-");
	const special = (executable: boolean, set: boolean, shown: string, hidden: string) =>
		executable ? (set ? shown : "x") : set ? hidden : "-";
	const sticky = mode & 0o1000;
	const otherExecutable = (mode & 0o001) !== 0;
	const other = kind === "d" && sticky ? (otherExecutable ? "t" : "T") : otherExecutable ? "x" : "-";
	const text =
		` (${kind}` +
		bit(0o400, "r") + bit(0o200, "w") + special((mode & 0o100) !== 0, (mode & 0o4000) !== 0, "s", "S") +
		bit(0o040, "r") + bit(0o020, "w") + special((mode & 0o010) !== 0, (mode & 0o2000) !== 0, "s", "S") +
		bit(0o004, "r") + bit(0o002, "w") + other + ")";
	return writeStrFormatter(formatter, text);
}

/** `fs::FileType`: the type bits of a mode. */
export class FileType {
	constructor(readonly mode: number) {}

	masked(): number {
		return this.mode & S_IFMT;
	}
}

/** The type a directory entry's `d_type` names, as Rust maps it to a mode; none where the stream
 * named none, `DT_UNKNOWN`, which `lstat` answers. */
export function entryType(entry: HostDirent): FileType | null {
	if (entry.isFIFO()) return new FileType(S_IFIFO);
	if (entry.isCharacterDevice()) return new FileType(S_IFCHR);
	if (entry.isDirectory()) return new FileType(S_IFDIR);
	if (entry.isBlockDevice()) return new FileType(S_IFBLK);
	if (entry.isFile()) return new FileType(S_IFREG);
	if (entry.isSymbolicLink()) return new FileType(S_IFLNK);
	if (entry.isSocket()) return new FileType(S_IFSOCK);
	return null;
}

export const isDir = (type: FileType): boolean => type.masked() === S_IFDIR;
export const isFile = (type: FileType): boolean => type.masked() === S_IFREG;
export const isSymlink = (type: FileType): boolean => type.masked() === S_IFLNK;
export const isBlockDevice = (type: FileType): boolean => type.masked() === S_IFBLK;
export const isCharDevice = (type: FileType): boolean => type.masked() === S_IFCHR;
export const isFifo = (type: FileType): boolean => type.masked() === S_IFIFO;
export const isSocket = (type: FileType): boolean => type.masked() === S_IFSOCK;

/** `fs::Permissions`: the whole of a mode, its type bits included. */
export class Permissions {
	constructor(public mode: number) {}
}

export const readonly = (permissions: Permissions): boolean => (permissions.mode & 0o222) === 0;

export function setReadonly(permissions: Permissions, value: boolean): undefined {
	permissions.mode = modeOf(value ? permissions.mode & ~0o222 : permissions.mode | 0o222);
	return undefined;
}

export const permissionsMode = (permissions: Permissions): number => permissions.mode;

export function setMode(permissions: Permissions, mode: number): undefined {
	permissions.mode = modeOf(mode);
	return undefined;
}

export const fromMode = (mode: number): Permissions => new Permissions(modeOf(mode));

/** `fs::Metadata`: what `stat` gave. */
export class Metadata {
	constructor(readonly stats: HostStats) {}

	mode(): number {
		return modeOf(Number(this.stats.mode));
	}
}

export const fileType = (metadata: Metadata): FileType => new FileType(metadata.mode());
export const permissions = (metadata: Metadata): Permissions => new Permissions(metadata.mode());
export const len = (metadata: Metadata): bigint => metadata.stats.size;
export const modified = (metadata: Metadata): Result<SystemTime, IoError> => ({ ok: true, value: new SystemTime(metadata.stats.mtimeNs) });
export const accessed = (metadata: Metadata): Result<SystemTime, IoError> => ({ ok: true, value: new SystemTime(metadata.stats.atimeNs) });

/** `created`: the birth time Darwin keeps, and elsewhere what `statx` gave of one. */
export function created(metadata: Metadata): Result<SystemTime, IoError> {
	if (NARROW_MODE || metadata.stats.birthtimeNs !== 0n) return { ok: true, value: new SystemTime(metadata.stats.birthtimeNs) };
	return {
		ok: false,
		error: new IoError({ tag: "SimpleMessage", kind: "Unsupported", message: "creation time is not available for the filesystem" }),
	};
}

const DebugMode: Debug<number> = { fmt: writeMode };

export const DebugFileType: Debug<FileType> = {
	fmt: (type, formatter) =>
		finishNonExhaustiveDebugStruct(
			fieldDebugStruct(
				fieldDebugStruct(fieldDebugStruct(debugStruct(formatter, "FileType"), "is_file", isFile(type), DebugBool), "is_dir", isDir(type), DebugBool),
				"is_symlink",
				isSymlink(type),
				DebugBool,
			),
		),
};
export const EqFileType: PartialEq<FileType> = { isEq: true, eq: (left, right) => left.masked() === right.masked() };
export const CloneFileType: Clone<FileType> = { clone: (type) => type };
export const HashFileType: Hash<FileType> = {
	hash: (type: FileType, state: Hasher) => (NARROW_MODE ? state.writeU16(type.masked()) : state.writeU32(type.masked())),
};

export const DebugPermissions: Debug<Permissions> = {
	fmt: (value, formatter) =>
		finishDebugTuple(
			fieldDebugTuple(debugTuple(formatter, "Permissions"), value.mode, {
				fmt: (mode: number, inner: Formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(inner, "FilePermissions"), "mode", mode, DebugMode)),
			}),
		),
};
export const EqPermissions: PartialEq<Permissions> = { isEq: true, eq: (left, right) => left.mode === right.mode };
export const ClonePermissions: Clone<Permissions> = { clone: (value) => new Permissions(value.mode) };

/** `Metadata`'s `Debug`: its type, permissions and length, and each time it can read. */
export const DebugMetadata: Debug<Metadata> = {
	fmt: (metadata, formatter) => {
		let built = fieldDebugStruct(debugStruct(formatter, "Metadata"), "file_type", fileType(metadata), DebugFileType);
		built = fieldDebugStruct(built, "permissions", permissions(metadata), DebugPermissions);
		built = fieldDebugStruct(built, "len", len(metadata), DebugU64);
		const times: [string, Result<SystemTime, IoError>][] = [
			["modified", modified(metadata)],
			["accessed", accessed(metadata)],
			["created", created(metadata)],
		];
		for (const [name, time] of times) {
			if (time.ok) built = fieldDebugStruct(built, name, time.value, DebugSystemTime);
		}
		return finishNonExhaustiveDebugStruct(built);
	},
};
export const CloneMetadata: Clone<Metadata> = { clone: (metadata) => new Metadata(metadata.stats) };

// `MetadataExt`: what `stat` gave of each field, as Rust widens it.
export const metadataDev = (metadata: Metadata): bigint => metadata.stats.dev;
export const metadataIno = (metadata: Metadata): bigint => metadata.stats.ino;
export const metadataMode = (metadata: Metadata): number => metadata.mode();
export const metadataNlink = (metadata: Metadata): bigint => metadata.stats.nlink;
export const metadataUid = (metadata: Metadata): number => Number(metadata.stats.uid);
export const metadataGid = (metadata: Metadata): number => Number(metadata.stats.gid);
export const metadataRdev = (metadata: Metadata): bigint => metadata.stats.rdev;
export const metadataSize = (metadata: Metadata): bigint => metadata.stats.size;
export const metadataBlksize = (metadata: Metadata): bigint => metadata.stats.blksize;
export const metadataBlocks = (metadata: Metadata): bigint => metadata.stats.blocks;

const NANOS = 1_000_000_000n;

/** The whole seconds of a time `stat` gave in nanoseconds, toward negative infinity, as
 * `st_mtime` holds them, and what is left. */
function split(nanos: bigint): [bigint, bigint] {
	const seconds = nanos >= 0n ? nanos / NANOS : -((-nanos + NANOS - 1n) / NANOS);
	return [seconds, nanos - seconds * NANOS];
}

export const metadataAtime = (metadata: Metadata): bigint => split(metadata.stats.atimeNs)[0];
export const metadataAtimeNsec = (metadata: Metadata): bigint => split(metadata.stats.atimeNs)[1];
export const metadataMtime = (metadata: Metadata): bigint => split(metadata.stats.mtimeNs)[0];
export const metadataMtimeNsec = (metadata: Metadata): bigint => split(metadata.stats.mtimeNs)[1];
export const metadataCtime = (metadata: Metadata): bigint => split(metadata.stats.ctimeNs)[0];
export const metadataCtimeNsec = (metadata: Metadata): bigint => split(metadata.stats.ctimeNs)[1];

export const metadataIsDir = (metadata: Metadata): boolean => isDir(fileType(metadata));
export const metadataIsFile = (metadata: Metadata): boolean => isFile(fileType(metadata));
export const metadataIsSymlink = (metadata: Metadata): boolean => isSymlink(fileType(metadata));
