// The children an island starts, which the worker starts through Node's `child_process` and keeps
// until the island has their status. Each standard stream of a child is inherited, or one of the
// island's descriptors: a file or directory the host opened, a socket, or a standard stream, which
// the child is handed as they are, and a pipe or a regular file, which the worker pumps through a
// pipe of the host's, so a pipe's ends stay counted and a file's offset stays the island's.

import { waitStatus } from "../../process/exit-status.ts";
import { DEFAULT_PATH, searched } from "../../process/search.ts";
import { type Answer, errnoOf, gives, refused, SUCCESS } from "./answer.ts";
import { fileSystem } from "./files.ts";
import { childProcessModule, type NodeChild, type NodeStdio, signalProcess, type SpawnOptions } from "./node.ts";
import { pairIn, pairOut } from "./pairs.ts";
import { Errno, errnoNamed, FdFlags, StreamKind } from "./protocol.ts";
import { Child, fileIn, fileOut, holdEnd, pumpIn, pumpOut } from "./pumps.ts";
import { type PipeEnd, type Table, until } from "./table.ts";

/** Flags of a request: what it holds beside its program, arguments and environment. */
const SAW_PATH = 1;
const HAS_CWD = 2;
const HAS_UID = 4;
const HAS_GID = 8;
const SETSID = 16;
const HAS_OWN_PATH = 32;

const children = new Map<number, Child>();
const decoder = new TextDecoder();

/** Reads a request: numbers little-endian, text after its length. */
class Reader {
	private at = 0;
	private readonly view: DataView;

	constructor(private readonly bytes: Uint8Array) {
		this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
	}

	number(): number {
		const number = this.view.getUint32(this.at, true);
		this.at += 4;
		return number;
	}

	text(): string {
		const length = this.number();
		const text = decoder.decode(this.bytes.subarray(this.at, this.at + length));
		this.at += length;
		return text;
	}

	texts(): string[] {
		return Array.from({ length: this.number() }, () => this.text());
	}
}

/** What a child's standard stream is: what Node hands it, what the worker pumps once it runs, and
 * the descriptor opened for it alone. */
type Given =
	| { readonly stdio: NodeStdio; readonly pump?: (child: NodeChild, kept: Child) => undefined; readonly opened?: number }
	| { readonly errno: number };

/** The end of a pipe a child is handed for the wrong direction, whose use fails with `EBADF`: the
 * null device opened for the other one, while the end stays open as long as the child runs. */
function wrongEnd(end: PipeEnd, input: boolean): Given {
	try {
		const fs = fileSystem();
		const opened = fs.openSync("/dev/null", fs.constants[input ? "O_WRONLY" : "O_RDONLY"] ?? 0, 0);
		return { stdio: opened, opened, pump: (_child, kept) => holdEnd(end, kept) };
	} catch (error) {
		return { errno: errnoOf(error) };
	}
}

/** The child's stream `slot`, 0 for its input, as the island's descriptor `fd` gives it. */
function given(table: Table, slot: number, fd: number): Given {
	const entry = table.get(fd);
	if (entry === undefined) return { errno: Errno.BADF };
	const input = slot === 0;
	switch (entry.kind) {
		case "file":
			// The host's descriptor has an offset of its own the island's is not: a child appends
			// to a file as the island does, and reads or writes one at the island's offset through a pipe.
			if (!entry.seekable || (!input && !entry.adopted && (entry.flags & FdFlags.APPEND) !== 0)) return { stdio: entry.fd };
			return {
				stdio: "pipe",
				pump: (child, kept) => input ? fileIn(entry, streamOf(child.stdin)) : fileOut(entry, streamOf(slot === 1 ? child.stdout : child.stderr), kept),
			};
		case "directory":
			return { stdio: entry.fd };
		case "stdio":
			return { stdio: entry.stream };
		case "stream":
			return entry.socket === undefined ? { errno: Errno.NOTSUP } : { stdio: entry.socket };
		case "datagram":
			// Node gives no datagram socket's descriptor, nor any way to hand one to a child.
			return { errno: Errno.NOTSUP };
		case "pair":
			// The child reads what the end is sent and writes what it sends, through a pipe of Node's.
			return {
				stdio: "pipe",
				pump: (child) => input ? pairIn(entry, streamOf(child.stdin)) : pairOut(entry, streamOf(slot === 1 ? child.stdout : child.stderr)),
			};
		case "pipe":
			if (entry.reading !== input) return wrongEnd(entry, input);
			return {
				stdio: "pipe",
				pump: (child) => input ? pumpIn(entry, streamOf(child.stdin)) : pumpOut(entry, streamOf(slot === 1 ? child.stdout : child.stderr)),
			};
	}
}

/** The island's own standard stream `slot`, which the child inherits: the program's, or what the
 * island put in its place once it closed it. */
function inheritedStream(table: Table, slot: number): Given {
	if (!table.released.has(slot)) return { stdio: "inherit" };
	// Node hands a child no closed stream.
	return table.get(slot) === undefined ? { errno: Errno.NOTSUP } : given(table, slot, slot);
}

/** The child's stream `slot`, as the request's `kind` and the descriptor `fd` beside it say. */
function asked(table: Table, slot: number, kind: number | undefined, fd: number): Given {
	if (kind === StreamKind.INHERITED) return inheritedStream(table, slot);
	if (kind === StreamKind.NULL) return { stdio: "ignore" };
	return kind === StreamKind.HOST ? { stdio: fd } : given(table, slot, fd);
}

/** A piped stream of a child, which Node makes for each stream it is told to pipe. */
function streamOf<Stream>(stream: Stream | null): Stream {
	if (stream === null) throw new Error("Node made no pipe of a child's stream it was told to pipe");
	return stream;
}

/** The island's `spawn`: starts the child `request` describes, and gives its id. */
export async function spawn(table: Table, request: Uint8Array, streams: readonly number[]): Promise<Answer> {
	const reader = new Reader(request);
	const flags = reader.number();
	const uid = reader.number();
	const gid = reader.number();
	const program = reader.text();
	const argv = reader.texts();
	const cwd = (flags & HAS_CWD) !== 0 ? reader.text() : undefined;
	const ownPath = (flags & HAS_OWN_PATH) !== 0 ? reader.text() : undefined;
	const env: Record<string, string> = {};
	for (const pair of reader.texts()) {
		const at = pair.indexOf("=");
		if (at >= 0) env[pair.slice(0, at)] = pair.slice(at + 1);
	}
	let file = program;
	if (!program.includes("/")) {
		// Rust runs `execvp` in the child where the command set or removed `PATH`, and
		// `posix_spawnp` in the parent otherwise.
		const search = ((flags & SAW_PATH) !== 0 ? env.PATH : ownPath) ?? DEFAULT_PATH;
		const found = searched(program, search, cwd);
		if (typeof found !== "string") {
			if ("unsupported" in found) return refused(Errno.NOTSUP);
			return refused("code" in found ? (errnoNamed(found.code) ?? Errno.NOENT) : errnoOf(found.error));
		}
		file = found;
	}
	const options: Omit<SpawnOptions, "stdio"> = { argv0: argv[0] ?? program, env, detached: (flags & SETSID) !== 0 };
	if (cwd !== undefined) options.cwd = cwd;
	if ((flags & HAS_UID) !== 0) options.uid = uid;
	if ((flags & HAS_GID) !== 0) options.gid = gid;
	const stdio: NodeStdio[] = [];
	const pumps: ((child: NodeChild, kept: Child) => undefined)[] = [];
	const opened: number[] = [];
	let child: NodeChild;
	try {
		for (let slot = 0; slot < 3; slot += 1) {
			const stream = asked(table, slot, streams[slot * 2], streams[slot * 2 + 1] ?? -1);
			if ("errno" in stream) return refused(stream.errno);
			stdio.push(stream.stdio);
			if (stream.pump !== undefined) pumps.push(stream.pump);
			if (stream.opened !== undefined) opened.push(stream.opened);
		}
		const [stdin = "inherit", stdout = "inherit", stderr = "inherit"] = stdio;
		child = childProcessModule().spawn(file, argv.slice(1), { ...options, stdio: [stdin, stdout, stderr] });
	} catch (error) {
		return refused(errnoOf(error));
	} finally {
		// The child has its own of each descriptor opened for it.
		for (const each of opened) fileSystem().closeSync(each);
	}
	// Node tells of a child it could not start by an error, and of no other the worker meets: it
	// neither signals a child through Node nor sends one a message.
	const failed = new Promise<Error>((resolve) => child.on("error", resolve));
	const pid = child.pid;
	if (pid === undefined) return refused(errnoOf(await failed));
	const kept = new Child();
	child.on("exit", (code, signal) => {
		kept.status = waitStatus(code, signal);
		kept.changed();
	});
	for (const pump of pumps) pump(child, kept);
	children.set(pid, kept);
	return gives([BigInt(pid)]);
}

/** The island's `wait`: the child's wait status, waiting for it where `block` says; -1 where it runs on. */
export async function wait(id: number, block: boolean): Promise<Answer> {
	const child = children.get(id);
	if (child === undefined) return refused(Errno.CHILD);
	const over = (): boolean => child.status !== undefined && child.writing === 0;
	if (!over()) {
		if (!block) return gives([-1n]);
		await until([child], over);
	}
	children.delete(id);
	return gives([BigInt(child.status ?? 0)]);
}

/** The island's `kill`: `signal` to the child, or to its process group where `group` says. */
export function signal(id: number, signal: number, group: boolean): Answer {
	const child = children.get(id);
	if (child === undefined) return refused(Errno.SRCH);
	// A child that ended and was not waited on still holds its id, and takes any signal.
	if (child.status !== undefined) return SUCCESS;
	try {
		signalProcess(group ? -id : id, signal);
		return SUCCESS;
	} catch (error) {
		return refused(errnoOf(error));
	}
}
