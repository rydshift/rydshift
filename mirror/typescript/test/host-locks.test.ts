import { rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { dropFile, fileCreate } from "../src/fs/file.ts";
import { fileLock, fileTryLock, fileUnlock } from "../src/fs/file-locks.ts";
import { hostLocks } from "../src/fs/locks.ts";

/** A handle that takes no lock, which records nothing: the shape Deno's `FsFile` has. */
const handle = {
	lock: () => Promise.resolve(),
	lockSync: () => undefined,
	tryLockSync: () => true,
	unlockSync: () => undefined,
	close: () => undefined,
};

afterEach(() => {
	vi.unstubAllGlobals();
});

describe("the host's locks", () => {
	it("are none where the host is not Deno", () => {
		expect(hostLocks()).toBeUndefined();
	});

	it("are taken through the open file a descriptor is, opened to write where it cannot be read", () => {
		const opened: Array<[string, { read: boolean; write: boolean }]> = [];
		vi.stubGlobal("Deno", {
			openSync(path: string, options: { read: boolean; write: boolean }): unknown {
				opened.push([path, options]);
				if (options.read && !options.write) throw Object.assign(new Error("denied"), { code: "EACCES" });
				return handle;
			},
		});
		expect(hostLocks()?.handle(7, false)).toBe(handle);
		expect(opened).toStrictEqual([
			["/dev/fd/7", { read: true, write: false }],
			["/dev/fd/7", { read: false, write: true }],
		]);
	});

	it("open a FIFO to read and write, which waits for no other end", () => {
		const opened: Array<{ read: boolean; write: boolean }> = [];
		vi.stubGlobal("Deno", {
			openSync(_path: string, options: { read: boolean; write: boolean }): unknown {
				opened.push(options);
				return handle;
			},
		});
		hostLocks()?.handle(9, true);
		expect(opened).toStrictEqual([{ read: true, write: true }]);
	});

	it("give the host's failure where no way of opening the file works", () => {
		vi.stubGlobal("Deno", {
			openSync(): unknown {
				throw Object.assign(new Error("gone"), { code: "EBADF" });
			},
		});
		expect(() => hostLocks()?.handle(3, false)).toThrow("gone");
	});
});

describe("a file's locks on a host without them", () => {
	it("each fail as Rust's library does on a system without `flock`", () => {
		const path = join(tmpdir(), `rydshift-host-locks-${process.pid}`);
		const created = fileCreate(Array.from(new TextEncoder().encode(path)));
		if (!created.ok) throw new Error("the file was not created");
		const locked = fileLock(created.value);
		expect(locked.ok ? undefined : locked.error.repr).toStrictEqual({ tag: "SimpleMessage", kind: "Unsupported", message: "lock() not supported" });
		const tried = fileTryLock(created.value);
		expect(tried.ok || tried.error.tag !== "Error" ? undefined : tried.error[0].repr).toStrictEqual({
			tag: "SimpleMessage",
			kind: "Unsupported",
			message: "try_lock() not supported",
		});
		const unlocked = fileUnlock(created.value);
		expect(unlocked.ok ? undefined : unlocked.error.repr).toStrictEqual({ tag: "SimpleMessage", kind: "Unsupported", message: "unlock() not supported" });
		dropFile(created.value);
		rmSync(path);
	});
});
