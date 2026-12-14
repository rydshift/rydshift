// The calls of an island on its files and directories, as the host's file system answers them:
// each path under the directory it is opened in, and each file's offset kept here, since Node
// reads and writes at an offset it is handed and has no `lseek`.

import { DIR_OPTIONS, entryName, type HostFileSystem, type HostStats, hostFs, hostPath, hostPosition } from "../../fs/host.ts";
import { hostProcess } from "../../env/host.ts";
import { type Answer, errnoOf, gives, hosted, refused, SUCCESS } from "./answer.ts";
import { fileCallbacks } from "./node.ts";
import { Errno, FdFlags, Filetype, FstFlags, OFlags, READ_RIGHT, SYMLINK_FOLLOW, WRITE_RIGHT } from "./protocol.ts";
import { DirectoryEntry, type Entry, FileEntry, type Table } from "./table.ts";

const SLASH = 0x2f;
/** A `dirent`: the cookie of the next, the inode, the name's length and the kind, then the name. */
const DIRENT_SIZE = 24;
const NANOSECONDS_PER_SECOND = 1_000_000_000;
/** Every right, which a descriptor of the host's has: the host refuses what its file does not allow. */
const ALL_RIGHTS = (1n << 29n) - 1n;

/** The host's file system, which the worker runs only where there is one. */
export function fileSystem(): HostFileSystem {
	const fs = hostFs();
	if (fs === undefined) throw new Error("the worker of an island's descriptors runs where there is no file system");
	return fs;
}

/** WASI's kind of a file of `mode`. */
export function filetypeOf(mode: bigint): number {
	switch (Number(mode) & 0o170000) {
		case 0o100000:
			return Filetype.REGULAR_FILE;
		case 0o040000:
			return Filetype.DIRECTORY;
		case 0o120000:
			return Filetype.SYMBOLIC_LINK;
		case 0o020000:
			return Filetype.CHARACTER_DEVICE;
		case 0o060000:
			return Filetype.BLOCK_DEVICE;
		case 0o140000:
			return Filetype.SOCKET_STREAM;
		default:
			return Filetype.UNKNOWN;
	}
}

/** The bits of a mode that are a file's type and permissions. */
const MODE = 0o177777n;

/**
 * A `filestat`: device, inode, kind, links, size and the three times, as numbers, then the
 * whole mode, which the island's C library reads where WASI's layout leaves room, and the owner,
 * group, device a special file is, block size and blocks, which it asks its thread for after.
 */
export function filestat(stats: HostStats): Answer {
	return gives([
		stats.dev, stats.ino, BigInt(filetypeOf(stats.mode)), stats.nlink, stats.size, stats.atimeNs, stats.mtimeNs, stats.ctimeNs,
		stats.mode & MODE, stats.uid, stats.gid, stats.rdev, stats.blksize, stats.blocks,
	]);
}

/** The path `path` names under the directory at `at`, as bytes. */
function under(table: Table, at: number, path: Uint8Array): Uint8Array | number {
	if (path.length === 0) return Errno.NOENT;
	const entry = table.get(at);
	if (entry === undefined) return Errno.BADF;
	if (entry.kind !== "directory") return Errno.NOTDIR;
	const base = entry.path;
	const separated = base.length > 0 && base[base.length - 1] === SLASH;
	const joined = new Uint8Array(base.length + (separated ? 0 : 1) + path.length);
	joined.set(base);
	if (!separated) joined[base.length] = SLASH;
	joined.set(path, base.length + (separated ? 0 : 1));
	return joined;
}

/** `call` on the path `path` names under `at`, as the host takes it. */
function onPath(table: Table, at: number, path: Uint8Array, call: (fs: HostFileSystem, full: string | Uint8Array, bytes: Uint8Array) => Answer): Answer {
	const full = under(table, at, path);
	if (typeof full === "number") return refused(full);
	return hosted(() => call(fileSystem(), hostPath(full), full));
}

/** The flags `path_open` is asked for, as the host's `open` takes them. */
function openFlags(fs: HostFileSystem, oflags: number, rights: bigint, fdflags: number, lookup: number): number {
	const flag = (name: string): number => fs.constants[name] ?? 0;
	const reads = (rights & READ_RIGHT) !== 0n;
	const writes = (rights & WRITE_RIGHT) !== 0n || (fdflags & FdFlags.APPEND) !== 0;
	let flags = reads && writes ? flag("O_RDWR") : writes ? flag("O_WRONLY") : flag("O_RDONLY");
	if ((oflags & OFlags.CREAT) !== 0) flags |= flag("O_CREAT");
	if ((oflags & OFlags.EXCL) !== 0) flags |= flag("O_EXCL");
	if ((oflags & OFlags.TRUNC) !== 0) flags |= flag("O_TRUNC");
	if ((oflags & OFlags.DIRECTORY) !== 0) flags |= flag("O_DIRECTORY");
	if ((fdflags & FdFlags.APPEND) !== 0) flags |= flag("O_APPEND");
	if ((fdflags & FdFlags.DSYNC) !== 0) flags |= flag("O_DSYNC");
	if ((fdflags & FdFlags.SYNC) !== 0) flags |= flag("O_SYNC");
	if ((lookup & SYMLINK_FOLLOW) === 0) flags |= flag("O_NOFOLLOW");
	return flags;
}

/** `path_open`, creating with `mode` under the host's umask where it creates. */
export function open(table: Table, at: number, path: Uint8Array, lookup: number, oflags: number, rights: bigint, fdflags: number, mode: number): Answer {
	return onPath(table, at, path, (fs, full, bytes) => {
		const fd = fs.openSync(full, openFlags(fs, oflags, rights, fdflags, lookup), mode);
		const filetype = filetypeOf(fs.fstatSync(fd, { bigint: true }).mode);
		const flags = fdflags & (FdFlags.APPEND | FdFlags.NONBLOCK | FdFlags.DSYNC | FdFlags.SYNC | FdFlags.RSYNC);
		const entry = filetype === Filetype.DIRECTORY
			? new DirectoryEntry(fd, bytes, flags, undefined)
			: new FileEntry(fd, flags, filetype === Filetype.REGULAR_FILE || filetype === Filetype.BLOCK_DEVICE, filetype);
		return gives([BigInt(table.add(entry))]);
	});
}

/** The kind of what `entry` holds, as `fd_fdstat_get` gives it. */
function kindOf(entry: Entry): number {
	switch (entry.kind) {
		case "file":
			return entry.filetype;
		case "directory":
			return Filetype.DIRECTORY;
		case "stream":
			return Filetype.SOCKET_STREAM;
		case "datagram":
			return Filetype.SOCKET_DGRAM;
		case "pair":
			return entry.pair.datagrams ? Filetype.SOCKET_DGRAM : Filetype.SOCKET_STREAM;
		case "pipe":
		case "stdio":
			return Filetype.UNKNOWN;
	}
}

/** `fd_fdstat_get`: the kind, the flags, and every right, which the host's descriptor has. */
export function fdstat(entry: Entry): Answer {
	return gives([BigInt(kindOf(entry)), BigInt(entry.flags), ALL_RIGHTS, ALL_RIGHTS]);
}

export function fileFilestat(entry: Entry): Answer {
	if (entry.kind === "file" || entry.kind === "directory") {
		const fd = entry.fd;
		return hosted(() => filestat(fileSystem().fstatSync(fd, { bigint: true })));
	}
	// A socket or a pipe has no file the host can be asked of: its kind and the mode the system
	// gives one, owned by the process, with Linux's block size.
	const host = hostProcess();
	const mode = entry.kind === "pipe" ? 0o010600n : entry.kind === "stdio" ? 0n : 0o140777n;
	return gives([0n, 0n, BigInt(kindOf(entry)), 1n, 0n, 0n, 0n, 0n, mode, BigInt(host?.getuid?.() ?? 0), BigInt(host?.getgid?.() ?? 0), 0n, 4096n, 0n]);
}

/** A size or an offset the host takes as a number, which holds every one a file can have. */
function hostNumber(value: bigint): number {
	return Number(value);
}

export function setSize(entry: FileEntry, size: bigint): Answer {
	return hosted(() => {
		fileSystem().ftruncateSync(entry.fd, hostNumber(size));
		return SUCCESS;
	});
}

/** `fd_allocate`: the file grown to hold `length` bytes from `offset`, where it is shorter. */
export function allocate(entry: FileEntry, offset: bigint, length: bigint): Answer {
	return hosted(() => {
		const fs = fileSystem();
		const end = offset + length;
		if (fs.fstatSync(entry.fd, { bigint: true }).size < end) fs.ftruncateSync(entry.fd, hostNumber(end));
		return SUCCESS;
	});
}

export function sync(entry: FileEntry | DirectoryEntry, data: boolean): Answer {
	return hosted(() => {
		if (data) fileSystem().fdatasyncSync(entry.fd);
		else fileSystem().fsyncSync(entry.fd);
		return SUCCESS;
	});
}

/** The times `flags` asks for, each in seconds, the current one where it asks for neither. */
function times(stats: HostStats, access: bigint, modify: bigint, flags: number): { access: number; modify: number } | undefined {
	if (((flags & FstFlags.ATIM) !== 0 && (flags & FstFlags.ATIM_NOW) !== 0) || ((flags & FstFlags.MTIM) !== 0 && (flags & FstFlags.MTIM_NOW) !== 0)) return undefined;
	const now = Date.now() / 1000;
	const seconds = (nanoseconds: bigint): number => Number(nanoseconds) / NANOSECONDS_PER_SECOND;
	const pick = (given: number, asNow: number, value: bigint, current: bigint): number =>
		(flags & given) !== 0 ? seconds(value) : (flags & asNow) !== 0 ? now : seconds(current);
	return {
		access: pick(FstFlags.ATIM, FstFlags.ATIM_NOW, access, stats.atimeNs),
		modify: pick(FstFlags.MTIM, FstFlags.MTIM_NOW, modify, stats.mtimeNs),
	};
}

export function setTimes(entry: FileEntry | DirectoryEntry, access: bigint, modify: bigint, flags: number): Answer {
	return hosted(() => {
		const fs = fileSystem();
		const set = times(fs.fstatSync(entry.fd, { bigint: true }), access, modify, flags);
		if (set === undefined) return refused(Errno.INVAL);
		fs.futimesSync(entry.fd, set.access, set.modify);
		return SUCCESS;
	});
}

export function pathSetTimes(table: Table, at: number, path: Uint8Array, lookup: number, access: bigint, modify: bigint, flags: number): Answer {
	return onPath(table, at, path, (fs, full) => {
		const follow = (lookup & SYMLINK_FOLLOW) !== 0;
		const stats = follow ? fs.statSync(full, { bigint: true }) : fs.lstatSync(full, { bigint: true });
		const set = times(stats, access, modify, flags);
		if (set === undefined) return refused(Errno.INVAL);
		if (follow) fs.utimesSync(full, set.access, set.modify);
		else fs.lutimesSync(full, set.access, set.modify);
		return SUCCESS;
	});
}

/** Reads up to `capacity` bytes, at `at` or at the file's offset, which then moves past them. */
export function readFile(entry: FileEntry, capacity: number, at: bigint | null): Answer {
	return hosted(() => {
		const data = new Uint8Array(capacity);
		const position = hostPosition(at ?? (entry.seekable ? entry.offset : null));
		const read = fileSystem().readSync(entry.fd, data, 0, capacity, position);
		if (at === null && entry.seekable) entry.offset += BigInt(read);
		return gives([BigInt(read)], data.subarray(0, read));
	});
}

/** Reads up to `capacity` bytes of what has no offset, such as a terminal or a FIFO, which may
 * wait: in Node's pool, not in the worker. */
export function readUnseekable(fd: number, capacity: number): Promise<Answer> {
	return new Promise((resolve, reject) => {
		const data = new Uint8Array(capacity);
		fileCallbacks().read(fd, data, 0, capacity, null, (error, read) => {
			try {
				resolve(error === null ? gives([BigInt(read)], data.subarray(0, read)) : refused(errnoOf(error)));
			} catch (failure) {
				reject(failure);
			}
		});
	});
}

/** Writes `data` to what has no offset, which may wait: in Node's pool, not in the worker. */
export function writeUnseekable(fd: number, data: Uint8Array): Promise<Answer> {
	return new Promise((resolve, reject) => {
		fileCallbacks().write(fd, data, 0, data.length, null, (error, written) => {
			try {
				resolve(error === null ? gives([BigInt(written)]) : refused(errnoOf(error)));
			} catch (failure) {
				reject(failure);
			}
		});
	});
}

/** Writes `data`, at `at`, at the end where the file appends, or at its offset, which moves. */
export function writeFile(entry: FileEntry, data: Uint8Array, at: bigint | null): Answer {
	return hosted(() => {
		const fs = fileSystem();
		const appends = at === null && (entry.flags & FdFlags.APPEND) !== 0;
		const position = appends ? null : hostPosition(at ?? (entry.seekable ? entry.offset : null));
		const written = fs.writeSync(entry.fd, data, 0, data.length, position);
		if (appends && entry.seekable) entry.offset = fs.fstatSync(entry.fd, { bigint: true }).size;
		else if (at === null && entry.seekable) entry.offset += BigInt(written);
		return gives([BigInt(written)]);
	});
}

/** `fd_seek`: the offset moved from the start, itself or the end, which must not be before the start. */
export function seek(entry: Entry, offset: bigint, whence: number): Answer {
	if (entry.kind !== "file" || !entry.seekable) return refused(Errno.SPIPE);
	return hosted(() => {
		const base = whence === 0 ? 0n : whence === 1 ? entry.offset : whence === 2 ? fileSystem().fstatSync(entry.fd, { bigint: true }).size : undefined;
		if (base === undefined) return refused(Errno.INVAL);
		const target = base + offset;
		if (target < 0n) return refused(Errno.INVAL);
		entry.offset = target;
		return gives([target]);
	});
}

/** One entry of a directory: its name, inode and kind. */
interface Listed {
	readonly name: Uint8Array;
	readonly inode: bigint;
	readonly filetype: number;
}

/** What a directory read from its first entry lists, kept for the reads that go on from a cookie. */
const listings = new WeakMap<DirectoryEntry, Listed[]>();

function listing(entry: DirectoryEntry): Listed[] {
	const fs = fileSystem();
	const self = fs.fstatSync(entry.fd, { bigint: true });
	const parent = fs.statSync(hostPath([...entry.path, SLASH, 0x2e, 0x2e]), { bigint: true });
	const listed: Listed[] = [
		{ name: Uint8Array.of(0x2e), inode: self.ino, filetype: Filetype.DIRECTORY },
		{ name: Uint8Array.of(0x2e, 0x2e), inode: parent.ino, filetype: Filetype.DIRECTORY },
	];
	const directory = fs.opendirSync(hostPath(entry.path), DIR_OPTIONS);
	try {
		for (let found = directory.readSync(); found !== null; found = directory.readSync()) {
			const name = Uint8Array.from(entryName(found.name));
			const stats = fs.lstatSync(hostPath([...entry.path, SLASH, ...name]), { bigint: true });
			listed.push({ name, inode: stats.ino, filetype: filetypeOf(stats.mode) });
		}
	} finally {
		directory.closeSync();
	}
	return listed;
}

/**
 * `fd_readdir`: the entries from the one `cookie` names, as many as `capacity` bytes hold, the
 * last cut where it does not fit, which tells the island to read on with more room.
 */
export function readdir(entry: DirectoryEntry, capacity: number, cookie: bigint): Answer {
	return hosted(() => {
		let listed = listings.get(entry);
		if (listed === undefined || cookie === 0n) {
			listed = listing(entry);
			listings.set(entry, listed);
		}
		const out = new Uint8Array(capacity);
		let used = 0;
		for (let index = Number(cookie); index < listed.length && used < capacity; index += 1) {
			const found = listed[index];
			if (found === undefined) break;
			const record = new Uint8Array(DIRENT_SIZE + found.name.length);
			const header = new DataView(record.buffer);
			header.setBigUint64(0, BigInt(index + 1), true);
			header.setBigUint64(8, found.inode, true);
			header.setUint32(16, found.name.length, true);
			header.setUint8(20, found.filetype);
			record.set(found.name, DIRENT_SIZE);
			const fits = Math.min(record.length, capacity - used);
			out.set(record.subarray(0, fits), used);
			used += fits;
		}
		return gives([BigInt(used)], out.subarray(0, used));
	});
}

/** `fd_prestat_get` and `fd_prestat_dir_name`: the name a directory opened before the island ran is given by. */
export function prestat(entry: Entry | undefined): Answer {
	if (entry === undefined || entry.kind !== "directory" || entry.preopened === undefined) return refused(Errno.BADF);
	return gives([0n, BigInt(entry.preopened.length)], entry.preopened);
}

export function pathFilestat(table: Table, at: number, path: Uint8Array, lookup: number): Answer {
	return onPath(table, at, path, (fs, full) => filestat((lookup & SYMLINK_FOLLOW) !== 0 ? fs.statSync(full, { bigint: true }) : fs.lstatSync(full, { bigint: true })));
}

/** `path_create_directory`, with `mode` under the host's umask. */
export function makeDirectory(table: Table, at: number, path: Uint8Array, mode: number): Answer {
	return onPath(table, at, path, (fs, full) => {
		fs.mkdirSync(full, { mode });
		return SUCCESS;
	});
}

export function removeDirectory(table: Table, at: number, path: Uint8Array): Answer {
	return onPath(table, at, path, (fs, full) => {
		fs.rmdirSync(full);
		return SUCCESS;
	});
}

export function unlink(table: Table, at: number, path: Uint8Array): Answer {
	return onPath(table, at, path, (fs, full) => {
		fs.unlinkSync(full);
		return SUCCESS;
	});
}

/** `call` on the paths of a rename or a link, each under its own directory. */
function onPaths(table: Table, at: number, path: Uint8Array, to: number, toPath: Uint8Array, call: (fs: HostFileSystem, from: string | Uint8Array, target: string | Uint8Array) => undefined): Answer {
	const from = under(table, at, path);
	if (typeof from === "number") return refused(from);
	const target = under(table, to, toPath);
	if (typeof target === "number") return refused(target);
	return hosted(() => {
		call(fileSystem(), hostPath(from), hostPath(target));
		return SUCCESS;
	});
}

export function rename(table: Table, at: number, path: Uint8Array, to: number, toPath: Uint8Array): Answer {
	return onPaths(table, at, path, to, toPath, (fs, from, target) => {
		fs.renameSync(from, target);
		return undefined;
	});
}

export function link(table: Table, at: number, path: Uint8Array, to: number, toPath: Uint8Array): Answer {
	return onPaths(table, at, path, to, toPath, (fs, from, target) => {
		fs.linkSync(from, target);
		return undefined;
	});
}

export function symlink(table: Table, target: Uint8Array, at: number, path: Uint8Array): Answer {
	return onPath(table, at, path, (fs, full) => {
		fs.symlinkSync(hostPath(target), full);
		return SUCCESS;
	});
}

/** `path_readlink`: as much of the link's target as `capacity` bytes hold. */
export function readlink(table: Table, at: number, path: Uint8Array, capacity: number): Answer {
	return onPath(table, at, path, (fs, full) => {
		const target = fs.readlinkSync(full, { encoding: "buffer" }).subarray(0, capacity);
		return gives([BigInt(target.length)], Uint8Array.from(target));
	});
}

/** `fchmod`: the mode of the file `entry` holds. */
export function changeMode(entry: FileEntry | DirectoryEntry, mode: number): Answer {
	return hosted(() => {
		fileSystem().fchmodSync(entry.fd, mode);
		return SUCCESS;
	});
}

/** An id of the C library's, where `-1`, all bits set, leaves the owner or group as it is. */
function idOf(id: number): number {
	return id === 0xffffffff ? -1 : id;
}

/** `fchown`: the owner and group of the file `entry` holds. */
export function changeOwner(entry: FileEntry | DirectoryEntry, owner: number, group: number): Answer {
	return hosted(() => {
		fileSystem().fchownSync(entry.fd, idOf(owner), idOf(group));
		return SUCCESS;
	});
}

/** `fchownat`: the owner and group of the file at `path`, or of a link there where `follow` is false. */
export function changePathOwner(table: Table, at: number, path: Uint8Array, owner: number, group: number, follow: boolean): Answer {
	return onPath(table, at, path, (fs, full) => {
		if (follow) fs.chownSync(full, idOf(owner), idOf(group));
		else fs.lchownSync(full, idOf(owner), idOf(group));
		return SUCCESS;
	});
}

/** `fchmodat`: the mode of the file at `path`, or of a link there where `follow` is false. */
export function changePathMode(table: Table, at: number, path: Uint8Array, mode: number, follow: boolean): Answer {
	return onPath(table, at, path, (fs, full) => {
		if (follow) fs.chmodSync(full, mode);
		// Linux sets no link's mode, and refuses to.
		else if (fs.lchmodSync === undefined) return refused(Errno.NOTSUP);
		else fs.lchmodSync(full, mode);
		return SUCCESS;
	});
}

/** Closes the host's descriptor of a file or a directory. */
/**
 * A file the program opened as the process's descriptor `fd`, opened again for the worker to pump
 * a child's stream through at the program's `offset`, which it then keeps.
 */
export function adopt(table: Table, fd: number, offset: bigint, reads: boolean, writes: boolean, append: boolean): Answer {
	return hosted(() => {
		const fs = fileSystem();
		const flag = (name: string): number => fs.constants[name] ?? 0;
		const access = reads && writes ? flag("O_RDWR") : writes ? flag("O_WRONLY") : flag("O_RDONLY");
		const opened = fs.openSync(`/dev/fd/${fd}`, access | (append ? flag("O_APPEND") : 0), 0);
		const entry = new FileEntry(opened, append ? FdFlags.APPEND : 0, true, Filetype.REGULAR_FILE);
		entry.offset = offset;
		entry.adopted = true;
		return gives([BigInt(table.add(entry))]);
	});
}

/** Closes the file where nothing else holds it: a child it is pumped to or from holds it as long. */
export function closeFile(entry: FileEntry | DirectoryEntry): Answer {
	if (entry.kind === "file") {
		entry.holders -= 1;
		if (entry.holders > 0) return SUCCESS;
	}
	return hosted(() => {
		// Its lock is the open file's, which ends with it.
		entry.lock?.close();
		fileSystem().closeSync(entry.fd);
		return SUCCESS;
	});
}

/** The directory every path of the island is under: the root, which the island's C library is given as `/`. */
export function rootDirectory(): DirectoryEntry {
	const fs = fileSystem();
	const root = Uint8Array.of(SLASH);
	const fd = fs.openSync("/", (fs.constants["O_RDONLY"] ?? 0) | (fs.constants["O_DIRECTORY"] ?? 0), 0);
	return new DirectoryEntry(fd, root, 0, root);
}
