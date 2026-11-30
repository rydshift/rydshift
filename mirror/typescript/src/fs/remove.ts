// `fs::remove_dir_all` as Rust's Unix library removes a tree. Where the host reaches a directory
// through its descriptor, as Linux's `/proc/self/fd` does, each directory is opened without
// following a link and what it holds is removed through it, as Rust's `openat` and `unlinkat`
// do. Node names no `openat`, so elsewhere the root is checked as Rust checks it and the tree
// below it removed by the host's own recursive removal, which works by descriptor and follows
// no link it meets: Deno's is Rust's `remove_dir_all`.

import { fromRawOsError, type IoError } from "../io/error.ts";
import type { OsBytes } from "../path/os-str.ts";
import type { Result } from "../result/result.ts";
import { err } from "../result/result.ts";
import { removeFile, symlinkMetadata } from "./functions.ts";
import { DIR_OPTIONS, entryName, HOST_OS, type HostDirent, type HostFileSystem, type HostPath, hostPath, withPath } from "./host.ts";
import { FileType, isDir, isSymlink } from "./metadata.ts";

const ENOENT = 2;
const ENOTDIR = 20;
const ELOOP_LINUX = 40;

/** Whether a path through `/proc/self/fd/N` reaches the directory descriptor `N` holds. */
const DESCRIPTOR_PATHS = HOST_OS === "linux";

/** The system's error number of what the host threw; anything else thrown again. */
function errnoOf(failure: unknown): number {
	const number = typeof failure === "object" && failure !== null && "errno" in failure ? failure.errno : undefined;
	if (typeof number !== "number") throw failure;
	return Math.abs(number);
}

/** `name` as the host reaches it from the directory `parent` holds, or as it is from the root. */
function at(parent: number | null, name: readonly number[]): HostPath {
	if (parent === null) return hostPath(name);
	return hostPath([...new TextEncoder().encode(`/proc/self/fd/${parent}/`), ...name]);
}

/** Whether an entry is a directory, as its `d_type` says; unknown where its stream named none. */
function namedDir(entry: HostDirent): boolean | null {
	if (entry.isDirectory()) return true;
	const named = entry.isFile() || entry.isSymbolicLink() || entry.isFIFO() || entry.isSocket() || entry.isBlockDevice() || entry.isCharacterDevice();
	return named ? false : null;
}

/** `remove_dir_all_recursive`: `name` opened as a directory that is no link, or unlinked from
 * `parent` where it is none; what it holds removed, a child already gone passed over; then it. */
function removeTree(fs: HostFileSystem, parent: number | null, name: readonly number[]): undefined {
	const flags = (fs.constants["O_RDONLY"] ?? 0) | (fs.constants["O_NOFOLLOW"] ?? 0) | (fs.constants["O_DIRECTORY"] ?? 0) | (fs.constants["O_CLOEXEC"] ?? 0);
	let fd: number;
	try {
		fd = fs.openSync(at(parent, name), flags, 0);
	} catch (failure) {
		const code = errnoOf(failure);
		if ((code === ENOTDIR || code === ELOOP_LINUX) && parent !== null) {
			fs.unlinkSync(at(parent, name));
			return undefined;
		}
		throw failure;
	}
	try {
		const stream = fs.opendirSync(hostPath(new TextEncoder().encode(`/proc/self/fd/${fd}`)), DIR_OPTIONS);
		try {
			for (let entry = stream.readSync(); entry !== null; entry = stream.readSync()) {
				try {
					const child = entryName(entry.name);
					if (namedDir(entry) === false) fs.unlinkSync(at(fd, child));
					else removeTree(fs, fd, child);
				} catch (failure) {
					if (errnoOf(failure) !== ENOENT) throw failure;
				}
			}
		} finally {
			stream.closeSync();
		}
	} finally {
		fs.closeSync(fd);
	}
	try {
		fs.rmdirSync(at(parent, name));
	} catch (failure) {
		if (errnoOf(failure) !== ENOENT) throw failure;
	}
	return undefined;
}

/** `remove_dir_all`: a link removed itself, and a directory with all it holds. */
export function removeDirAll(path: OsBytes): Result<undefined, IoError> {
	const found = symlinkMetadata(path);
	if (!found.ok) return found;
	const type = new FileType(found.value.mode());
	if (isSymlink(type)) return removeFile(path);
	if (DESCRIPTOR_PATHS) return withPath(path, (fs) => removeTree(fs, null, path));
	if (!isDir(type)) return err(fromRawOsError(ENOTDIR));
	return withPath(path, (fs, host) => {
		fs.rmSync(host, { recursive: true });
		return undefined;
	});
}
