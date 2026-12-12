// `flock` of an island's descriptors: the host's lock on the open file an entry is, taken through
// a handle the entry keeps and closes with it, so its duplicates share the lock as they share the
// open file. A lock that waits waits off the worker, which every thread of the island needs.

import { hostLocks, LOCK_EX, LOCK_NB, LOCK_SH, LOCK_UN } from "../../fs/locks.ts";
import { type Answer, errnoOf, refused, SUCCESS } from "./answer.ts";
import { fileSystem } from "./files.ts";
import { Errno } from "./protocol.ts";
import type { DirectoryEntry, Entry, FileEntry } from "./table.ts";

const S_IFMT = 0o170000;
const S_IFIFO = 0o010000;

/** `flock` of `entry` with `operation`: Linux's operations, and its refusal of any other. */
export async function lockEntry(entry: Entry, operation: number): Promise<Answer> {
	const kind = operation & ~LOCK_NB;
	if (kind !== LOCK_SH && kind !== LOCK_EX && kind !== LOCK_UN) return refused(Errno.INVAL);
	// A socket, a pipe or a standard stream is no file the host can open again to lock.
	if (entry.kind !== "file" && entry.kind !== "directory") return refused(Errno.NOTSUP);
	try {
		if (kind === LOCK_UN) {
			entry.lock?.unlockSync();
			return SUCCESS;
		}
		const handle = locked(entry);
		if (handle === undefined) return refused(Errno.NOTSUP);
		const exclusive = kind === LOCK_EX;
		if ((operation & LOCK_NB) !== 0) return handle.tryLockSync(exclusive) ? SUCCESS : refused(Errno.AGAIN);
		await handle.lock(exclusive);
		return SUCCESS;
	} catch (error) {
		return refused(errnoOf(error));
	}
}

/** The handle `entry` locks through, opened the first time it is locked, where the host has locks. */
function locked(entry: FileEntry | DirectoryEntry): FileEntry["lock"] {
	if (entry.lock !== undefined) return entry.lock;
	const locks = hostLocks();
	if (locks === undefined) return undefined;
	const fifo = (Number(fileSystem().fstatSync(entry.fd, { bigint: true }).mode) & S_IFMT) === S_IFIFO;
	entry.lock = locks.handle(entry.fd, fifo);
	return entry.lock;
}
