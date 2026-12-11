import { kind } from "../io/error.ts";
import { abort, exit, ProcessAbort, writeStderr } from "../io/io.ts";
import { readStdinBytes } from "../io/stdin.ts";
import { flushStdout, writeStdout } from "../io/streams.ts";
import { CANNOT_BLOCK, block, canBlock } from "./blocking.ts";
import { ERROR_MODULE, errorImports, HostErrors } from "./host-errors.ts";
import { buffer, bytes, place } from "./memory.ts";
import { HostProxies, proxyImports } from "./proxies.ts";
import type { SystemClient } from "./system/client.ts";
import { ask, guarded, type Reach, systemImports } from "./system/imports.ts";
import { pollOneoff } from "./system/poll-oneoff.ts";
import { priorityImports, processImports } from "./system/process-imports.ts";
import { directoryImports, socketImports } from "./system/socket-imports.ts";
import { ThreadFiles } from "./system/thread-files.ts";
import { OPEN_STREAMS } from "./threads.ts";
import { argumentStrings, environmentStrings, stringSizes, writeStrings } from "./wasi-strings.ts";

/**
 * The module an island imports its host from. An island's memory is addressed by 64 bits, so
 * every place and size an import takes is a big integer, and a size it writes back is 8 bytes.
 */
const MODULE = "wasi_snapshot_preview1";
/** The module `wasi-threads` imports the start of a thread from, and that import's name. */
const THREADS_MODULE = "wasi";
const THREAD_SPAWN = "thread-spawn";
/** Where an island compiled for threads imports its memory from, and that import's name. */
const MEMORY_MODULE = "env";
const MEMORY = "memory";
/** The module an island makes its sockets, resolves names and makes pipes through. */
const SOCKET_MODULE = "rydshift_sockets";
const PROCESS_MODULE = "rydshift_process";

// The error numbers of WASI the host answers with.
const SUCCESS = 0;
const AGAIN = 6;
const BAD_DESCRIPTOR = 8;
const ILLEGAL_SEQUENCE = 25;
const INTERRUPTED = 27;
const INVALID = 28;
const IO = 29;
const NOT_SUPPORTED = 58;
const INVALID_SEEK = 70;

const STDIN = 0;
const STDOUT = 1;
const STDERR = 2;
const REALTIME = 0;
const MONOTONIC = 1;
const NANOSECONDS_PER_MILLISECOND = 1_000_000;
const NANOSECONDS_PER_MILLISECOND_WIDE = 1_000_000n;

/** An `iovec`: where its bytes are, then how many, each 8 bytes. */
const VECTOR_LENGTH_AT = 8;
const VECTOR_STRIDE = 16;
/** A size written back, as wide as a pointer. */
const SIZE_BYTES = 8;

// An `fdstat`: the kind of file, its flags, then what may be done with it and with what it
// opens, each right a bit.
const FDSTAT_SIZE = 24;
const FDSTAT_FLAGS = 2;
const FDSTAT_RIGHTS = 8;
const FDSTAT_INHERITING = 16;
/** A file of no kind WASI names, which no test for a terminal takes for one. */
const UNKNOWN_FILE = 0;
const READ_RIGHT = 1n << 1n;
const WRITE_RIGHT = 1n << 6n;
/** A `filestat`: device, inode, the kind of file at 16, then links, size and three times. */
const FILESTAT_SIZE = 64;
const FILESTAT_FILETYPE = 16;
/** The most bytes the platform's random generator fills at a time. */
const RANDOM_CHUNK = 65_536;

/** One of the program's output streams, as an island writes to it: in bytes. */
interface Stream {
	/** Holds the start of a character whose end has not been written yet. */
	decoder: TextDecoder;
	write(text: string): undefined;
}

/**
 * What an island is given in place of an operating system. An import never throws: Rust code
 * is on the stack, and what goes wrong is told to it as an error number, which it reports the
 * way it reports any failed call.
 */
export class Host {
	/** What the host itself threw while the island called it, kept for the island's caller. */
	failure: { cause: unknown } | undefined = undefined;

	constructor(
		readonly imports: WebAssembly.Imports,
		/** The errors of the program the island holds. */
		readonly errors: HostErrors,
		/** The values of the program the island holds through the proxies of a generic function. */
		readonly proxies: HostProxies,
	) {}
}

/** What the host of one thread of an island compiled for threads is given. */
export interface Threaded {
	/** The memory every thread of the island shares. */
	memory: WebAssembly.Memory;
	/** Starts a thread at `argument`, and gives its id, or a negative error number. */
	spawn(argument: bigint): number;
	/** Whether the thread is one the island spawned, which is not the program's own. */
	spawned: boolean;
	/** Which standard streams are open, a bit each, as every thread sees them. */
	streams: Int32Array;
}

/**
 * Aborts the program, saying why, where the island asks a thread that may not wait to start a
 * thread or sleep: the island goes on to its caller, which throws the abort. A page's main
 * thread may not wait, and in one engine waits anyway while the workers it waits for cannot
 * start, so it starts none.
 */
export function refuseToWait(host: Host): undefined {
	writeStderr(`rydshift: ${CANNOT_BLOCK}\n`);
	try {
		abort();
	} catch (error) {
		if (!(error instanceof ProcessAbort)) throw error;
		host.failure = { cause: error };
	}
}

function strictDecoder(): TextDecoder {
	return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
}

/** What the clock `clock` reads, in nanoseconds, or nothing for a clock the host has not. */
function now(clock: number): bigint | undefined {
	// The time of day in nanoseconds is more than a number holds exactly, so it is made of
	// whole milliseconds as a big integer.
	if (clock === REALTIME) return BigInt(Date.now()) * NANOSECONDS_PER_MILLISECOND_WIDE;
	if (clock === MONOTONIC) return BigInt(Math.round(performance.now() * NANOSECONDS_PER_MILLISECOND));
	return undefined;
}

/**
 * The host of an island whose memory `memory` returns. The memory is an export of an island
 * compiled without threads and is not there until the island is, so it is asked for at each
 * call. An island compiled for threads imports it, and is given `threaded`. A descriptor past the
 * standard streams is the worker's that `system` gives the way to, where there is one.
 */
export function wasiHost(memory: () => WebAssembly.Memory, threaded?: Threaded, system: () => SystemClient | undefined = () => undefined): Host {
	const streams = new Map<number, Stream>([
		// What the island writes to standard output is the program's, behind what its line
		// writer holds; a failure of it is the stream's.
		[STDOUT, {
			decoder: strictDecoder(),
			write: (text: string) => {
				const written = writeStdout(text);
				if (!written.ok) throw written.error;
				return undefined;
			},
		}],
		[STDERR, { decoder: strictDecoder(), write: writeStderr }],
	]);
	// Which standard streams are open, one bit each, which every thread of the island shares.
	const open = threaded?.streams ?? Int32Array.of(OPEN_STREAMS);
	const isOpen = (descriptor: number): boolean => (Atomics.load(open, 0) & (1 << descriptor)) !== 0;
	/** The memory up to `end`, which another thread may have grown. */
	const view = (end: number): DataView => new DataView(buffer(memory(), end));

	const errors = new HostErrors();
	const proxies = new HostProxies();
	const reach: Reach = {
		memory,
		client: system,
		fail: (cause) => {
			host.failure = { cause };
			return undefined;
		},
	};
	const files = new ThreadFiles();
	const descriptors = systemImports(reach, files);
	/** Whether `descriptor` is one of the standard streams, open, which this host holds. Once one
	 * is closed, its number is the worker's, which another descriptor may take. */
	const isStream = (descriptor: number): boolean => descriptor >= STDIN && descriptor <= STDERR && isOpen(descriptor);
	const host = new Host({
		[MODULE]: {
			...descriptors,
			fd_write(descriptor: number, vectorsAt: bigint, countGiven: bigint, writtenAt: bigint): number {
				if (!isStream(descriptor)) return descriptors.fd_write(descriptor, vectorsAt, countGiven, writtenAt);
				const stream = streams.get(descriptor);
				if (stream === undefined) return BAD_DESCRIPTOR;
				const vectors = place(vectorsAt);
				const count = place(countGiven);
				const written = place(writtenAt);
				const memoryView = view(Math.max(vectors + count * VECTOR_STRIDE, written + SIZE_BYTES));
				let text = "";
				let total = 0n;
				for (let index = 0; index < count; index += 1) {
					const base = place(memoryView.getBigUint64(vectors + index * VECTOR_STRIDE, true));
					const length = memoryView.getBigUint64(vectors + index * VECTOR_STRIDE + VECTOR_LENGTH_AT, true);
					try {
						text += stream.decoder.decode(bytes(memory(), base, place(length)), { stream: true });
					} catch (error) {
						// Bytes that are not UTF-8 are nothing the program's output can hold. The
						// decoder is left mid-character by them, so the stream starts over.
						stream.decoder = strictDecoder();
						if (error instanceof TypeError) return ILLEGAL_SEQUENCE;
						host.failure = { cause: error };
						return IO;
					}
					total += length;
				}
				try {
					stream.write(text);
					// A thread the island spawned has no program of its own whose line could be
					// waiting: what it wrote is the process's now, as a thread's write is.
					if (threaded?.spawned === true) flushStdout();
				} catch (error) {
					host.failure = { cause: error };
					return IO;
				}
				memoryView.setBigUint64(written, total, true);
				return SUCCESS;
			},
			/**
			 * What a descriptor is: a standard stream is read or written and no more. Its bytes are
			 * the program's streams', which no terminal of the island's own holds, so the kind is
			 * none a test for a terminal takes for one, as `IsTerminal` asks it.
			 */
			fd_fdstat_get(descriptor: number, statAt: bigint): number {
				if (!isStream(descriptor)) return descriptors.fd_fdstat_get(descriptor, statAt);
				const stat = place(statAt);
				const memoryView = view(stat + FDSTAT_SIZE);
				memoryView.setUint8(stat, UNKNOWN_FILE);
				memoryView.setUint16(stat + FDSTAT_FLAGS, 0, true);
				memoryView.setBigUint64(stat + FDSTAT_RIGHTS, descriptor === STDIN ? READ_RIGHT : WRITE_RIGHT, true);
				memoryView.setBigUint64(stat + FDSTAT_INHERITING, 0n, true);
				return SUCCESS;
			},
			/** What a standard stream is as a file: of no kind WASI names, its size and times none. */
			fd_filestat_get(descriptor: number, statAt: bigint): number {
				if (!isStream(descriptor)) return descriptors.fd_filestat_get(descriptor, statAt);
				files.read(undefined);
				const stat = place(statAt);
				new Uint8Array(buffer(memory(), stat + FILESTAT_SIZE), stat, FILESTAT_SIZE).fill(0);
				view(stat + FILESTAT_SIZE).setUint8(stat + FILESTAT_FILETYPE, UNKNOWN_FILE);
				return SUCCESS;
			},
			/**
			 * Reads one byte of standard input, through the program's buffer of it, into the first
			 * vector with room. The program and the island read one stream, as Rust's code does
			 * through one buffer: the island's own `BufReader` is handed a byte at a time, so it
			 * holds none its code has not read, which the program reads next.
			 */
			fd_read(descriptor: number, vectorsAt: bigint, countGiven: bigint, readAt: bigint): number {
				if (!isStream(descriptor)) return descriptors.fd_read(descriptor, vectorsAt, countGiven, readAt);
				if (descriptor !== STDIN) return BAD_DESCRIPTOR;
				const vectors = place(vectorsAt);
				const count = place(countGiven);
				const readTo = place(readAt);
				const memoryView = view(Math.max(vectors + count * VECTOR_STRIDE, readTo + SIZE_BYTES));
				let read = 0;
				for (let index = 0; index < count; index += 1) {
					const base = place(memoryView.getBigUint64(vectors + index * VECTOR_STRIDE, true));
					const length = memoryView.getBigUint64(vectors + index * VECTOR_STRIDE + VECTOR_LENGTH_AT, true);
					if (length === 0n) continue;
					const byte = new Uint8Array(1);
					const given = readStdinBytes(byte);
					if (!given.ok) {
						const failed = kind(given.error);
						return failed === "Interrupted" ? INTERRUPTED : failed === "WouldBlock" ? AGAIN : IO;
					}
					new Uint8Array(buffer(memory(), base + given.value), base, given.value).set(byte.subarray(0, given.value));
					read = given.value;
					break;
				}
				view(readTo + SIZE_BYTES).setBigUint64(readTo, BigInt(read), true);
				return SUCCESS;
			},
			fd_close(descriptor: number): number {
				if (!isStream(descriptor)) return descriptors.fd_close(descriptor);
				const bit = 1 << descriptor;
				if ((Atomics.and(open, 0, ~bit) & bit) === 0) return BAD_DESCRIPTOR;
				// The worker may give the number to the next descriptor made.
				return reach.client() === undefined ? SUCCESS : guarded(reach, () => ask(reach, { op: "release", fd: descriptor }).errno);
			},
			/** Standard streams have no position to move. */
			fd_seek(descriptor: number, offset: bigint, whence: number, at: bigint): number {
				if (!isStream(descriptor)) return descriptors.fd_seek(descriptor, offset, whence, at);
				return INVALID_SEEK;
			},
			fd_tell(descriptor: number, at: bigint): number {
				if (!isStream(descriptor)) return descriptors.fd_tell(descriptor, at);
				return INVALID_SEEK;
			},
			/** The island runs in the program's process: its arguments and environment are the program's. */
			args_sizes_get(countAt: bigint, sizeAt: bigint): number {
				stringSizes(memory(), argumentStrings(), countAt, sizeAt);
				return SUCCESS;
			},
			args_get(vectorAt: bigint, bytesAt: bigint): number {
				writeStrings(memory(), argumentStrings(), vectorAt, bytesAt);
				return SUCCESS;
			},
			environ_sizes_get(countAt: bigint, sizeAt: bigint): number {
				stringSizes(memory(), environmentStrings(), countAt, sizeAt);
				return SUCCESS;
			},
			environ_get(vectorAt: bigint, bytesAt: bigint): number {
				writeStrings(memory(), environmentStrings(), vectorAt, bytesAt);
				return SUCCESS;
			},
			clock_time_get(clock: number, _precision: bigint, timeAt: bigint): number {
				const nanoseconds = now(clock);
				if (nanoseconds === undefined) return INVALID;
				const time = place(timeAt);
				view(time + 8).setBigUint64(time, nanoseconds, true);
				return SUCCESS;
			},
			/** Waits for a clock, or for a descriptor that can be read or written. */
			poll_oneoff(subscriptionsAt: bigint, eventsAt: bigint, countGiven: bigint, eventCountAt: bigint): number {
				return pollOneoff(reach, {
					now,
					isStream,
					sleep: (nanoseconds) => {
						if (!canBlock()) {
							refuseToWait(host);
							return false;
						}
						block(Number(nanoseconds) / NANOSECONDS_PER_MILLISECOND);
						return true;
					},
				}, subscriptionsAt, eventsAt, countGiven, eventCountAt);
			},
			/**
			 * Fills the `lengthGiven` bytes at `at` with random ones from the platform's generator,
			 * as the system's `random_get` does. The generator fills no memory another thread
			 * shares, and a limited amount at a time, so the bytes are made apart and copied in.
			 */
			random_get(at: bigint, lengthGiven: bigint): number {
				const start = place(at);
				const length = place(lengthGiven);
				const target = new Uint8Array(buffer(memory(), start + length), start, length);
				for (let filled = 0; filled < length; filled += RANDOM_CHUNK) {
					const chunk = new Uint8Array(Math.min(RANDOM_CHUNK, length - filled));
					crypto.getRandomValues(chunk);
					target.set(chunk, filled);
				}
				return SUCCESS;
			},
			/** Another thread of the island runs whenever it can: there is nothing to give way to. */
			sched_yield(): number {
				return SUCCESS;
			},
			/** A signal raised in the island: none is sent to a process whose signals are its host's. */
			proc_raise(): number {
				return NOT_SUPPORTED;
			},
			/** `std::process::exit` inside the island: the program ends here, as it does outside. */
			proc_exit(code: number): never {
				if (threaded?.spawned === true) {
					// Only the program's own thread can end the process with a status, and it may be
					// waiting in the island, where nothing reaches it.
					writeStderr(`rydshift: \`std::process::exit(${code})\` on a thread the island spawned cannot end the program with its status here, so it aborts\n`);
					abort();
				}
				exit(code);
			},
		},
		[ERROR_MODULE]: {
			...errorImports(errors, memory, threaded?.spawned === true, (cause) => {
				host.failure = { cause };
				return undefined;
			}),
			...proxyImports(proxies, memory, threaded?.spawned === true),
			...directoryImports(reach, files),
			...priorityImports(reach),
			/** `F_DUPFD`: `fd` again at the lowest free descriptor from `lowest`. */
			duplicate: (fd: number, lowest: number, at: bigint): number => guarded(reach, () => {
				const answered = ask(reach, isStream(fd) ? { op: "duplicate_stream", stream: fd, lowest } : { op: "duplicate", fd, lowest });
				if (answered.errno === SUCCESS) view(place(at) + 4).setInt32(place(at), Number(answered.numbers[0] ?? 0n), true);
				return answered.errno;
			}),
		},
		[SOCKET_MODULE]: socketImports(reach),
		[PROCESS_MODULE]: processImports(reach),
		...(threaded === undefined
			? {}
			: {
				[MEMORY_MODULE]: { [MEMORY]: threaded.memory },
				[THREADS_MODULE]: { [THREAD_SPAWN]: (argument: bigint): number => threaded.spawn(argument) },
			}),
	}, errors, proxies);
	return host;
}
