import { exit, writeStderr, writeStdout } from "../io/io.ts";

/** The module an island for `wasm32-wasip1` imports its host from. */
const MODULE = "wasi_snapshot_preview1";

// The error numbers of WASI the host answers with.
const SUCCESS = 0;
const BAD_DESCRIPTOR = 8;
const ILLEGAL_SEQUENCE = 25;
const INVALID = 28;
const IO = 29;
const INVALID_SEEK = 70;

const STDIN = 0;
const STDOUT = 1;
const STDERR = 2;
const REALTIME = 0;
const MONOTONIC = 1;
const NANOSECONDS_PER_MILLISECOND = 1_000_000;
const NANOSECONDS_PER_MILLISECOND_WIDE = 1_000_000n;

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
	) {}
}

function strictDecoder(): TextDecoder {
	return new TextDecoder("utf-8", { fatal: true });
}

/**
 * The host of an island whose memory `memory` returns. The memory is an export of the island
 * and is not there until the island is, so it is asked for at each call.
 */
export function wasiHost(memory: () => WebAssembly.Memory): Host {
	const streams = new Map<number, Stream>([
		[STDOUT, { decoder: strictDecoder(), write: writeStdout }],
		[STDERR, { decoder: strictDecoder(), write: writeStderr }],
	]);
	const open = new Set([STDIN, STDOUT, STDERR]);
	const view = (): DataView => new DataView(memory().buffer);

	const host = new Host({
		[MODULE]: {
			fd_write(descriptor: number, vectors: number, count: number, written: number): number {
				const stream = streams.get(descriptor);
				if (stream === undefined || !open.has(descriptor)) return BAD_DESCRIPTOR;
				const memoryView = view();
				let text = "";
				let total = 0;
				for (let index = 0; index < count; index += 1) {
					const base = memoryView.getUint32(vectors + index * 8, true);
					const length = memoryView.getUint32(vectors + index * 8 + 4, true);
					try {
						text += stream.decoder.decode(new Uint8Array(memory().buffer, base, length), { stream: true });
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
				} catch (error) {
					host.failure = { cause: error };
					return IO;
				}
				memoryView.setUint32(written, total, true);
				return SUCCESS;
			},
			fd_close(descriptor: number): number {
				return open.delete(descriptor) ? SUCCESS : BAD_DESCRIPTOR;
			},
			/** Standard streams have no position to move. */
			fd_seek(descriptor: number): number {
				return open.has(descriptor) ? INVALID_SEEK : BAD_DESCRIPTOR;
			},
			/** No directory is open for the island, which is how it finds that out. */
			fd_prestat_get(): number {
				return BAD_DESCRIPTOR;
			},
			fd_prestat_dir_name(): number {
				return BAD_DESCRIPTOR;
			},
			/** The island has no environment variables. */
			environ_sizes_get(count: number, size: number): number {
				const memoryView = view();
				memoryView.setUint32(count, 0, true);
				memoryView.setUint32(size, 0, true);
				return SUCCESS;
			},
			environ_get(): number {
				return SUCCESS;
			},
			clock_time_get(clock: number, _precision: bigint, time: number): number {
				let nanoseconds: bigint;
				// The time of day in nanoseconds is more than a number holds exactly, so it is
				// made of whole milliseconds as a big integer.
				if (clock === REALTIME) nanoseconds = BigInt(Date.now()) * NANOSECONDS_PER_MILLISECOND_WIDE;
				else if (clock === MONOTONIC) nanoseconds = BigInt(Math.round(performance.now() * NANOSECONDS_PER_MILLISECOND));
				else return INVALID;
				view().setBigUint64(time, nanoseconds, true);
				return SUCCESS;
			},
			/** `std::process::exit` inside the island: the program ends here, as it does outside. */
			proc_exit(code: number): never {
				exit(code);
			},
		},
	});
	return host;
}
