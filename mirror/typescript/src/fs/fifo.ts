// What `fstat` says of a pipe the worker holds, which the host gives the program no descriptor of: a
// FIFO of no size, which its maker may read and write.

import { NANOS_PER_MILLI } from "../time/duration.ts";
import type { ChildPipe } from "../process/child-pipe.ts";
import type { HostStats } from "./host.ts";

const S_IFIFO = 0o010000;
/** How many bytes the system moves through a pipe at a time. */
const BLOCK = 4096n;

interface Identity {
	getuid?(): number;
	getgid?(): number;
}

declare const process: Identity | undefined;

export function fifoStats(pipe: ChildPipe): HostStats {
	const identity = typeof process === "undefined" ? undefined : process;
	const made = BigInt(pipe.made) * NANOS_PER_MILLI;
	return {
		dev: 0n,
		ino: BigInt(pipe.fd),
		mode: BigInt(S_IFIFO | pipe.mode),
		nlink: 1n,
		uid: BigInt(identity?.getuid?.() ?? 0),
		gid: BigInt(identity?.getgid?.() ?? 0),
		rdev: 0n,
		size: 0n,
		blksize: BLOCK,
		blocks: 0n,
		atimeNs: made,
		mtimeNs: made,
		ctimeNs: made,
		birthtimeNs: made,
	};
}
