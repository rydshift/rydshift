// The functions of `std::fs`, `Path`'s that ask the file system, `path::absolute` and
// `fs::DirBuilder`, each as Rust's Unix library runs it: what it opens, what it reserves, and the
// order of the calls it makes, which decides the error it gives.

import { fromRawOsError, IoError, kind, rawOsError } from "../io/error.ts";
import { appendToString, defaultReadToEnd, type TextBuffer, type TextHolding } from "../io/read/defaults.ts";
import { currentDir } from "../env/env.ts";
import { interiorNul } from "../env/host.ts";
import type { RustString } from "../string/rust-string.ts";
import { components, componentBytes, parent } from "../path/components.ts";
import { isAbsolute, isEmpty, pushPath, stripPrefix } from "../path/path.ts";
import { newOsString, type OsBytes, ofText, toOsString } from "../path/os-str.ts";
import type { Option } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { reservedExactly } from "../vec/capacity.ts";
import type { Slice } from "../vec/indexing.ts";
import { dropFile, type File, fileCreate, fileMetadata, fileOpen, fileSetPermissions, onFile, openOptionsNew, openOptionsOpen } from "./file.ts";
import { FileRead, FileWrite } from "./file-io.ts";
import { bytesOf, type HostFileSystem, type HostPath, hostPath, withFs, withPath } from "./host.ts";
import { FileType, isDir, isFile, isSymlink, Metadata, Permissions } from "./metadata.ts";
import { readDir } from "./read-dir.ts";

/** `body` of the file at `path`, opened to read, which is closed however `body` ends. */
function withOpened<T>(path: OsBytes, body: (file: File) => Result<T, IoError>): Result<T, IoError> {
	const opened = fileOpen(path);
	if (!opened.ok) return opened;
	try {
		return body(opened.value);
	} finally {
		dropFile(opened.value);
	}
}

/** The file's length, as `read` sizes its buffer by: none where its metadata cannot be read. */
function sizeOf(file: File): number | undefined {
	const metadata = fileMetadata(file);
	return metadata.ok ? Number(metadata.value.stats.size) : undefined;
}

/** `fs::read`: a vector of exactly the file's length, then read to its end. */
export function read(path: OsBytes): Result<number[], IoError> {
	return withOpened(path, (file) => {
		const size = sizeOf(file);
		const bytes = newOsString();
		reservedExactly(bytes, size ?? 0);
		const filled = defaultReadToEnd(FileRead, file, bytes, size);
		return filled.ok ? ok(bytes) : filled;
	});
}

/** `fs::read_to_string`: a string with exactly the file's length reserved, then read to its end,
 * held as the program holds its strings. */
export function readToString<T extends string | RustString>(path: OsBytes, holding: TextHolding<T>): Result<T, IoError> {
	return withOpened(path, (file) => {
		const size = sizeOf(file);
		const buffer: TextBuffer = { v: holding.empty() };
		const filled = appendToString(buffer, (bytes) => {
			reservedExactly(bytes, size ?? 0);
			return defaultReadToEnd(FileRead, file, bytes, size);
		});
		return filled.ok ? ok(holding.held(buffer.v)) : filled;
	});
}

/** `fs::write`: the file created, then the contents written whole. */
export function write(path: OsBytes, contents: Slice<number>): Result<undefined, IoError> {
	const created = fileCreate(path);
	if (!created.ok) return created;
	try {
		return FileWrite.writeAll(created.value, contents);
	} finally {
		dropFile(created.value);
	}
}

export const metadata = (path: OsBytes): Result<Metadata, IoError> =>
	withPath(path, (fs, host) => new Metadata(fs.statSync(host, { bigint: true })));
export const symlinkMetadata = (path: OsBytes): Result<Metadata, IoError> =>
	withPath(path, (fs, host) => new Metadata(fs.lstatSync(host, { bigint: true })));

/** A call of two paths, each refused first as `run_path_with_cstr` refuses one. */
function twoPaths(from: OsBytes, to: OsBytes, call: (fs: HostFileSystem, from: HostPath, to: HostPath) => void): Result<undefined, IoError> {
	if (from.includes(0) || to.includes(0)) return err(interiorNul());
	return withFs((fs) => {
		call(fs, hostPath(from), hostPath(to));
		return undefined;
	});
}

export const rename = (from: OsBytes, to: OsBytes): Result<undefined, IoError> =>
	twoPaths(from, to, (fs, source, target) => fs.renameSync(source, target));
export const hardLink = (original: OsBytes, link: OsBytes): Result<undefined, IoError> =>
	twoPaths(original, link, (fs, source, target) => fs.linkSync(source, target));
export const softLink = (original: OsBytes, link: OsBytes): Result<undefined, IoError> =>
	twoPaths(original, link, (fs, source, target) => fs.symlinkSync(source, target));
export const symlink = softLink;

/** `rename_noreplace` where the system has neither `renamex_np` nor `renameat2`, as Node names
 * neither: Rust's `link_then_unlink`, whose link refuses a target that exists, then the old name
 * unlinked. */
export function renameNoreplace(from: OsBytes, to: OsBytes): Result<undefined, IoError> {
	const linked = hardLink(from, to);
	return linked.ok ? removeFile(from) : linked;
}

/** `open_to_and_set_permissions`: the target made with the source's mode, truncated, and its
 * permissions set where it is a file. */
function openedTarget(to: OsBytes, source: Metadata): Result<File, IoError> {
	const options = openOptionsNew();
	options.mode = source.mode();
	options.write = true;
	options.create = true;
	options.truncate = true;
	const opened = openOptionsOpen(options, to);
	if (!opened.ok) return opened;
	const target = fileMetadata(opened.value);
	const set = !target.ok ? target : isFile(new FileType(target.value.mode())) ? fileSetPermissions(opened.value, new Permissions(source.mode())) : ok(undefined);
	if (set.ok) return opened;
	dropFile(opened.value);
	return set;
}

/** Every byte left of `reader` written to `writer`, as `io::copy` copies a file: how many. */
function copied(reader: File, writer: File): Result<bigint, IoError> {
	const buffer = new Uint8Array(COPY_CHUNK);
	let total = 0n;
	for (;;) {
		const read = onFile(reader, (fs, fd) => fs.readSync(fd, buffer, 0, buffer.length, null));
		if (!read.ok) return read;
		if (read.value === 0) return ok(total);
		const written = FileWrite.writeAll(writer, Array.from(buffer.subarray(0, read.value)));
		if (!written.ok) return written;
		total += BigInt(read.value);
	}
}

/** What one read of a copy takes: the stack buffer of Rust's `io::copy`. */
const COPY_CHUNK = 8 * 1024;

/** `fs::copy`: the source opened and checked to be a file, the target made with its permissions,
 * then every byte copied from the one descriptor to the other; how many. */
export function copy(from: OsBytes, to: OsBytes): Result<bigint, IoError> {
	return withOpened(from, (reader) => {
		const source = fileMetadata(reader);
		if (!source.ok) return source;
		if (!isFile(new FileType(source.value.mode()))) {
			return err(new IoError({ tag: "SimpleMessage", kind: "InvalidInput", message: "the source path is neither a regular file nor a symlink to a regular file" }));
		}
		const writer = openedTarget(to, source.value);
		if (!writer.ok) return writer;
		try {
			return copied(reader, writer.value);
		} finally {
			dropFile(writer.value);
		}
	});
}

/** `read_link`: the link's target, in a vector of exactly its room. */
export const readLink = (path: OsBytes): Result<OsBytes, IoError> =>
	withPath(path, (fs, host) => toOsString(bytesOf(fs.readlinkSync(host, { encoding: "buffer" }))));

/** `canonicalize`: `realpath`'s answer, in a vector of exactly its room. */
export const canonicalize = (path: OsBytes): Result<OsBytes, IoError> =>
	withPath(path, (fs, host) => toOsString(bytesOf(fs.realpathSync.native(host, { encoding: "buffer" }))));

/** `mkdir` of `path` with `mode`. */
function makeDir(path: OsBytes, mode: number): Result<undefined, IoError> {
	return withPath(path, (fs, host) => {
		fs.mkdirSync(host, { mode });
		return undefined;
	});
}

export const createDir = (path: OsBytes): Result<undefined, IoError> => makeDir(path, 0o777);

/** Whether `path` names a directory, as `Path::is_dir` asks. */
const namesDir = (path: OsBytes): boolean => {
	const found = metadata(path);
	return found.ok && isDir(new FileType(found.value.mode()));
};

/** `DirBuilder::create_dir_all`: each ancestor tried from the path up until one is made or is a
 * directory, then each left uncreated made from the top down. */
function createDirAllWith(path: OsBytes, mode: number): Result<undefined, IoError> {
	if (isEmpty(path) || parent(path) === null) return ok(undefined);
	const uncreated: OsBytes[] = [];
	let ancestor: OsBytes | null = toOsString(path);
	while (ancestor !== null && !isEmpty(ancestor) && parent(ancestor) !== null) {
		const made = makeDir(ancestor, mode);
		if (made.ok) break;
		if (kind(made.error) === "NotFound") {
			uncreated.push(ancestor);
			ancestor = parent(ancestor);
			continue;
		}
		if (kind(made.error) === "AlreadyExists" && namesDir(ancestor)) break;
		return made;
	}
	for (const directory of uncreated.reverse()) {
		const made = makeDir(directory, mode);
		if (!made.ok && (kind(made.error) !== "AlreadyExists" || !namesDir(directory))) return made;
	}
	return ok(undefined);
}

export const createDirAll = (path: OsBytes): Result<undefined, IoError> => createDirAllWith(path, 0o777);

export const removeDir = (path: OsBytes): Result<undefined, IoError> =>
	withPath(path, (fs, host) => {
		fs.rmdirSync(host);
		return undefined;
	});

export const removeFile = (path: OsBytes): Result<undefined, IoError> =>
	withPath(path, (fs, host) => {
		fs.unlinkSync(host);
		return undefined;
	});

export { readDir };

export const setPermissions = (path: OsBytes, permissions: Permissions): Result<undefined, IoError> =>
	withPath(path, (fs, host) => {
		fs.chmodSync(host, permissions.mode);
		return undefined;
	});

/** An owner or a group as the host takes one: -1 leaves it as it is. */
const owner = (id: Option<number>): number => id ?? -1;

/** `os::unix::fs::chown`, of what a link names. */
export const chown = (path: OsBytes, uid: Option<number>, gid: Option<number>): Result<undefined, IoError> =>
	withPath(path, (fs, host) => {
		fs.chownSync(host, owner(uid), owner(gid));
		return undefined;
	});

/** `os::unix::fs::lchown`, of a link itself. */
export const lchown = (path: OsBytes, uid: Option<number>, gid: Option<number>): Result<undefined, IoError> =>
	withPath(path, (fs, host) => {
		fs.lchownSync(host, owner(uid), owner(gid));
		return undefined;
	});

/** `os::unix::fs::fchown`, of an open descriptor. */
export function fchown(file: File, uid: Option<number>, gid: Option<number>): Result<undefined, IoError> {
	// The worker's pipe is the program's own, which it may give no one else.
	if (file.pipe !== undefined) return ok(undefined);
	return onFile(file, (fs, fd) => {
		fs.fchownSync(fd, owner(uid), owner(gid));
		return undefined;
	});
}

/** `EOPNOTSUPP` and `ELOOP` on Linux: what `fchmodat` gives a link it is told not to follow, and
 * what `open` gives one with `O_NOFOLLOW`. */
const EOPNOTSUPP_LINUX = 95;
const ELOOP_LINUX = 40;

/** `set_permissions_nofollow`: the mode of a link itself, as Darwin's `lchmod` sets one; where the
 * host has none, the path opened without following a link and its descriptor changed, so a link
 * is refused as Linux's `fchmodat` refuses one, and nothing swapped in is followed. */
export function setPermissionsNofollow(path: OsBytes, permissions: Permissions): Result<undefined, IoError> {
	const changed = withPath(path, (fs, host) => {
		if (fs.lchmodSync !== undefined) {
			fs.lchmodSync(host, permissions.mode);
			return undefined;
		}
		const fd = fs.openSync(host, (fs.constants["O_RDONLY"] ?? 0) | (fs.constants["O_NOFOLLOW"] ?? 0), 0);
		try {
			fs.fchmodSync(fd, permissions.mode);
		} finally {
			fs.closeSync(fd);
		}
		return undefined;
	});
	if (!changed.ok && rawOsError(changed.error) === ELOOP_LINUX) return err(fromRawOsError(EOPNOTSUPP_LINUX));
	return changed;
}

/** `fs::exists` and `Path::try_exists`: whether `stat` finds it, a failure but `NotFound` given. */
export function exists(path: OsBytes): Result<boolean, IoError> {
	const found = metadata(path);
	if (found.ok) return ok(true);
	return kind(found.error) === "NotFound" ? ok(false) : found;
}

export const pathExists = (path: OsBytes): boolean => metadata(path).ok;
export const pathTryExists = exists;
export const pathIsFile = (path: OsBytes): boolean => {
	const found = metadata(path);
	return found.ok && isFile(new FileType(found.value.mode()));
};
export const pathIsDir = namesDir;
export const pathIsSymlink = (path: OsBytes): boolean => {
	const found = symlinkMetadata(path);
	return found.ok && isSymlink(new FileType(found.value.mode()));
};
export const pathMetadata = metadata;
export const pathSymlinkMetadata = symlinkMetadata;
export const pathCanonicalize = canonicalize;
export const pathReadLink = readLink;
export const pathReadDir = readDir;

/** `path::absolute`: the path's components after any leading `.`, on the working directory where
 * it is relative, on `//` where it begins with exactly two; a trailing separator kept. */
export function absolute(path: OsBytes): Result<OsBytes, IoError> {
	if (isEmpty(path)) return err(new IoError({ tag: "SimpleMessage", kind: "InvalidInput", message: "cannot make an empty path absolute" }));
	const stripped = stripPrefix(path, ofText("."));
	const parts = components(stripped.ok ? stripped.value : path);
	let normalized: OsBytes;
	if (isAbsolute(path)) {
		const doubled = path[0] === 0x2f && path[1] === 0x2f && path[2] !== 0x2f;
		if (doubled) parts.next();
		normalized = doubled ? toOsString(ofText("//")) : newOsString();
	} else {
		const directory = currentDir();
		if (!directory.ok) return directory;
		normalized = directory.value;
	}
	for (const part of parts) pushPath(normalized, componentBytes(part));
	if (path[path.length - 1] === 0x2f) pushPath(normalized, []);
	return ok(normalized);
}

/** `fs::DirBuilder`: whether it makes each missing ancestor, and the mode it makes them with. */
export class DirBuilder {
	recursive = false;
	mode = 0o777;
}

export const dirBuilderNew = (): DirBuilder => new DirBuilder();

export function dirBuilderRecursive(builder: DirBuilder, recursive: boolean): DirBuilder {
	builder.recursive = recursive;
	return builder;
}

export function dirBuilderMode(builder: DirBuilder, mode: number): DirBuilder {
	builder.mode = mode;
	return builder;
}

export function dirBuilderCreate(builder: DirBuilder, path: OsBytes): Result<undefined, IoError> {
	return builder.recursive ? createDirAllWith(path, builder.mode) : makeDir(path, builder.mode);
}

