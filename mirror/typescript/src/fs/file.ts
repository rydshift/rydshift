// `fs::File` and `fs::OpenOptions` as Rust's Unix library opens and reads a file. Node's `fs` has
// no `lseek`, so the offset two handles of one open file share, as a duplicated descriptor shares
// the kernel's open description, is held here, moved by each read, write and seek (`offsets.ts`),
// and so is the handle its locks are taken through (`file-locks.ts`).

import { IoError, textError } from "../io/error.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import type { OsBytes } from "../path/os-str.ts";
import { type HostFileSystem, withFs, withPath } from "./host.ts";
import type { LockHandle } from "./locks.ts";
import { Metadata, type Permissions } from "./metadata.ts";
import type { PumpedOffset } from "./offsets.ts";

/** What the handles of one open file share. */
export class Description {
	offset = 0n;
	/** Where the kernel has the open file; none once a child was handed it, which moves it too, and
	 * the file is then where the kernel has it. */
	kernel: bigint | undefined = 0n;
	/** The offset's keeper where the file is pumped to or from a child. */
	pumped: PumpedOffset | undefined = undefined;
	/** The handle the open file is locked through, once it is, which its last `File` closes. */
	lock: LockHandle | undefined = undefined;
	/** How many `File`s hold it open. */
	holders = 1;

	constructor(readonly append: boolean, readonly seekable: boolean) {}
}

/** `fs::File`: an open descriptor, the path it was opened at, and how it may be used. */
export class File {
	open = true;

	constructor(
		readonly fd: number,
		readonly description: Description,
		readonly path: OsBytes,
		readonly readable: boolean,
		readonly writable: boolean,
	) {}
}

/** `fs::OpenOptions`, as `OpenOptions::new` makes it. */
export class OpenOptions {
	read = false;
	write = false;
	append = false;
	truncate = false;
	create = false;
	createNew = false;
	customFlags = 0;
	mode = 0o666;
}

export const openOptionsNew = (): OpenOptions => new OpenOptions();

/** A setter of `OpenOptions`, which gives the options back, as `&mut Self`. */
type Setter = (options: OpenOptions, value: boolean) => OpenOptions;

function setter(key: "read" | "write" | "append" | "truncate" | "create" | "createNew"): Setter {
	return (options, value) => {
		options[key] = value;
		return options;
	};
}

export const openOptionsRead: Setter = setter("read");
export const openOptionsWrite: Setter = setter("write");
export const openOptionsAppend: Setter = setter("append");
export const openOptionsTruncate: Setter = setter("truncate");
export const openOptionsCreate: Setter = setter("create");
export const openOptionsCreateNew: Setter = setter("createNew");

export function openOptionsMode(options: OpenOptions, mode: number): OpenOptions {
	options.mode = mode;
	return options;
}

export function openOptionsCustomFlags(options: OpenOptions, flags: number): OpenOptions {
	options.customFlags = flags;
	return options;
}

const NEEDS_WRITE = "creating or truncating a file requires write or append access";

/** `get_access_mode`. */
function accessMode(options: OpenOptions, constants: Readonly<Record<string, number>>): Result<number, IoError> {
	const flag = (name: string) => constants[name] ?? 0;
	if (options.append) return ok((options.read ? flag("O_RDWR") : flag("O_WRONLY")) | flag("O_APPEND"));
	if (options.read && options.write) return ok(flag("O_RDWR"));
	if (options.read) return ok(flag("O_RDONLY"));
	if (options.write) return ok(flag("O_WRONLY"));
	const creates = options.create || options.createNew || options.truncate;
	return err(textError("InvalidInput", creates ? NEEDS_WRITE : "must specify at least one of read, write, or append access"));
}

/** `get_creation_mode`. */
function creationMode(options: OpenOptions, constants: Readonly<Record<string, number>>): Result<number, IoError> {
	const flag = (name: string) => constants[name] ?? 0;
	if (!options.write && !options.append && (options.truncate || options.create || options.createNew)) {
		return err(textError("InvalidInput", NEEDS_WRITE));
	}
	if (options.append && options.truncate && !options.createNew) {
		return err(textError("InvalidInput", "append and truncate cannot both be enabled"));
	}
	if (options.createNew) return ok(flag("O_CREAT") | flag("O_EXCL"));
	return ok((options.create ? flag("O_CREAT") : 0) | (options.truncate ? flag("O_TRUNC") : 0));
}

/** `OpenOptions::open`: the flags built as Rust builds them, then `open`. */
export function openOptionsOpen(options: OpenOptions, path: OsBytes): Result<File, IoError> {
	const constants = withFs((fs) => fs.constants);
	if (!constants.ok) return constants;
	const access = accessMode(options, constants.value);
	if (!access.ok) return access;
	const creation = creationMode(options, constants.value);
	if (!creation.ok) return creation;
	const accessMask = constants.value["O_ACCMODE"] ?? 3;
	const flags = access.value | creation.value | (options.customFlags & ~accessMask);
	const opened = withPath(path, (fs, host) => {
		const fd = fs.openSync(host, flags, options.mode);
		const stats = fs.fstatSync(fd, { bigint: true });
		const kind = Number(stats.mode) & 0o170000;
		return { fd, seekable: kind === 0o100000 || kind === 0o060000 };
	});
	if (!opened.ok) return opened;
	const readable = options.read;
	const writable = options.write || options.append;
	const description = new Description(options.append, opened.value.seekable);
	return ok(new File(opened.value.fd, description, path.slice(), readable, writable));
}

export function fileOpen(path: OsBytes): Result<File, IoError> {
	return openOptionsOpen(openOptionsRead(openOptionsNew(), true), path);
}

export function fileCreate(path: OsBytes): Result<File, IoError> {
	const options = openOptionsNew();
	options.write = true;
	options.create = true;
	options.truncate = true;
	return openOptionsOpen(options, path);
}

export function fileCreateNew(path: OsBytes): Result<File, IoError> {
	const options = openOptionsNew();
	options.read = true;
	options.write = true;
	options.createNew = true;
	return openOptionsOpen(options, path);
}

export const fileOptions = openOptionsNew;

/** `call` of the host's file system on `file`'s descriptor. */
export function onFile<T>(file: File, call: (fs: HostFileSystem, fd: number) => T): Result<T, IoError> {
	return withFs((fs) => call(fs, file.fd));
}

/** The drop of a file: its descriptor closed, a close that fails ignored, as Rust's `FileDesc`
 * ignores it. */
export function dropFile(file: File): undefined {
	if (!file.open) return undefined;
	file.open = false;
	file.description.holders -= 1;
	if (file.description.holders > 0) return undefined;
	// Rust's `OwnedFd` drop ignores what `close` reports, and writes nothing of it.
	onFile(file, (fs, fd) => fs.closeSync(fd));
	file.description.lock?.close();
	file.description.pumped?.close();
	return undefined;
}

export function fileSyncAll(file: File): Result<undefined, IoError> {
	return onFile(file, (fs, fd) => {
		fs.fsyncSync(fd);
		return undefined;
	});
}

export function fileSyncData(file: File): Result<undefined, IoError> {
	return onFile(file, (fs, fd) => {
		fs.fdatasyncSync(fd);
		return undefined;
	});
}

export function fileSetLen(file: File, size: bigint): Result<undefined, IoError> {
	return onFile(file, (fs, fd) => {
		fs.ftruncateSync(fd, Number(size));
		return undefined;
	});
}

export function fileMetadata(file: File): Result<Metadata, IoError> {
	return onFile(file, (fs, fd) => new Metadata(fs.fstatSync(fd, { bigint: true })));
}

/** `try_clone`: a second handle of the same open file. The host has no `dup`, and a descriptor it
 * opened again would have an offset of its own, so the handles share the one descriptor. */
export function fileTryClone(file: File): Result<File, IoError> {
	file.description.holders += 1;
	return ok(new File(file.fd, file.description, file.path, file.readable, file.writable));
}

export function fileSetPermissions(file: File, permissions: Permissions): Result<undefined, IoError> {
	return onFile(file, (fs, fd) => {
		fs.fchmodSync(fd, permissions.mode);
		return undefined;
	});
}

/** `fs::TryLockError`: a failure, or a lock another holds. */
export type TryLockError = { readonly tag: "Error"; readonly 0: IoError } | { readonly tag: "WouldBlock" };
