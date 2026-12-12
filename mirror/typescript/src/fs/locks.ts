// `flock`, which Deno's files take and Node's take none of. A lock is taken through a handle Deno
// opens at `/dev/fd/N` on the file the descriptor `N` is open on, kept for as long as that open
// file is, so locks taken through it are the open file's as `flock`'s are: another open of the
// file, in this process or another, sees them.

/** A handle on a file that takes `flock`'s locks: Deno's `FsFile`. */
export interface LockHandle {
	lock(exclusive: boolean): Promise<void>;
	lockSync(exclusive: boolean): void;
	tryLockSync(exclusive: boolean): boolean;
	unlockSync(): void;
	close(): void;
}

/** Deno's way of opening a file, which its handles are made by. */
interface Opener {
	openSync(path: string, options: { read: boolean; write: boolean }): unknown;
}

function isOpener(value: unknown): value is Opener {
	return typeof value === "object" && value !== null && "openSync" in value && typeof value.openSync === "function";
}

function isLockHandle(value: unknown): value is LockHandle {
	return (
		typeof value === "object" &&
		value !== null &&
		"lock" in value &&
		typeof value.lock === "function" &&
		"lockSync" in value &&
		typeof value.lockSync === "function" &&
		"tryLockSync" in value &&
		typeof value.tryLockSync === "function" &&
		"unlockSync" in value &&
		typeof value.unlockSync === "function" &&
		"close" in value &&
		typeof value.close === "function"
	);
}

/** How a lock is taken on a file the host opened, by its descriptor. */
export interface HostLocks {
	/**
	 * A handle that locks the file `fd` is open on. A FIFO is opened to read and write, which does
	 * not wait for its other end; anything else to read, or to write where it cannot be read.
	 */
	handle(fd: number, fifo: boolean): LockHandle;
}

/** The host's locks, where it has them: Deno's. Node and a browser take none. */
export function hostLocks(): HostLocks | undefined {
	const deno: unknown = Reflect.get(globalThis, "Deno");
	if (!isOpener(deno)) return undefined;
	return {
		handle(fd: number, fifo: boolean): LockHandle {
			const path = `/dev/fd/${fd}`;
			const modes = fifo ? [{ read: true, write: true }] : [{ read: true, write: false }, { read: false, write: true }];
			let failure: unknown;
			for (const mode of modes) {
				try {
					const opened = deno.openSync(path, mode);
					if (isLockHandle(opened)) return opened;
					throw new Error("the host's open file takes no locks");
				} catch (error) {
					failure = error;
				}
			}
			throw failure;
		},
	};
}

/** `flock`'s operations, as Linux numbers them. */
export const LOCK_SH = 1;
export const LOCK_EX = 2;
export const LOCK_NB = 4;
export const LOCK_UN = 8;
