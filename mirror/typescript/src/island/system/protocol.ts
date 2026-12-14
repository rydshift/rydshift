// What an island's threads ask the worker that holds the island's descriptors, and how it
// answers. A thread asks by a message and waits on the channel it sent, a shared buffer the
// worker writes the answer into: its error number, the numbers it gives, and its bytes.

/** WASI's error numbers the host answers with. */
export const Errno = {
	SUCCESS: 0,
	ACCES: 2,
	ADDRINUSE: 3,
	ADDRNOTAVAIL: 4,
	AFNOSUPPORT: 5,
	AGAIN: 6,
	ALREADY: 7,
	BADF: 8,
	CHILD: 12,
	CONNABORTED: 13,
	CONNREFUSED: 14,
	CONNRESET: 15,
	DESTADDRREQ: 17,
	EXIST: 20,
	INPROGRESS: 26,
	INTR: 27,
	INVAL: 28,
	IO: 29,
	ISCONN: 30,
	ISDIR: 31,
	MSGSIZE: 35,
	NODEV: 43,
	NOENT: 44,
	NOPROTOOPT: 50,
	NOTCONN: 53,
	NOTDIR: 54,
	NOTSOCK: 57,
	NOTSUP: 58,
	PERM: 63,
	PIPE: 64,
	PROTO: 65,
	PROTONOSUPPORT: 66,
	PROTOTYPE: 67,
	SPIPE: 70,
	SRCH: 71,
	TIMEDOUT: 73,
} as const;

/** WASI's error numbers by the name a platform's error code has, each as WASI orders them. */
const ERRNO_NAMES = [
	"SUCCESS", "E2BIG", "EACCES", "EADDRINUSE", "EADDRNOTAVAIL", "EAFNOSUPPORT", "EAGAIN", "EALREADY",
	"EBADF", "EBADMSG", "EBUSY", "ECANCELED", "ECHILD", "ECONNABORTED", "ECONNREFUSED", "ECONNRESET",
	"EDEADLK", "EDESTADDRREQ", "EDOM", "EDQUOT", "EEXIST", "EFAULT", "EFBIG", "EHOSTUNREACH", "EIDRM",
	"EILSEQ", "EINPROGRESS", "EINTR", "EINVAL", "EIO", "EISCONN", "EISDIR", "ELOOP", "EMFILE", "EMLINK",
	"EMSGSIZE", "EMULTIHOP", "ENAMETOOLONG", "ENETDOWN", "ENETRESET", "ENETUNREACH", "ENFILE", "ENOBUFS",
	"ENODEV", "ENOENT", "ENOEXEC", "ENOLCK", "ENOLINK", "ENOMEM", "ENOMSG", "ENOPROTOOPT", "ENOSPC",
	"ENOSYS", "ENOTCONN", "ENOTDIR", "ENOTEMPTY", "ENOTRECOVERABLE", "ENOTSOCK", "ENOTSUP", "ENOTTY",
	"ENXIO", "EOVERFLOW", "EOWNERDEAD", "EPERM", "EPIPE", "EPROTO", "EPROTONOSUPPORT", "EPROTOTYPE",
	"ERANGE", "EROFS", "ESPIPE", "ESRCH", "ESTALE", "ETIMEDOUT", "ETXTBSY", "EXDEV",
];
const ERRNO_BY_NAME = new Map<string, number>([
	...ERRNO_NAMES.map((name, number): [string, number] => [name, number]),
	// The names a platform gives a number WASI gives another name, or none.
	["EWOULDBLOCK", 6],
	["EOPNOTSUPP", 58],
	["EHOSTDOWN", 23],
]);

/** WASI's number of the host's error `code`, as Node names it, if WASI has one. */
export function errnoNamed(code: string): number | undefined {
	return ERRNO_BY_NAME.get(code);
}

/** The name a platform's error code has of WASI's number `errno`. */
export function errnoName(errno: number): string | undefined {
	return ERRNO_NAMES[errno];
}

/** What a child's standard stream is, in a `spawn`: the one its parent has, the descriptor beside
 * it, nothing, or the descriptor beside it as the process numbers it. */
export const StreamKind = { INHERITED: 0, DESCRIPTOR: 1, NULL: 2, HOST: 3 } as const;

/** The kinds of file WASI names. */
export const Filetype = {
	UNKNOWN: 0,
	BLOCK_DEVICE: 1,
	CHARACTER_DEVICE: 2,
	DIRECTORY: 3,
	REGULAR_FILE: 4,
	SOCKET_DGRAM: 5,
	SOCKET_STREAM: 6,
	SYMBOLIC_LINK: 7,
} as const;

/** The flags of a descriptor WASI sets and reads. */
export const FdFlags = { APPEND: 1, DSYNC: 2, NONBLOCK: 4, RSYNC: 8, SYNC: 16 } as const;
/** How `path_open` opens. */
export const OFlags = { CREAT: 1, DIRECTORY: 2, EXCL: 4, TRUNC: 8 } as const;
/** That a path's last component is followed where it is a link. */
export const SYMLINK_FOLLOW = 1;
/** Which of a file's times `fd_filestat_set_times` sets, and which it sets to now. */
export const FstFlags = { ATIM: 1, ATIM_NOW: 2, MTIM: 4, MTIM_NOW: 8 } as const;
/** The rights of reading and writing, which say how a file is opened. */
export const READ_RIGHT = 1n << 1n;
export const WRITE_RIGHT = 1n << 6n;

/** A thread's state of its channel, in the first word. */
export const STATE = 0;
export const ASKED = 1;
export const ANSWERED = 2;
/** That the host failed, its message in the bytes. */
export const FAILED = 3;
/** Where in the channel's words the error number and the length of the bytes are. */
export const ERRNO = 1;
export const LENGTH = 2;
/** The channel's words, then the numbers an answer gives, then its bytes. */
const WORDS = 4;
/** As many numbers as the longest answer gives: a file's status, WASI's nine and five past them. */
export const NUMBERS = 14;
export const NUMBERS_AT = WORDS * Int32Array.BYTES_PER_ELEMENT;
export const BYTES_AT = NUMBERS_AT + NUMBERS * BigInt64Array.BYTES_PER_ELEMENT;

/** A thread's channel: the words it waits on, the numbers of an answer and its bytes. */
export class Channel {
	readonly words: Int32Array;
	readonly numbers: BigInt64Array;
	readonly bytes: Uint8Array;

	constructor(readonly buffer: SharedArrayBuffer) {
		this.words = new Int32Array(buffer, 0, WORDS);
		this.numbers = new BigInt64Array(buffer, NUMBERS_AT, NUMBERS);
		this.bytes = new Uint8Array(buffer, BYTES_AT);
	}
}

/** A channel with room for `capacity` bytes of an answer. */
export function channel(capacity: number): Channel {
	return new Channel(new SharedArrayBuffer(BYTES_AT + capacity));
}

/** A socket's address as the island's C library lays it out, in the bytes of a `sockaddr`. */
export type Address = Uint8Array;

/** One subscription of `poll_oneoff` the worker waits on: a descriptor's reading or writing. */
export interface Readiness {
	readonly index: number;
	readonly fd: number;
	readonly write: boolean;
}

/** What a thread asks. Bytes it hands are copies; bytes it is answered with are the channel's. */
export type Call =
	| { op: "close"; fd: number }
	| { op: "renumber"; from: number; to: number }
	| { op: "fdstat"; fd: number }
	| { op: "set_flags"; fd: number; flags: number }
	| { op: "filestat"; fd: number }
	| { op: "set_size"; fd: number; size: bigint }
	| { op: "fchmod"; fd: number; mode: number }
	| { op: "chmod"; at: number; path: Uint8Array; mode: number; follow: boolean }
	| { op: "fchown"; fd: number; owner: number; group: number }
	| { op: "lock"; fd: number; operation: number }
	| { op: "chown"; at: number; path: Uint8Array; owner: number; group: number; follow: boolean }
	| { op: "set_times"; fd: number; access: bigint; modify: bigint; flags: number }
	| { op: "allocate"; fd: number; offset: bigint; length: bigint }
	| { op: "sync"; fd: number; data: boolean }
	| { op: "read"; fd: number; capacity: number; at: bigint | null }
	| { op: "write"; fd: number; data: Uint8Array; at: bigint | null }
	| { op: "seek"; fd: number; offset: bigint; whence: number }
	| { op: "tell"; fd: number }
	| { op: "readdir"; fd: number; capacity: number; cookie: bigint }
	| { op: "prestat"; fd: number }
	| { op: "open"; at: number; path: Uint8Array; lookup: number; oflags: number; rights: bigint; fdflags: number; mode: number }
	| { op: "path_filestat"; at: number; path: Uint8Array; lookup: number }
	| { op: "path_set_times"; at: number; path: Uint8Array; lookup: number; access: bigint; modify: bigint; flags: number }
	| { op: "mkdir"; at: number; path: Uint8Array; mode: number }
	| { op: "rmdir"; at: number; path: Uint8Array }
	| { op: "unlink"; at: number; path: Uint8Array }
	| { op: "rename"; at: number; path: Uint8Array; to: number; toPath: Uint8Array }
	| { op: "link"; at: number; path: Uint8Array; lookup: number; to: number; toPath: Uint8Array }
	| { op: "symlink"; target: Uint8Array; at: number; path: Uint8Array }
	| { op: "readlink"; at: number; path: Uint8Array; capacity: number }
	| { op: "poll"; fds: Readiness[]; timeout: bigint | null }
	| { op: "socket"; family: number; type: number; protocol: number }
	| { op: "connect"; fd: number; address: Address }
	| { op: "bind"; fd: number; address: Address }
	| { op: "listen"; fd: number; backlog: number }
	| { op: "accept"; fd: number; flags: number }
	| { op: "local_address"; fd: number }
	| { op: "peer_address"; fd: number }
	| { op: "send"; fd: number; data: Uint8Array; flags: number; address: Address | null }
	| { op: "receive"; fd: number; capacity: number; flags: number }
	| { op: "shutdown"; fd: number; how: number }
	| { op: "get_option"; fd: number; level: number; name: number }
	| { op: "set_option"; fd: number; level: number; name: number; value: Uint8Array }
	| { op: "resolve"; node: Uint8Array | null; service: Uint8Array | null; family: number; type: number; flags: number; capacity: number }
	| { op: "pipe"; flags: number }
	| { op: "pair"; family: number; type: number; protocol: number }
	| { op: "duplicate"; fd: number; lowest: number }
	| { op: "adopt"; fd: number; offset: bigint; reads: boolean; writes: boolean; append: boolean }
	| { op: "release"; fd: number }
	| { op: "spawn"; request: Uint8Array; streams: number[] }
	| { op: "wait"; id: number; block: boolean }
	| { op: "settle" }
	| { op: "signal"; id: number; signal: number; group: boolean };

/** What a thread sends: its channel, and what it asks. */
export interface Asked {
	readonly channel: SharedArrayBuffer;
	readonly call: Call;
}

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === "object" && value !== null;
}

/** The question a message to the worker carries; anything else is a defect of the host. */
export function asked(data: unknown): Asked {
	if (isRecord(data) && data.channel instanceof SharedArrayBuffer && isRecord(data.call) && typeof data.call.op === "string") {
		return { channel: data.channel, call: callOf(data.call) };
	}
	throw new Error("the worker of an island's descriptors was sent something other than a call");
}

function callOf(call: unknown): Call {
	if (isCall(call)) return call;
	throw new Error("the worker of an island's descriptors was sent a call it does not know");
}

const OPS = new Set([
	"close", "renumber", "fdstat", "set_flags", "filestat", "set_size", "fchmod", "chmod", "fchown", "chown", "lock", "set_times", "allocate", "sync", "read",
	"write", "seek", "tell", "readdir", "prestat", "open", "path_filestat", "path_set_times", "mkdir", "rmdir",
	"unlink", "rename", "link", "symlink", "readlink", "poll", "socket", "connect", "bind", "listen", "accept",
	"local_address", "peer_address", "send", "receive", "shutdown", "get_option", "set_option", "resolve", "pipe", "pair",
	"duplicate", "adopt", "release", "spawn", "wait", "settle", "signal",
]);

/** A call by its operation: the worker is sent only what `SystemClient` builds from a `Call`. */
function isCall(call: unknown): call is Call {
	return isRecord(call) && typeof call.op === "string" && OPS.has(call.op);
}
