// The calls of WASI an island makes on its files, directories, sockets and pipes, as its thread
// makes them: what they read of the island's memory is sent to the worker that holds the
// descriptors, and what the worker answers is written back. The standard streams are each
// thread's host's own (`wasi.ts`). Where there is no process, there is no file system: the island
// is given the root, and each call on it fails as unsupported.

import { buffer, bytes, place } from "../memory.ts";
import type { Answered, SystemClient } from "./client.ts";
import { STORAGE_LENGTH } from "./addresses.ts";
import { type Call, Errno, FdFlags } from "./protocol.ts";
import type { ThreadFiles } from "./thread-files.ts";

/** The most bytes one read asks the worker for, which the island reads on past. */
const LARGEST_READ = 16 * 1024 * 1024;
/** An `iovec`: where its bytes are, then how many, each 8 bytes. */
const VECTOR_STRIDE = 16;
const SIZE_BYTES = 8;
/** An `fdstat` and a `filestat`, as WASI lays them out. */
const FDSTAT_SIZE = 24;
const FILESTAT_SIZE = 64;
/** A `prestat`: its tag, then the length of the directory's name, as wide as a pointer. */
const PRESTAT_SIZE = 16;
const ROOT = Uint8Array.of(0x2f);
const FIRST = 3;
/** WASI's flags of `sock_recv`, and what the socket's `recv` is asked for by them. */
const RECV_PEEK = 1;
const RECV_WAITALL = 2;
const MSG_PEEK = 0x2;
const MSG_WAITALL = 0x100;
const SOCK_NONBLOCK = 0x4000;
/** What a file or directory is created with where the C library gave no mode, as `open` and `mkdir` default. */
const FILE_MODE = 0o666;
const DIRECTORY_MODE = 0o777;
/** Where the numbers of a `filestat` answer past WASI's own and the mode start. */
const REST_FROM = 9;

/** What the imports of a thread reach: the island's memory, the worker, and where a failure of the host goes. */
export interface Reach {
	readonly memory: () => WebAssembly.Memory;
	readonly client: () => SystemClient | undefined;
	/** Whether a descriptor is one of the standard streams, open. */
	readonly isStream: (descriptor: number) => boolean;
	readonly fail: (cause: unknown) => undefined;
}

/** Each vector of `count` at `at`: where its bytes are and how many. */
export function vectors(memory: WebAssembly.Memory, at: bigint, count: bigint): { base: number; length: number }[] {
	const start = place(at);
	const many = place(count);
	const view = new DataView(buffer(memory, start + many * VECTOR_STRIDE));
	const found: { base: number; length: number }[] = [];
	for (let index = 0; index < many; index += 1) {
		found.push({ base: place(view.getBigUint64(start + index * VECTOR_STRIDE, true)), length: place(view.getBigUint64(start + index * VECTOR_STRIDE + 8, true)) });
	}
	return found;
}

/** The bytes of `vectors`, one after another. */
export function gathered(memory: WebAssembly.Memory, parts: readonly { base: number; length: number }[]): Uint8Array {
	const total = parts.reduce((sum, part) => sum + part.length, 0);
	const out = new Uint8Array(total);
	let filled = 0;
	for (const part of parts) {
		out.set(bytes(memory, part.base, part.length), filled);
		filled += part.length;
	}
	return out;
}

/** Spreads `data` over `vectors`, in order. */
export function scattered(memory: WebAssembly.Memory, parts: readonly { base: number; length: number }[], data: Uint8Array): undefined {
	let used = 0;
	for (const part of parts) {
		if (used >= data.length) break;
		const take = Math.min(part.length, data.length - used);
		new Uint8Array(buffer(memory, part.base + take), part.base, take).set(data.subarray(used, used + take));
		used += take;
	}
	return undefined;
}

export function writeU64(memory: WebAssembly.Memory, at: bigint, value: bigint): undefined {
	const where = place(at);
	new DataView(buffer(memory, where + SIZE_BYTES)).setBigUint64(where, BigInt.asUintN(64, value), true);
	return undefined;
}

export function writeBytes(memory: WebAssembly.Memory, at: bigint, data: Uint8Array): undefined {
	const where = place(at);
	new Uint8Array(buffer(memory, where + data.length), where, data.length).set(data);
	return undefined;
}

/** The bytes of a path the island gives. */
export function pathAt(memory: WebAssembly.Memory, at: bigint, length: bigint): Uint8Array {
	return bytes(memory, place(at), place(length)).slice();
}

/**
 * Asks the worker `call`, whose answer has at most `room` bytes. With no worker, no descriptor past
 * the standard streams is open but the root. Every call on one of them fails as unsupported, but
 * for one that needs a directory, which no stream is.
 */
export function ask(reach: Reach, call: Call, room = 0): Answered {
	const client = reach.client();
	if (client !== undefined) return client.call(call, room);
	if (call.op === "prestat") return call.fd === FIRST ? { errno: Errno.SUCCESS, numbers: [0n, 1n], bytes: ROOT } : { errno: Errno.BADF, numbers: [], bytes: new Uint8Array() };
	const named = "fd" in call ? call.fd : "at" in call ? call.at : FIRST;
	if (reach.isStream(named)) return { errno: "at" in call || call.op === "readdir" ? Errno.NOTDIR : Errno.NOTSUP, numbers: [], bytes: new Uint8Array() };
	return { errno: named === FIRST || call.op === "socket" || call.op === "pipe" || call.op === "resolve" || call.op === "poll" ? Errno.NOTSUP : Errno.BADF, numbers: [], bytes: new Uint8Array() };
}

/** `body`'s error number, or `EIO` where the host failed, which the thread reports. */
export function guarded(reach: Reach, body: () => number): number {
	try {
		return body();
	} catch (error) {
		reach.fail(error);
		return Errno.IO;
	}
}

function numberOf(answered: Answered, index: number): bigint {
	return answered.numbers[index] ?? 0n;
}

/** The WASI calls on descriptors past the standard streams, and on paths, by their names. */
export function systemImports(reach: Reach, files: ThreadFiles) {
	const memory = (): WebAssembly.Memory => reach.memory();
	/** The error of `call`, which gives no more. */
	const plain = (call: Call): number => guarded(reach, () => ask(reach, call).errno);
	/** The error of `call`, its first number written at `at` where it succeeded. */
	const one = (call: Call, at: bigint): number => guarded(reach, () => {
		const answered = ask(reach, call);
		if (answered.errno === Errno.SUCCESS) writeU64(memory(), at, numberOf(answered, 0));
		return answered.errno;
	});
	const read = (fd: number, iovs: bigint, count: bigint, at: bigint | null, readAt: bigint): number => guarded(reach, () => {
		const parts = vectors(memory(), iovs, count);
		const room = Math.min(LARGEST_READ, parts.reduce((sum, part) => sum + part.length, 0));
		const answered = ask(reach, { op: "read", fd, capacity: room, at }, room);
		if (answered.errno !== Errno.SUCCESS) return answered.errno;
		scattered(memory(), parts, answered.bytes);
		writeU64(memory(), readAt, BigInt(answered.bytes.length));
		return Errno.SUCCESS;
	});
	const write = (fd: number, iovs: bigint, count: bigint, at: bigint | null, writtenAt: bigint): number =>
		one({ op: "write", fd, data: gathered(memory(), vectors(memory(), iovs, count)), at }, writtenAt);
	const filestat = (call: Call, at: bigint): number => guarded(reach, () => {
		const answered = ask(reach, call);
		files.read(answered.errno === Errno.SUCCESS ? answered.numbers.slice(REST_FROM) : undefined);
		if (answered.errno !== Errno.SUCCESS) return answered.errno;
		const where = place(at);
		const view = new DataView(buffer(memory(), where + FILESTAT_SIZE));
		// Device, inode, the kind at 16 and the whole mode at 20, then links, size and the three times.
		view.setBigUint64(where, numberOf(answered, 0), true);
		view.setBigUint64(where + 8, numberOf(answered, 1), true);
		view.setBigUint64(where + 16, 0n, true);
		view.setUint8(where + 16, Number(numberOf(answered, 2)));
		view.setUint32(where + 20, Number(numberOf(answered, 8)), true);
		for (let index = 3; index < 8; index += 1) view.setBigUint64(where + 24 + (index - 3) * SIZE_BYTES, BigInt.asUintN(64, numberOf(answered, index)), true);
		return Errno.SUCCESS;
	});
	return {
		fd_advise: (fd: number) => plain({ op: "fdstat", fd }),
		fd_allocate: (fd: number, offset: bigint, length: bigint) => plain({ op: "allocate", fd, offset, length }),
		fd_close: (fd: number) => plain({ op: "close", fd }),
		fd_datasync: (fd: number) => plain({ op: "sync", fd, data: true }),
		fd_sync: (fd: number) => plain({ op: "sync", fd, data: false }),
		fd_fdstat_get: (fd: number, at: bigint) => guarded(reach, () => {
			const answered = ask(reach, { op: "fdstat", fd });
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			const where = place(at);
			const view = new DataView(buffer(memory(), where + FDSTAT_SIZE));
			view.setUint8(where, Number(numberOf(answered, 0)));
			view.setUint16(where + 2, Number(numberOf(answered, 1)), true);
			view.setBigUint64(where + 8, numberOf(answered, 2), true);
			view.setBigUint64(where + 16, numberOf(answered, 3), true);
			return Errno.SUCCESS;
		}),
		fd_fdstat_set_flags: (fd: number, flags: number) => plain({ op: "set_flags", fd, flags }),
		fd_fdstat_set_rights: (fd: number) => plain({ op: "fdstat", fd }),
		fd_filestat_get: (fd: number, at: bigint) => filestat({ op: "filestat", fd }, at),
		fd_filestat_set_size: (fd: number, size: bigint) => plain({ op: "set_size", fd, size }),
		fd_filestat_set_times: (fd: number, access: bigint, modify: bigint, flags: number) => plain({ op: "set_times", fd, access, modify, flags }),
		fd_pread: (fd: number, iovs: bigint, count: bigint, offset: bigint, readAt: bigint) => read(fd, iovs, count, offset, readAt),
		fd_pwrite: (fd: number, iovs: bigint, count: bigint, offset: bigint, writtenAt: bigint) => write(fd, iovs, count, offset, writtenAt),
		fd_read: (fd: number, iovs: bigint, count: bigint, readAt: bigint) => read(fd, iovs, count, null, readAt),
		fd_write: (fd: number, iovs: bigint, count: bigint, writtenAt: bigint) => write(fd, iovs, count, null, writtenAt),
		fd_prestat_get: (fd: number, at: bigint) => guarded(reach, () => {
			const answered = ask(reach, { op: "prestat", fd });
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			const where = place(at);
			const view = new DataView(buffer(memory(), where + PRESTAT_SIZE));
			view.setUint8(where, 0);
			view.setBigUint64(where + 8, numberOf(answered, 1), true);
			return Errno.SUCCESS;
		}),
		fd_prestat_dir_name: (fd: number, at: bigint, length: bigint) => guarded(reach, () => {
			const answered = ask(reach, { op: "prestat", fd });
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			writeBytes(memory(), at, answered.bytes.subarray(0, place(length)));
			return Errno.SUCCESS;
		}),
		fd_readdir: (fd: number, at: bigint, length: bigint, cookie: bigint, usedAt: bigint) => guarded(reach, () => {
			const room = place(length);
			const answered = ask(reach, { op: "readdir", fd, capacity: room, cookie }, room);
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			writeBytes(memory(), at, answered.bytes);
			writeU64(memory(), usedAt, BigInt(answered.bytes.length));
			return Errno.SUCCESS;
		}),
		fd_renumber: (from: number, to: number) => plain({ op: "renumber", from, to }),
		fd_seek: (fd: number, offset: bigint, whence: number, at: bigint) => one({ op: "seek", fd, offset, whence }, at),
		fd_tell: (fd: number, at: bigint) => one({ op: "tell", fd }, at),
		path_create_directory: (fd: number, path: bigint, length: bigint) =>
			plain({ op: "mkdir", at: fd, path: pathAt(memory(), path, length), mode: files.created(DIRECTORY_MODE) }),
		path_filestat_get: (fd: number, lookup: number, path: bigint, length: bigint, at: bigint) =>
			filestat({ op: "path_filestat", at: fd, path: pathAt(memory(), path, length), lookup }, at),
		path_filestat_set_times: (fd: number, lookup: number, path: bigint, length: bigint, access: bigint, modify: bigint, flags: number) =>
			plain({ op: "path_set_times", at: fd, path: pathAt(memory(), path, length), lookup, access, modify, flags }),
		path_link: (fd: number, lookup: number, path: bigint, length: bigint, to: number, toPath: bigint, toLength: bigint) =>
			plain({ op: "link", at: fd, path: pathAt(memory(), path, length), lookup, to, toPath: pathAt(memory(), toPath, toLength) }),
		path_open: (fd: number, lookup: number, path: bigint, length: bigint, oflags: number, rights: bigint, _inheriting: bigint, fdflags: number, at: bigint) =>
			one({ op: "open", at: fd, path: pathAt(memory(), path, length), lookup, oflags, rights, fdflags, mode: files.created(FILE_MODE) }, at),
		path_readlink: (fd: number, path: bigint, length: bigint, at: bigint, capacity: bigint, usedAt: bigint) => guarded(reach, () => {
			const room = place(capacity);
			const answered = ask(reach, { op: "readlink", at: fd, path: pathAt(memory(), path, length), capacity: room }, room);
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			writeBytes(memory(), at, answered.bytes);
			writeU64(memory(), usedAt, BigInt(answered.bytes.length));
			return Errno.SUCCESS;
		}),
		path_remove_directory: (fd: number, path: bigint, length: bigint) => plain({ op: "rmdir", at: fd, path: pathAt(memory(), path, length) }),
		path_rename: (fd: number, path: bigint, length: bigint, to: number, toPath: bigint, toLength: bigint) =>
			plain({ op: "rename", at: fd, path: pathAt(memory(), path, length), to, toPath: pathAt(memory(), toPath, toLength) }),
		path_symlink: (target: bigint, targetLength: bigint, fd: number, path: bigint, length: bigint) =>
			plain({ op: "symlink", target: pathAt(memory(), target, targetLength), at: fd, path: pathAt(memory(), path, length) }),
		path_unlink_file: (fd: number, path: bigint, length: bigint) => plain({ op: "unlink", at: fd, path: pathAt(memory(), path, length) }),
		sock_accept: (fd: number, flags: number, at: bigint) => one({ op: "accept", fd, flags: (flags & FdFlags.NONBLOCK) !== 0 ? SOCK_NONBLOCK : 0 }, at),
		sock_recv: (fd: number, iovs: bigint, count: bigint, flags: number, receivedAt: bigint, flagsAt: bigint) => guarded(reach, () => {
			const parts = vectors(memory(), iovs, count);
			const room = Math.min(LARGEST_READ, parts.reduce((sum, part) => sum + part.length, 0));
			const asked = ((flags & RECV_PEEK) !== 0 ? MSG_PEEK : 0) | ((flags & RECV_WAITALL) !== 0 ? MSG_WAITALL : 0);
			const answered = ask(reach, { op: "receive", fd, capacity: room, flags: asked }, room + STORAGE_LENGTH);
			if (answered.errno !== Errno.SUCCESS) return answered.errno;
			const copied = Number(numberOf(answered, 1));
			scattered(memory(), parts, answered.bytes.subarray(0, copied));
			writeU64(memory(), receivedAt, numberOf(answered, 0));
			const where = place(flagsAt);
			new DataView(buffer(memory(), where + 2)).setUint16(where, 0, true);
			return Errno.SUCCESS;
		}),
		sock_send: (fd: number, iovs: bigint, count: bigint, _flags: number, sentAt: bigint) =>
			one({ op: "send", fd, data: gathered(memory(), vectors(memory(), iovs, count)), flags: 0, address: null }, sentAt),
		sock_shutdown: (fd: number, how: number) => plain({ op: "shutdown", fd, how }),
	};
}
