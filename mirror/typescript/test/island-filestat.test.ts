import { describe, expect, it } from "vitest";
import { filestat } from "../src/island/system/files.ts";
import { NUMBERS } from "../src/island/system/protocol.ts";

const STATUS = {
	dev: 1n,
	ino: 2n,
	mode: 0o100600n,
	nlink: 1n,
	uid: 1000n,
	gid: 1001n,
	rdev: 7n,
	size: 22n,
	blksize: 4096n,
	blocks: 8n,
	atimeNs: 3n,
	mtimeNs: 4n,
	ctimeNs: 5n,
	birthtimeNs: 6n,
};

describe("a file's status", () => {
	it("fits the channel whole, owner, group, device and blocks after WASI's own", () => {
		const numbers = filestat(STATUS).numbers ?? [];
		expect(numbers.length).toBeLessThanOrEqual(NUMBERS);
		expect(numbers.slice(-5)).toEqual([1000n, 1001n, 7n, 4096n, 8n]);
	});
});
