// A `File`'s locks, `flock`'s, which its open description takes through a handle of the host's
// locks (`locks.ts`) and keeps until the last `File` of it is dropped. A host with no locks, Node's
// or a browser's, refuses each as Rust's library does on a system without `flock`.

import { IoError } from "../io/error.ts";
import { err, ok, type Result } from "../result/result.ts";
import { type File, onFile, type TryLockError } from "./file.ts";
import { hostLocks, type LockHandle } from "./locks.ts";

const S_IFMT = 0o170000;
const S_IFIFO = 0o010000;

/** What a lock refuses where the host has no locks: Rust's own error, by the call's name. */
function notSupported(call: string): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "Unsupported", message: `${call}() not supported` });
}

/** The handle `file`'s open description locks through, opened the first time it is locked, or
 * nothing where the host has no locks, or no descriptor of the pipe it is. */
function handleOf(file: File): Result<LockHandle | undefined, IoError> {
	if (file.pipe !== undefined) return ok(undefined);
	if (file.description.lock !== undefined) return ok(file.description.lock);
	const locks = hostLocks();
	if (locks === undefined) return ok(undefined);
	return onFile(file, (fs, fd) => {
		const fifo = (Number(fs.fstatSync(fd, { bigint: true }).mode) & S_IFMT) === S_IFIFO;
		const handle = locks.handle(fd, fifo);
		file.description.lock = handle;
		return handle;
	});
}

/** `lock` or `lock_shared`: waits until no other open file holds a lock that excludes it. */
function locked(file: File, exclusive: boolean, call: string): Result<undefined, IoError> {
	const handle = handleOf(file);
	if (!handle.ok) return handle;
	if (handle.value === undefined) return err(notSupported(call));
	const { value } = handle;
	return onFile(file, () => {
		value.lockSync(exclusive);
		return undefined;
	});
}

/** `try_lock` or `try_lock_shared`: the lock, or `WouldBlock` where another open file's excludes it. */
function tried(file: File, exclusive: boolean, call: string): Result<undefined, TryLockError> {
	const handle = handleOf(file);
	if (!handle.ok) return err({ tag: "Error", 0: handle.error });
	if (handle.value === undefined) return err({ tag: "Error", 0: notSupported(call) });
	const { value } = handle;
	const taken = onFile(file, () => value.tryLockSync(exclusive));
	if (!taken.ok) return err({ tag: "Error", 0: taken.error });
	return taken.value ? ok(undefined) : err({ tag: "WouldBlock" });
}

export const fileLock = (file: File): Result<undefined, IoError> => locked(file, true, "lock");
export const fileLockShared = (file: File): Result<undefined, IoError> => locked(file, false, "lock_shared");
export const fileTryLock = (file: File): Result<undefined, TryLockError> => tried(file, true, "try_lock");
export const fileTryLockShared = (file: File): Result<undefined, TryLockError> => tried(file, false, "try_lock_shared");

/** `unlock`: lets go of the lock the open file holds, which it need not hold. */
export function fileUnlock(file: File): Result<undefined, IoError> {
	if (file.description.lock === undefined) return hostLocks() === undefined || file.pipe !== undefined ? err(notSupported("unlock")) : ok(undefined);
	const { lock } = file.description;
	return onFile(file, () => {
		lock.unlockSync();
		return undefined;
	});
}
