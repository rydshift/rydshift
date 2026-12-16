// The file system the program reaches: Node's `fs`, which Deno gives too, each call synchronous
// as Rust's are and each path handed as its bytes; none in a browser, where every call fails as
// Rust's `unsupported()` does.

import type { IoError } from "../io/error.ts";
import type { Result } from "../result/result.ts";
import { hosted, interiorNul, unsupported } from "../env/host.ts";

/** Node's bigint `Stats`: what `stat` gives, its times in nanoseconds. */
export interface HostStats {
	readonly dev: bigint;
	readonly ino: bigint;
	readonly mode: bigint;
	readonly nlink: bigint;
	readonly uid: bigint;
	readonly gid: bigint;
	readonly rdev: bigint;
	readonly size: bigint;
	readonly blksize: bigint;
	readonly blocks: bigint;
	readonly atimeNs: bigint;
	readonly mtimeNs: bigint;
	readonly ctimeNs: bigint;
	readonly birthtimeNs: bigint;
}

/** An entry a directory stream reads: its name as bytes, or as text where the host gives text,
 * as Deno's stream does. */
export interface HostDirent {
	readonly name: Uint8Array | string;
	isFile(): boolean;
	isDirectory(): boolean;
	isSymbolicLink(): boolean;
	isBlockDevice(): boolean;
	isCharacterDevice(): boolean;
	isFIFO(): boolean;
	isSocket(): boolean;
}

/** A directory stream, read in the order the system's `readdir` gives. */
export interface HostDir {
	readSync(): HostDirent | null;
	closeSync(): void;
}

export type HostPath = string | Uint8Array;
type StatOptions = { bigint: true };
type BufferOptions = { encoding: "buffer" };
type DirOptions = { encoding: "buffer"; bufferSize: number };

/** How a directory's stream is opened: its names as bytes, read 32 entries at a time, Node's
 * default, which Deno asks to be named. */
export const DIR_OPTIONS: DirOptions = { encoding: "buffer", bufferSize: 32 };

/** An offset as the host reads it: a number where it is exact, as Deno's `node:fs` writes at the
 * kernel's offset when given a bigint, and the bigint past that. */
export function hostPosition(at: bigint | null): number | bigint | null {
	if (at === null) return null;
	return at <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(at) : at;
}

export interface HostFileSystem {
	openSync(path: HostPath, flags: number, mode: number): number;
	closeSync(fd: number): void;
	readSync(fd: number, buffer: Uint8Array, offset: number, length: number, position: number | bigint | null): number;
	writeSync(fd: number, buffer: Uint8Array, offset: number, length: number, position: number | bigint | null): number;
	fstatSync(fd: number, options: StatOptions): HostStats;
	statSync(path: HostPath, options: StatOptions): HostStats;
	existsSync(path: HostPath | URL): boolean;
	lstatSync(path: HostPath, options: StatOptions): HostStats;
	ftruncateSync(fd: number, length: number): void;
	fsyncSync(fd: number): void;
	fdatasyncSync(fd: number): void;
	fchmodSync(fd: number, mode: number): void;
	chmodSync(path: HostPath, mode: number): void;
	lchmodSync?(path: HostPath, mode: number): void;
	fchownSync(fd: number, owner: number, group: number): void;
	chownSync(path: HostPath, owner: number, group: number): void;
	lchownSync(path: HostPath, owner: number, group: number): void;
	futimesSync(fd: number, atime: number, mtime: number): void;
	utimesSync(path: HostPath, atime: number, mtime: number): void;
	lutimesSync(path: HostPath, atime: number, mtime: number): void;
	renameSync(from: HostPath, to: HostPath): void;
	copyFileSync(from: HostPath, to: HostPath): void;
	linkSync(original: HostPath, link: HostPath): void;
	symlinkSync(original: HostPath, link: HostPath): void;
	readlinkSync(path: HostPath, options: BufferOptions): Uint8Array;
	mkdirSync(path: HostPath, options: { mode: number }): void;
	rmdirSync(path: HostPath): void;
	rmSync(path: HostPath, options: { recursive: true }): void;
	unlinkSync(path: HostPath): void;
	readFileSync(path: HostPath): Uint8Array;
	opendirSync(path: HostPath, options: DirOptions): HostDir;
	realpathSync: { native(path: HostPath, options: BufferOptions): Uint8Array };
	constants: Readonly<Record<string, number>>;
}

/** Node's `Buffer`, which every host of `node:fs` takes a path's bytes as. */
interface BufferModule {
	readonly Buffer: { from(bytes: Uint8Array | readonly number[]): Uint8Array };
}

interface FileSystemProcess {
	readonly platform: string;
	getBuiltinModule?: { (name: "node:fs"): HostFileSystem; (name: "node:buffer"): BufferModule };
}

declare const Deno: { build: { os: string } } | undefined;
declare const process: FileSystemProcess | undefined;

/** The system the host runs on, by Node's name for it; Darwin's where there is none. */
export const HOST_OS = typeof Deno !== "undefined" ? Deno.build.os : typeof process !== "undefined" ? process.platform : "darwin";

/** The host's file system, where the program runs in a process that has one. */
export function hostFs(): HostFileSystem | undefined {
	return typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:fs");
}

/** `call` of the host's file system, as an `io::Result`: Rust's `unsupported()` without one. */
export function withFs<T>(call: (fs: HostFileSystem) => T): Result<T, IoError> {
	const fs = hostFs();
	if (fs === undefined) return { ok: false, error: unsupported() };
	return hosted(() => call(fs));
}

// A leading byte-order mark is part of the path, never stripped as text would strip it.
const UTF8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** The path `bytes` as the host takes it: their text where they are UTF-8, which every host takes
 * and names in its errors, and otherwise a `Buffer` of them, which Deno takes where it takes no
 * other array of bytes. */
export function hostPath(bytes: Uint8Array | readonly number[]): HostPath {
	const array = Uint8Array.from(bytes);
	try {
		return UTF8.decode(array);
	} catch (_invalid) {
		// Bytes that are not UTF-8 have no text; the host takes them as a `Buffer`.
		const module = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:buffer");
		return module === undefined ? array : module.Buffer.from(array);
	}
}

/** `call` of the path `bytes` as the host takes it, refused as `run_path_with_cstr` refuses a
 * path that holds a NUL byte. */
export function withPath<T>(bytes: readonly number[], call: (fs: HostFileSystem, path: HostPath) => T): Result<T, IoError> {
	if (bytes.includes(0)) return { ok: false, error: interiorNul() };
	return withFs((fs) => call(fs, hostPath(bytes)));
}

/** The bytes of a directory entry's name: as the host gave them, or the UTF-8 of the text it gave
 * in their place, which is all a host that names entries by text holds of them. */
export function entryName(name: Uint8Array | string): number[] {
	return Array.from(typeof name === "string" ? new TextEncoder().encode(name) : name);
}

/** The bytes of `data`, which the host gave. */
export function bytesOf(data: Uint8Array): number[] {
	return Array.from(data);
}
