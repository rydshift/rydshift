// Where an open file is read and written. Node's `fs` has no `lseek`: it reads and writes at the
// kernel's offset, or at one it is handed, which leaves the kernel's where it was. A file is read
// and written at the kernel's while the program's is the same, so that a child handed the
// descriptor starts where the program left off, and after that at the kernel's alone, which the
// child moves too.

import type { IoError } from "../io/error.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import type { File } from "./file.ts";
import { HOST_OS, type HostFileSystem, hostPosition, withFs } from "./host.ts";

/** How many bytes at a time the kernel's offset is moved by. */
const STEP = 65_536;

/** The offset a child moves as it is pumped to or from the file, which the program moves too. */
export interface PumpedOffset {
	/** The worker's descriptor of the file. */
	readonly fd: number;
	tell(): bigint;
	move(to: bigint): undefined;
	close(): undefined;
}

/** The kernel's offset of the descriptor `fd`, which Linux alone tells without moving it. */
function told(fs: HostFileSystem, fd: number): bigint | undefined {
	if (HOST_OS !== "linux" && HOST_OS !== "android") return undefined;
	const found = /^pos:\s*(\d+)/m.exec(new TextDecoder().decode(fs.readFileSync(`/proc/self/fdinfo/${fd}`)));
	return found?.[1] === undefined ? undefined : BigInt(found[1]);
}

/** The file's offset, wherever it is kept. */
export function offsetOf(file: File): Result<bigint, IoError> {
	const { description } = file;
	if (description.pumped !== undefined) description.offset = description.pumped.tell();
	else if (description.kernel === undefined) {
		const asked = withFs((fs) => told(fs, file.fd));
		if (!asked.ok) return asked;
		description.offset = asked.value ?? description.offset;
	}
	return ok(description.offset);
}

/** Where a read or write of `file` happens: at the kernel's offset, or at the program's where that
 * is another. */
export function position(file: File): number | bigint | null {
	const { description } = file;
	if (!description.seekable || description.kernel === undefined) return null;
	if (description.pumped !== undefined) description.offset = description.pumped.tell();
	return description.kernel === description.offset ? null : hostPosition(description.offset);
}

/** Moves the file's offset past `count` bytes read or written at `at`, which `position` gave. */
export function moved(file: File, count: number, at: number | bigint | null): undefined {
	const { description } = file;
	if (!description.seekable || description.kernel === undefined) return undefined;
	description.offset += BigInt(count);
	if (at === null) description.kernel = description.offset;
	description.pumped?.move(description.offset);
	return undefined;
}

/** Moves the file's offset to `to`, as a seek or a write that appends does; `kernel` says that the
 * kernel's moved there too. */
export function movedTo(file: File, to: bigint, kernel: boolean): undefined {
	const { description } = file;
	if (kernel && description.kernel !== undefined) description.kernel = to;
	if (!kernel && description.kernel === undefined) {
		// The kernel's offset is the child's from here on, and the program's its own: no host moves it back.
		const asked = withFs((fs) => told(fs, file.fd));
		description.kernel = asked.ok ? (asked.value ?? -1n) : -1n;
	}
	description.offset = to;
	description.pumped?.move(to);
	return undefined;
}

/** Moves the kernel's offset forward to the program's, by reading what is between, or by writing
 * it again as it is where the file was not opened to read. */
function advance(fs: HostFileSystem, file: File, from: bigint): boolean {
	const { offset } = file.description;
	let at = from;
	const bytes = new Uint8Array(STEP);
	const source = file.readable ? undefined : fs.openSync(`/dev/fd/${file.fd}`, fs.constants.O_RDONLY ?? 0, 0);
	try {
		while (at < offset) {
			const wanted = Number(offset - at < BigInt(STEP) ? offset - at : BigInt(STEP));
			const read = fs.readSync(source ?? file.fd, bytes, 0, wanted, source === undefined ? null : hostPosition(at));
			// The offset is past the file's end, where nothing is read.
			if (read === 0) break;
			at += BigInt(source === undefined ? read : fs.writeSync(file.fd, bytes, 0, read, null));
			file.description.kernel = at;
		}
	} finally {
		if (source !== undefined) fs.closeSync(source);
	}
	return at === offset;
}

/**
 * Whether the descriptor may be handed to a child as it is: the kernel has it where the program
 * does, and the program can tell where the child leaves it, or holds no other handle that asks.
 */
export function lent(file: File): boolean {
	const { description } = file;
	if (!description.seekable) return true;
	if (description.pumped !== undefined) return false;
	const asks = withFs((fs) => {
		const known = told(fs, file.fd);
		if (known === undefined && description.holders > 1) return false;
		if (description.kernel === undefined) return true;
		const from = known ?? description.kernel;
		if (from < 0n || from > description.offset) return false;
		return from === description.offset || advance(fs, file, from);
	});
	// A file that cannot be read back is pumped to the child instead.
	if (!asks.ok || !asks.value) return false;
	description.kernel = undefined;
	return true;
}
