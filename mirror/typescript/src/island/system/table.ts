// The descriptors of an island, as the worker that holds them keeps them: files and directories
// by the host's descriptor of each, sockets by the host's objects, and pipes by what they hold.
// Each is watched: what changes whether it can be read or written wakes whoever waits on it.

import type { LockHandle } from "../../fs/locks.ts";
import type { UnixName } from "./addresses.ts";
import type { Membership } from "./multicast.ts";
import type { NodeServer, NodeSocket, NodeUdpSocket } from "./node.ts";

/** What can be waited on: whatever changes it runs each watcher. */
export class Watched {
	readonly watchers = new Set<() => undefined>();

	/** Runs each watcher, which looks again at what it waits for. */
	changed(): undefined {
		for (const watcher of [...this.watchers]) watcher();
	}
}

/**
 * Waits until `ready` holds, looked at whenever one of `watched` changes, or until `milliseconds`
 * pass: whether it held.
 */
export function until(watched: readonly Watched[], ready: () => boolean, milliseconds?: number): Promise<boolean> {
	if (ready()) return Promise.resolve(true);
	return new Promise((resolve) => {
		let timer: ReturnType<typeof setTimeout> | undefined;
		const finish = (held: boolean): undefined => {
			for (const each of watched) each.watchers.delete(check);
			if (timer !== undefined) clearTimeout(timer);
			resolve(held);
		};
		const check = (): undefined => {
			if (ready()) finish(true);
		};
		for (const each of watched) each.watchers.add(check);
		if (milliseconds !== undefined) timer = setTimeout(() => finish(ready()), milliseconds);
	});
}

/** A file the host opened, and the offset Node keeps none of. */
export class FileEntry extends Watched {
	readonly kind = "file";
	offset = 0n;
	/** The handle the open file is locked through, once it is. */
	lock: LockHandle | undefined = undefined;
	/** What holds it open: its descriptors, and each child it is pumped to or from. */
	holders = 1;
	/** Whether the program moves its offset from outside too, which a child it is handed as it is would not. */
	adopted = false;

	constructor(
		readonly fd: number,
		public flags: number,
		/** Whether the file has an offset: a regular file or a block device. */
		readonly seekable: boolean,
		readonly filetype: number,
	) {
		super();
	}
}

/** A directory the host opened, by its path, which what is opened in it is found under. */
export class DirectoryEntry extends Watched {
	readonly kind = "directory";
	/** The handle the open directory is locked through, once it is. */
	lock: LockHandle | undefined = undefined;

	constructor(
		readonly fd: number,
		/** The directory's path, without a trailing slash but for the root's. */
		readonly path: Uint8Array,
		public flags: number,
		/** The name the island's C library is given it by, for a directory opened before the island ran. */
		readonly preopened: Uint8Array | undefined,
	) {
		super();
	}
}

/** The options a socket was set, by their level and name, as `getsockopt` reads them back. */
export type Options = Map<string, Uint8Array>;

/** A stream socket: made, bound, connecting, connected or listening. */
export class StreamEntry extends Watched {
	readonly kind = "stream";
	/** The host's address and port it was bound to, which a connection or a listener takes. */
	bound: { host: string; port: number } | undefined = undefined;
	/** A Unix socket's own name, which its listener takes, and the name it connected to. */
	name: UnixName | undefined = undefined;
	peerName: UnixName | undefined = undefined;
	socket: NodeSocket | undefined = undefined;
	server: NodeServer | undefined = undefined;
	connecting = false;
	/** What arrived and was not yet read, oldest first. */
	readonly received: Uint8Array[] = [];
	receivedBytes = 0;
	/** That the peer sent no more, or that reading was shut. */
	ended = false;
	readShut = false;
	writeShut = false;
	/** WASI's number of the error the socket met, which `SO_ERROR` reads and clears. */
	error = 0;
	/** The connections a listener accepted and the island has not taken. */
	readonly accepted: NodeSocket[] = [];
	readonly options: Options = new Map();

	constructor(
		readonly family: number,
		public flags: number,
	) {
		super();
	}
}

/** A datagram socket, and the datagrams it received. */
export class DatagramEntry extends Watched {
	readonly kind = "datagram";
	socket: NodeUdpSocket | undefined = undefined;
	/** The peer of a connected socket, which every datagram goes to and comes from. */
	peer: { host: string; port: number } | undefined = undefined;
	readonly received: { data: Uint8Array; host: string; port: number }[] = [];
	/** The groups joined before the socket was bound, which it joins as it is. */
	readonly memberships: Membership[] = [];
	error = 0;
	readonly options: Options = new Map();

	constructor(
		readonly family: number,
		public flags: number,
	) {
		super();
	}
}

/** What a pipe holds between its ends, and how many of each end are open. */
export class Pipe extends Watched {
	readonly chunks: Uint8Array[] = [];
	size = 0;
	readers = 1;
	writers = 1;
	/** How many of the writers are children, whose output the worker moves into it. */
	pumped = 0;
}

/** One end of a pipe. */
export class PipeEnd {
	readonly kind = "pipe";

	constructor(
		readonly pipe: Pipe,
		readonly reading: boolean,
		public flags: number,
	) {}
}

/** What one end of a socket pair is sent: bytes of a stream, or whole datagrams. */
export class PairQueue {
	readonly chunks: Uint8Array[] = [];
	size = 0;
	/** That the end sending it shut its writing or closed. */
	ended = false;
}

/** Which end of a pair. */
export type PairSide = 0 | 1;

/** Two connected sockets the host holds both ends of, as `socketpair` makes them. */
export class SocketPair extends Watched {
	/** What each end is sent, by the end. */
	readonly queues: readonly [PairQueue, PairQueue] = [new PairQueue(), new PairQueue()];
	/** What holds each end, its descriptor and a child given it, and whether it shut its reading. */
	readonly holders: [number, number] = [1, 1];
	readonly readShut: [boolean, boolean] = [false, false];

	constructor(
		/** Whether the pair moves datagrams rather than a stream of bytes. */
		readonly datagrams: boolean,
	) {
		super();
	}
}

/** One end of a socket pair, of the Unix family. */
export class PairEnd {
	readonly kind = "pair";
	readonly options: Options = new Map();
	error = 0;

	constructor(
		readonly pair: SocketPair,
		readonly side: PairSide,
		readonly family: number,
		public flags: number,
	) {}
}

/** One of the process's standard streams, under its own number or a duplicate's, which the worker reads or writes as it is. */
export class StdioEntry extends Watched {
	readonly kind = "stdio";

	constructor(
		readonly stream: number,
		public flags: number,
	) {
		super();
	}
}

export type Entry = FileEntry | DirectoryEntry | StreamEntry | DatagramEntry | PipeEnd | PairEnd | StdioEntry;

/** What a pipe end or a pair end is watched by: its pipe or its pair. */
export function watchedOf(entry: Entry): Watched {
	return entry.kind === "pipe" ? entry.pipe : entry.kind === "pair" ? entry.pair : entry;
}

/** The first descriptor past the standard streams, which the host of each thread holds. */
export const FIRST = 3;

/**
 * The island's descriptors by number. Each new one is the lowest free from where it is asked
 * for, as POSIX numbers them: a standard stream's number is free once the island closed it. A
 * duplicate is the same entry under another number, closed once no number holds it.
 */
export class Table {
	readonly entries = new Map<number, Entry>();
	/** The standard streams' numbers the island closed, which another descriptor may take. */
	readonly released = new Set<number>();
	/** The standard streams, each what its number holds until the island closes it. */
	readonly standard: readonly StdioEntry[] = [new StdioEntry(0, 0), new StdioEntry(1, 0), new StdioEntry(2, 0)];

	/** Places `entry` at the lowest free number from `lowest`, and gives it. */
	add(entry: Entry, lowest = 0): number {
		let fd = lowest;
		while (this.entries.has(fd) || (fd < FIRST && !this.released.has(fd))) fd += 1;
		this.entries.set(fd, entry);
		return fd;
	}

	get(fd: number): Entry | undefined {
		return this.entries.get(fd) ?? (this.released.has(fd) ? undefined : this.standard[fd]);
	}

	/** Takes `fd` away, and gives its entry where no other number holds it, which is then to be closed. */
	remove(fd: number): Entry | undefined {
		const entry = this.entries.get(fd);
		this.entries.delete(fd);
		if (entry === undefined) return undefined;
		for (const held of this.entries.values()) if (held === entry) return undefined;
		return entry;
	}
}
